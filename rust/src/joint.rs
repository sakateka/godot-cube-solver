//! Solve centres and edge pairs in the same turns. Several ways of splitting
//! the wings share one frontier, so a good starting position gets more work.
use crate::{
    Search,
    coordinates::rank,
    model::{Result, Turn},
    pairing,
    reduction::{
        JOINT_DEPTH, Matching, Route, THIRD, canonical_centre, move_centres, move_matching,
        route_group, word,
    },
};
use std::collections::{BTreeMap, HashSet};

// Bound the extra work spent on shortening. The separate edge and centre
// routes remain available if no path meets the reverse search.
const MAX_EXPANSIONS: usize = 12_000;
const MAX_FINISHES: usize = 5;

pub struct Start {
    pub moves: Vec<Turn>,
    pub edges: Matching,
    pub centre: usize,
}

#[derive(Clone, Copy)]
struct Position {
    edges: Matching,
    centre: usize,
    edge_distance: u8,
}

impl Position {
    fn moved(self, m: usize) -> Self {
        let edges = move_matching(self.edges, m);
        Self {
            edges,
            centre: move_centres(self.centre, m),
            edge_distance: pairing::next_distance(self.edge_distance, edges),
        }
    }

    fn centre_distance(self) -> u8 {
        include_bytes!(concat!(env!("OUT_DIR"), "/centre_bounds"))[self.centre]
    }

    // One turn can help both coordinates. The larger distance bounds
    // the work left. The smaller one favours progress on both fronts.
    fn priority(self, length: usize, weight: usize) -> usize {
        let a = usize::from(self.edge_distance);
        let b = usize::from(self.centre_distance());
        weight * (length + a.max(b)) + a.min(b)
    }

    fn finish(self) -> Option<Route> {
        if self.edge_distance.max(self.centre_distance()) as usize > JOINT_DEPTH {
            return None;
        }
        let rows = route_group(
            canonical_centre(self.centre),
            include_bytes!(concat!(env!("OUT_DIR"), "/joint_offsets")),
            include_bytes!(concat!(env!("OUT_DIR"), "/joint_routes")),
        );
        let key = rank(&self.edges[..10], 0);
        let i = rows.binary_search_by_key(&key, |row| word(row, 0)).ok()?;
        Some(Route(word(&rows[i], 1) as u32))
    }
}

// Store one link per expanded position. Only winning paths need copying.
#[derive(Clone, Copy)]
enum Link {
    Start(usize),
    Move(usize, Turn),
}

impl Link {
    fn path(mut self, starts: &[Start], history: &[Link], tail: Route) -> Vec<Turn> {
        let mut turns = Vec::new();
        loop {
            match self {
                Self::Start(i) => {
                    let mut path = starts[i].moves.clone();
                    path.extend(turns.into_iter().rev());
                    path.extend(tail);
                    return path;
                }
                Self::Move(parent, turn) => {
                    turns.push(turn);
                    self = history[parent];
                }
            }
        }
    }
}

pub fn routes(starts: &[Start], search: &Search) -> Result<Vec<Vec<Turn>>> {
    // Prefer short paths. If the frontier grows too wide, give more
    // weight to balancing the two coordinates to reach a finish sooner.
    let paths = explore(starts, search, 6)?;
    if paths.is_empty() {
        explore(starts, search, 2)
    } else {
        Ok(paths)
    }
}

fn explore(starts: &[Start], search: &Search, weight: usize) -> Result<Vec<Vec<Turn>>> {
    let mut frontier = BTreeMap::<usize, Vec<_>>::new();
    let mut seen = HashSet::new();
    let mut history = Vec::new();
    let mut solutions = Vec::new();
    for (i, start) in starts.iter().enumerate() {
        let pos = Position {
            edges: start.edges,
            centre: start.centre,
            edge_distance: pairing::distance(start.edges)?,
        };
        let length = start.moves.len();
        if let Some(tail) = pos.finish() {
            solutions.push(Link::Start(i).path(starts, &history, tail));
        } else {
            frontier
                .entry(pos.priority(length, weight))
                .or_default()
                .push((pos, length, Link::Start(i)));
        }
    }
    while history.len() < MAX_EXPANSIONS && solutions.len() < MAX_FINISHES {
        search.check()?;
        let Some(mut bucket) = frontier.first_entry() else {
            break;
        };
        let (pos, length, link) = bucket.get_mut().pop().unwrap();
        if bucket.get().is_empty() {
            bucket.remove();
        }
        if !seen.insert((pos.edges, canonical_centre(pos.centre))) {
            continue;
        }
        let previous = match link {
            Link::Start(i) => starts[i].moves.last().copied(),
            Link::Move(_, turn) => Some(turn),
        };
        let parent = history.len();
        history.push(link);
        for m in THIRD {
            let turn = Turn(m);
            if !turn.follows(previous) {
                continue;
            }
            let next = pos.moved(m);
            let via = Link::Move(parent, turn);
            if let Some(tail) = next.finish() {
                solutions.push(via.path(starts, &history, tail));
            } else {
                frontier
                    .entry(next.priority(length + 1, weight))
                    .or_default()
                    .push((next, length + 1, via));
            }
        }
    }
    Ok(solutions)
}
