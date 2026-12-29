//! Reduce a 4x4 to a 3x3 with paired edges and uniform centres.
use crate::{
    Search,
    coordinates::{selected, subset},
    joint::{self, Start},
    model::{Error, Pieces, Result, Stickers, Turn, odd, parse_moves},
    pairing,
    reduction::{
        LOW, MOVES, Matching, Route, SECOND, SPLIT_DEPTH, Slots, TABLES, centre_index,
        move_centres, move_split, route_group, split_index, word,
    },
    shorten::{compact, short_solution},
    three,
};

const OLL: &str = "r2 B2 U2 l U2 r' U2 r U2 F2 r F2 l' B2 r2";
const PLL: &str = "MR2 U2 MR2 u2 MR2 u2 U2";

struct Candidate {
    moves: Vec<Turn>,
    wings: Slots,
    index: usize,
}

impl Candidate {
    fn bound(&self) -> usize {
        self.moves.len() + TABLES.second[self.index] as usize
    }
}

fn first_distance(centres: &Slots) -> u8 {
    TABLES.first[subset(selected(centres, |c| c == 1 || c == 4))]
}

// Follow only shortest paths to the R/L centre group. The second phase can
// complete any of these, so the quota controls solution length, not validity.
fn collect(
    centres: Slots,
    wings: Slots,
    remaining: u8,
    path: &mut Vec<Turn>,
    candidates: &mut Vec<Candidate>,
    search: &Search,
) -> Result<()> {
    search.check()?;
    if remaining == 0 {
        candidates.push(Candidate {
            moves: path.clone(),
            wings,
            index: split_index(&centres, odd(&wings)),
        });
        return Ok(());
    }
    for (m, movement) in MOVES.iter().enumerate() {
        let turn = Turn(m);
        if !turn.follows(path.last().copied()) {
            continue;
        }
        let next = movement.centres.map(|i| centres[i as usize]);
        if first_distance(&next) >= remaining {
            continue;
        }
        path.push(turn);
        collect(
            next,
            movement.wings.map(|i| wings[i as usize]),
            remaining - 1,
            path,
            candidates,
            search,
        )?;
        path.pop();
        if candidates.len() >= 24 {
            break;
        }
    }
    Ok(())
}

