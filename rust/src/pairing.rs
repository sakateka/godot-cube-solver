//! Pair the twelve edges using Cube4's symmetry-reduced pattern database.
use crate::{
    Search,
    coordinates::rank,
    model::{Error, Result, Turn},
    reduction::{Matching, PAIRED, THIRD, move_matching, section, word},
};
use std::sync::LazyLock;

// The order of these eight symmetries is part of the edge_tables.bin format.
const SYMMETRIES: [Matching; 8] = [
    PAIRED,
    [2, 3, 0, 1, 7, 6, 5, 4, 9, 8, 11, 10],
    [1, 0, 3, 2, 5, 4, 7, 6, 10, 11, 8, 9],
    [3, 2, 1, 0, 6, 7, 4, 5, 11, 10, 9, 8],
    [0, 2, 1, 3, 8, 9, 11, 10, 4, 5, 7, 6],
    [1, 3, 0, 2, 10, 11, 9, 8, 5, 4, 6, 7],
    [2, 0, 3, 1, 9, 8, 10, 11, 7, 6, 4, 5],
    [3, 1, 2, 0, 11, 10, 8, 9, 6, 7, 5, 4],
];

struct Database {
    classes: &'static [u8],
    distances: &'static [u8],
}

static DATABASE: LazyLock<Database> = LazyLock::new(|| {
    let mut bytes = include_bytes!("../tables/edge_tables.bin").as_slice();
    let classes = section(&mut bytes, 11880 * 4);
    section(&mut bytes, 1538 * 4); // inverse class map, used only to generate the table
    section(&mut bytes, 1538); // stabilisers
    let distances = section(&mut bytes, 1538 * 20160 / 4);
    assert!(bytes.is_empty());
    Database { classes, distances }
});

fn residue(state: Matching) -> u8 {
    let class = word(DATABASE.classes, rank(&state[..4], 0));
    let sym = SYMMETRIES[class & 7];
    let mut canonical = [0; 12];
    for i in 0..12 {
        canonical[sym[i] as usize] = sym[state[i] as usize];
    }
    let used = canonical[..4].iter().fold(0, |bits, &v| bits | (1 << v));
    // The final two entries are determined by even permutation parity.
    let index = (class >> 3) * 20160 + rank(&canonical[4..10], used);
    (DATABASE.distances[index / 4] >> (2 * (index % 4))) & 3
}

const UNKNOWN: u8 = 3;
const OUTSIDE: u8 = 10; // Cube4 stores distances through depth nine.

// Each step changes the true distance by -1, 0 or 1. Its residue modulo
// three identifies the change even at the boundary of the database.
pub fn next_distance(parent: u8, edges: Matching) -> u8 {
    let value = residue(edges);
    if value == UNKNOWN {
        return OUTSIDE;
    }
    match (value + 12 - parent) % 3 {
        0 => parent,
        1 => parent + 1,
        _ => parent - 1,
    }
}

pub fn distance(edges: Matching) -> Result<u8> {
    if residue(edges) == UNKNOWN {
        return Ok(OUTSIDE);
    }
    let mut count = 0;
    descend(edges, |_| count += 1)?;
    Ok(count)
}

fn enter(
    state: Matching,
    depth: usize,
    path: &mut Vec<Turn>,
    search: &Search,
) -> Result<Option<Matching>> {
    search.check()?;
    if depth == 0 {
        return Ok((residue(state) != UNKNOWN).then_some(state));
    }
    for m in THIRD {
        let turn = Turn(m);
        if !turn.follows(path.last().copied()) {
            continue;
        }
        path.push(turn);
        if let Some(found) = enter(move_matching(state, m), depth - 1, path, search)? {
            return Ok(Some(found));
        }
        path.pop();
    }
    Ok(None)
}

pub fn pair(start: Matching, search: &Search) -> Result<Vec<Turn>> {
    let mut path = Vec::new();
    let mut depth = 0;
    let state = loop {
        if let Some(found) = enter(start, depth, &mut path, search)? {
            break found;
        }
        depth += 1;
    };

    descend(state, |turn| path.push(turn))?;
    Ok(path)
}

fn descend(mut state: Matching, mut visit: impl FnMut(Turn)) -> Result<()> {
    // Within the database adjacent distances differ by at most one, so
    // distance modulo three is enough to identify a shortest descent.
    while state != PAIRED {
        let closer = (residue(state) + 2) % 3;
        let (turn, next) = THIRD
            .into_iter()
            .map(|m| (Turn(m), move_matching(state, m)))
            .find(|&(_, next)| residue(next) == closer)
            .ok_or(Error::Search)?;
        visit(turn);
        state = next;
    }
    Ok(())
}
