//! Reduce a 4x4 to a 3x3 with paired edges and uniform centres.
use crate::{
    Search,
    coordinates::{selected, subset},
    model::{Error, Pieces, Result, Stickers, Turn, odd, parse_moves},
    pairing,
    reduction::{
        LOW, MOVES, Matching, Route, SECOND, SPLIT_DEPTH, Slots, TABLES, centre_index,
        move_centres, move_split, split_index, word,
    },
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

fn suffixes(index: usize) -> &'static [[u8; 8]] {
    let (offsets, _) = include_bytes!(concat!(env!("OUT_DIR"), "/offsets")).as_chunks::<8>();
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/suffixes"));
    let Ok(group) = offsets.binary_search_by_key(&index, |row| word(row, 0)) else {
        return &[];
    };
    let start = word(&offsets[group], 1);
    let end = word(&offsets[group + 1], 1);
    bytes[start..end].as_chunks::<8>().0
}

fn finish_split(index: usize, wings: Slots, remaining: usize, path: &mut Vec<Turn>) -> bool {
    let mut pairs = [0u32; 12];
    let mut high = 0u32;
    for (i, &wing) in wings.iter().enumerate() {
        pairs[wing as usize / 2] |= 1 << i;
        if !LOW.contains(&(wing as usize)) {
            high |= 1 << i;
        }
    }
    for row in suffixes(index) {
        let route = Route(word(row, 1) as u32);
        if route.count() != remaining {
            continue;
        }
        // Each mask selects twelve sources for the low orbit. One per pair
        // and an even number of high-to-low crossings give a legal split.
        let mask = word(row, 0) as u32;
        if (high & mask).count_ones().is_multiple_of(2) && pairs.iter().all(|p| p & mask != 0) {
            path.extend(route);
            return true;
        }
    }
    false
}

fn split(
    index: usize,
    wings: Slots,
    remaining: usize,
    path: &mut Vec<Turn>,
    search: &Search,
) -> Result<bool> {
    search.check()?;
    if remaining <= SPLIT_DEPTH {
        return Ok(finish_split(index, wings, remaining, path));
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
        if split(next, moved, remaining - 1, path, search)? {
            return Ok(true);
        }
        path.pop();
    }
    Ok(false)
}

fn separate(pieces: Pieces, search: &Search) -> Result<Vec<Turn>> {
    let mut candidates = Vec::new();
    let mut path = Vec::new();
    collect(
        pieces.centres,
        pieces.wings,
        first_distance(&pieces.centres),
        &mut path,
        &mut candidates,
        search,
    )?;
    candidates.sort_by_key(Candidate::bound);
    let mut total = candidates.first().ok_or(Error::Search)?.bound();
    loop {
        for start in candidates.iter().take_while(|c| c.bound() <= total) {
            let depth = total - start.moves.len();
            if split(start.index, start.wings, depth, &mut path, search)? {
                let mut moves = start.moves.clone();
                moves.extend(path);
                return Ok(moves);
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

fn complete(pieces: Pieces, search: &Search) -> Result<Vec<Turn>> {
    let (matching, pll) = pairing(&pieces)?;
    let mut path = pairing::pair(matching, search)?;
    let mut centre = centre_index(&pieces.centres, pll);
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

pub fn solve(cube: Stickers<96>, search: &Search) -> Result<Vec<Turn>> {
    let (cube, pieces) = match cube.pieces() {
        Ok(pieces) => (cube, pieces),
        Err(original) => {
            // The palette assigns blue to D and yellow to B. The MoYu
            // colour scheme swaps these two. Validate the entire cube
            // before accepting that labelling, including all 24 wings.
            let moyu = Stickers(cube.0.map(|c| [0, 1, 2, 5, 4, 3][c as usize]));
            (moyu, moyu.pieces().map_err(|_| original)?)
        }
    };
    if cube.reduced().is_some() {
        // Uniform centres may still have the wrong relative colour order.
        match finish(cube, search) {
            Ok(moves) if cube.apply(&moves).is_solved() => return Ok(moves),
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            _ => {}
        }
    }
    // A single inner or wide turn can disturb every edge in a slice.
    for turn in (18..54).map(Turn) {
        if cube.apply(&[turn]) == Stickers::solved() {
            return Ok(vec![turn]);
        }
    }
    let mut path = separate(pieces, search)?;
    let split = cube.apply(&path);
    let pairs = complete(split.pieces()?, search)?;
    path.extend(&pairs);
    path.extend(finish(split.apply(&pairs), search)?);
    Ok(path)
}