fn finish_split(
    index: usize,
    wings: Slots,
    remaining: usize,
    path: &mut Vec<Turn>,
    visit: &mut impl FnMut(&[Turn]) -> Result<bool>,
) -> Result<bool> {
    let mut pairs = [0u32; 12];
    let mut high = 0u32;
    for (i, &wing) in wings.iter().enumerate() {
        pairs[wing as usize / 2] |= 1 << i;
        if !LOW.contains(&(wing as usize)) {
            high |= 1 << i;
        }
    }
    let rows = route_group(
        index,
        include_bytes!(concat!(env!("OUT_DIR"), "/offsets")),
        include_bytes!(concat!(env!("OUT_DIR"), "/suffixes")),
    );
    for row in rows {
        let route = Route(word(row, 1) as u32);
        if route.count() != remaining {
            continue;
        }
        // Each mask selects twelve sources for the low orbit. One per pair
        // and an even number of high-to-low crossings give a legal split.
        let mask = word(row, 0) as u32;
        if (high & mask).count_ones().is_multiple_of(2) && pairs.iter().all(|p| p & mask != 0) {
            let prefix = path.len();
            path.extend(route);
            let done = visit(path)?;
            path.truncate(prefix);
            if done {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn split(
    index: usize,
    wings: Slots,
    remaining: usize,
    path: &mut Vec<Turn>,
    visit: &mut impl FnMut(&[Turn]) -> Result<bool>,
    search: &Search,
) -> Result<bool> {
    search.check()?;
    if remaining <= SPLIT_DEPTH {
        return finish_split(index, wings, remaining, path, visit);
    }
    for m in SECOND {
        let turn = Turn(m);
        if !turn.follows(path.last().copied()) {
            continue;
        }
        let next = move_split(index, m);
        if TABLES.second[next] as usize >= remaining {
            continue;
        }
        let moved = MOVES[m].wings.map(|i| wings[i as usize]);
        path.push(turn);
        if split(next, moved, remaining - 1, path, visit, search)? {
            return Ok(true);
        }
        path.pop();
    }
    Ok(false)
}

// Any opposite pair can go to the right and left. The other two pairs
// can be assigned in either order. These relabellings preserve handedness
// and require no physical turns.
const LAYOUTS: [[u8; 6]; 6] = [
    [0, 1, 2, 3, 4, 5],
    [1, 2, 0, 4, 5, 3],
    [2, 0, 1, 5, 3, 4],
    [3, 2, 1, 0, 5, 4],
    [4, 0, 2, 1, 3, 5],
    [5, 1, 0, 2, 4, 3],
];
const SPLITS: usize = 12;

fn separate(cube: Stickers<96>, search: &Search) -> Result<Vec<Start>> {
    let mut candidates = Vec::new();
    for layout in LAYOUTS {
        let labelled = Stickers(cube.0.map(|c| layout[c as usize]));
        let pieces = labelled.pieces()?;
        let mut group = Vec::new();
        collect(
            pieces.centres,
            pieces.wings,
            first_distance(&pieces.centres),
            &mut Vec::new(),
            &mut group,
            search,
        )?;
        candidates.extend(group.into_iter().map(|candidate| (candidate, labelled)));
    }
    candidates.sort_by_key(|(candidate, _)| candidate.bound());
    let mut total = candidates.first().ok_or(Error::Search)?.0.bound();
    let mut starts = Vec::new();
    loop {
        for (start, labelled) in candidates.iter().take_while(|(c, _)| c.bound() <= total) {
            let depth = total - start.moves.len();
            let mut visit = |moves: &[Turn]| {
                let pieces = labelled.apply(moves).pieces()?;
                let (edges, pll) = pairing(&pieces)?;
                let centre = centre_index(&pieces.centres, pll);
                starts.push(Start {
                    moves: moves.to_vec(),
                    edges,
                    centre,
                });
                Ok(starts.len() == SPLITS)
            };
            if split(
                start.index,
                start.wings,
                depth,
                &mut start.moves.clone(),
                &mut visit,
                search,
            )? {
                return Ok(starts);
            }
        }
        total += 1;
    }
}

fn pairing(pieces: &Pieces) -> Result<(Matching, bool)> {
    let mut high = [0u8; 12];
    let low = LOW.map(|slot| pieces.wings[slot] / 2);
    for (i, &slot) in LOW.iter().enumerate() {
        high[pieces.wings[slot ^ 1] as usize / 2] = i as u8;
    }
    let matching = low.map(|edge| high[edge as usize]);
    if odd(&matching) {
        return Err(Error::Search);
    }
    let solved = LOW.map(|slot| (slot / 2) as u8);
    let pll = odd(&low) ^ odd(&solved) ^ pieces.odd_corners;
    Ok((matching, pll))
}

fn complete(start: &Start, search: &Search) -> Result<Vec<Turn>> {
    let mut path = pairing::pair(start.edges, search)?;
    let mut centre = start.centre;
    if TABLES.third[centre] == u8::MAX {
        return Err(Error::Search);
    }
    for turn in &path {
        centre = move_centres(centre, turn.0);
    }

    let actions = include_bytes!(concat!(env!("OUT_DIR"), "/actions"));
    let choice = include_bytes!(concat!(env!("OUT_DIR"), "/choice"));
    while centre != 0 {
        search.check()?;
        let action = choice[centre];
        if action == u8::MAX {
            return Err(Error::Search);
        }
        for turn in Route(word(actions, action as usize) as u32) {
            path.push(turn);
            centre = move_centres(centre, turn.0);
        }
    }
    Ok(path)
}

fn finish(mut cube: Stickers<96>, search: &Search) -> Result<Vec<Turn>> {
    let mut moves = Vec::new();
    // Orientation is checked first. Correcting it can reveal PLL parity.
    for _ in 0..=2 {
        search.check()?;
        let reduced = cube.reduced().ok_or(Error::Search)?;
        let correction = match three::solve(reduced, search) {
            Ok(solution) => {
                moves.extend(solution);
                return Ok(moves);
            }
            Err(Error::FlippedEdge) => OLL,
            Err(Error::PermutationParity) => PLL,
            Err(error) => return Err(error),
        };
        let turns = parse_moves(correction)?;
        cube = cube.apply(&turns);
        moves.extend(turns);
    }
    Err(Error::Search)
}

pub fn validated(cube: Stickers<96>) -> Result<Stickers<96>> {
    Ok(match cube.pieces() {
        Ok(_) => cube,
        Err(original) => {
            // Some cubes swap yellow (D) and blue (B). Check every piece,
            // including all 24 wings, before accepting the alternate scheme.
            let swapped = Stickers(cube.0.map(|c| [0, 1, 2, 5, 4, 3][c as usize]));
            swapped.pieces().map_err(|_| original)?;
            swapped
        }
    })
}

pub fn solve(cube: Stickers<96>, search: &Search) -> Result<Vec<Turn>> {
    let cube = validated(cube)?;
    if cube.is_solved() {
        return Ok(Vec::new());
    }
    if let Some(moves) = short_solution(cube) {
        return Ok(moves);
    }
    if cube.reduced().is_some() {
        // Uniform centres may still have the wrong relative colour order.
        match finish(cube, search) {
            Ok(moves) if cube.apply(&moves).is_solved() => return Ok(compact(&moves)),
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            _ => {}
        }
    }
    let starts = separate(cube, search)?;
    let mut routes = joint::routes(&starts, search)?;
    if routes.is_empty() {
        let first = &starts[0];
        let mut path = first.moves.clone();
        path.extend(complete(first, search)?);
        routes.push(path);
    }
    let mut answers = Vec::new();
    for mut path in routes {
        // The joint goal includes parity. Compare complete solutions, since
        // a longer reduction can leave a simpler 3×3 position.
        let reduced = cube.apply(&path).reduced().ok_or(Error::Search)?;
        path.extend(three::solve_with_limit(reduced, search, 21)?);
        answers.push(compact(&path));
    }
    answers
        .into_iter()
        .min_by_key(Vec::len)
        .ok_or(Error::Search)
}
