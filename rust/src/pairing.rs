//! Pair the twelve edges using Cube4's symmetry-reduced pattern database.
use crate::{
    Search,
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

fn rank(values: &[u8], mut used: u32) -> usize {
    let mut rank = 0;
    for &v in values {
        let below = (used & ((1 << v) - 1)).count_ones();
        rank = rank * (12 - used.count_ones() as usize) + v as usize - below as usize;
        used |= 1 << v;
    }
    rank
}

fn distance(state: Matching) -> u8 {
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

fn enter(
    state: Matching,
    depth: usize,
    path: &mut Vec<Turn>,
    search: &Search,
) -> Result<Option<Matching>> {
    search.check()?;
    if depth == 0 {
        return Ok((distance(state) != UNKNOWN).then_some(state));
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
    let mut state = loop {
        if let Some(found) = enter(start, depth, &mut path, search)? {
            break found;
        }
        depth += 1;
    };

    // Within the database adjacent distances differ by at most one, so
    // distance modulo three is enough to identify a shortest descent.
    while state != PAIRED {
        search.check()?;
        let closer = (distance(state) + 2) % 3;
        let (turn, next) = THIRD
            .into_iter()
            .map(|m| (Turn(m), move_matching(state, m)))
            .find(|&(_, next)| distance(next) == closer)
            .ok_or(Error::Search)?;
        path.push(turn);
        state = next;
    }
    Ok(path)
}
