use crate::{
    coordinates::rank,
    model::Turn,
    reduction::{
        JOINT_DEPTH, LOW, MOVES, Matching, PAIRED, Route, SECOND, SPLIT_DEPTH, TABLES, THIRD,
        canonical_centre, move_centres, move_matching, move_split, orientations,
    },
    save,
};
use std::collections::{BTreeMap, HashSet, VecDeque};

impl Route {
    fn prepend(self, turn: Turn) -> Self {
        Self((self.0 << 5) | (turn.0 as u32 + 1))
    }
}

pub fn generate() {
    wing_suffixes();
    centre_routes();
    joint_routes();
}

// Search backwards from every allowed split. Suffixes with the same
// centre/parity index and preimage of LOW are interchangeable for pairing.
fn wing_suffixes() {
    let low = LOW.iter().fold(0u32, |mask, i| mask | (1 << i));
    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();
    let mut groups = BTreeMap::<usize, Vec<(u32, Route)>>::new();
    for (index, &distance) in TABLES.second.iter().enumerate() {
        if distance == 0 {
            queue.push_back((index, low, Route::default()));
            seen.insert((index, low));
        }
    }
    while let Some((index, mask, route)) = queue.pop_front() {
        groups.entry(index).or_default().push((mask, route));
        if route.count() == SPLIT_DEPTH {
            continue;
        }
        for m in SECOND {
            let next = move_split(index, m);
            let mut moved = 0;
            for (i, &from) in MOVES[m].wings.iter().enumerate() {
                moved |= ((mask >> from) & 1) << i;
            }
            if seen.insert((next, moved)) {
                queue.push_back((next, moved, route.prepend(Turn(m).inverse())));
            }
        }
    }
    save_groups("offsets", "suffixes", groups);
}

fn save_groups(index_name: &str, data_name: &str, groups: BTreeMap<usize, Vec<(u32, Route)>>) {
    let mut offsets = Vec::new();
    let mut suffixes = Vec::new();
    for (index, group) in groups {
        offsets.extend((index as u32).to_le_bytes());
        offsets.extend((suffixes.len() as u32).to_le_bytes());
        for (mask, route) in group {
            suffixes.extend(mask.to_le_bytes());
            suffixes.extend(route.0.to_le_bytes());
        }
    }
    offsets.extend(u32::MAX.to_le_bytes());
    offsets.extend((suffixes.len() as u32).to_le_bytes());
    save(index_name, &offsets);
    save(data_name, &suffixes);
}

// Keep one short way back from each centre state reachable in five moves
// with all wing pairs restored. Outer turns alone always preserve the pairs.
fn loops(edges: Matching, centre: usize, back: Route, actions: &mut BTreeMap<usize, u32>) {
    if edges == PAIRED && centre != 0 {
        let best = actions.entry(centre).or_insert(back.0);
        *best = (*best).min(back.0);
    }
    let depth = back.count();
    if depth == 5 {
        return;
    }
    let previous = back.into_iter().next().map(Turn::inverse);
    for m in THIRD {
        let turn = Turn(m);
        if m < 18 && matches!(depth, 0 | 4) {
            continue;
        }
        if !turn.follows(previous) {
            continue;
        }
        loops(
            move_matching(edges, m),
            move_centres(centre, m),
            back.prepend(turn.inverse()),
            actions,
        );
    }
}

fn centre_routes() {
    let mut actions = BTreeMap::new();
    loops(PAIRED, 0, Route::default(), &mut actions);
    let routes: Vec<_> = THIRD
        .into_iter()
        .filter(|&m| m < 18)
        .map(|m| Route::default().prepend(Turn(m)))
        .chain(actions.into_values().map(Route))
        .collect();
    assert!(routes.len() < 255);

    // Dijkstra with integer distance buckets. Store the action towards the
    // goal, traversing its inverse to discover the next state.
    let mut cost = vec![u8::MAX; TABLES.third.len()];
    let mut choice = vec![u8::MAX; TABLES.third.len()];
    let mut buckets = vec![vec![0usize]];
    cost[0] = 0;
    let outward: Vec<Vec<_>> = routes
        .iter()
        .map(|&route| {
            let mut path: Vec<_> = route.map(Turn::inverse).collect();
            path.reverse();
            path
        })
        .collect();
    let mut depth = 0;
    while depth < buckets.len() {
        for index in std::mem::take(&mut buckets[depth]) {
            if cost[index] as usize != depth {
                continue;
            }
            for (i, path) in outward.iter().enumerate() {
                let next = path.iter().fold(index, |c, m| move_centres(c, m.0));
                let distance = depth + path.len();
                if distance < cost[next] as usize {
                    cost[next] = distance as u8;
                    choice[next] = i as u8;
                    if buckets.len() <= distance {
                        buckets.resize_with(distance + 1, Vec::new);
                    }
                    buckets[distance].push(next);
                }
            }
        }
        depth += 1;
    }
    for (&d, &reference) in cost.iter().zip(TABLES.third) {
        assert_eq!(
            d == u8::MAX,
            reference == u8::MAX,
            "incomplete centre routes"
        );
    }
    save(
        "actions",
        &routes
            .iter()
            .flat_map(|r| r.0.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    save("choice", &choice);
}

// A reverse breadth-first search gives a shortest joint finish for every
// reachable centre and edge combination within six moves. Equivalent
// orientations share one entry. The final two edge slots follow from parity.
fn joint_routes() {
    let bounds: Vec<_> = (0..TABLES.third.len())
        .map(|c| {
            orientations(c)
                .map(|i| TABLES.third[i])
                .into_iter()
                .min()
                .unwrap()
        })
        .collect();
    save("centre_bounds", &bounds);

    let mut queue = VecDeque::from([(0, PAIRED, Route::default())]);
    let mut seen = HashSet::from([(0, PAIRED)]);
    let mut groups = BTreeMap::<usize, Vec<(u32, Route)>>::new();
    while let Some((centre, edges, back)) = queue.pop_front() {
        let key = rank(&edges[..10], 0) as u32;
        groups.entry(centre).or_default().push((key, back));
        if back.count() == JOINT_DEPTH {
            continue;
        }
        for m in THIRD {
            let next = canonical_centre(move_centres(centre, m));
            let matching = move_matching(edges, m);
            if seen.insert((next, matching)) {
                queue.push_back((next, matching, back.prepend(Turn(m).inverse())));
            }
        }
    }
    for group in groups.values_mut() {
        group.sort_unstable_by_key(|&(key, _)| key);
    }
    save_groups("joint_offsets", "joint_routes", groups);
}
