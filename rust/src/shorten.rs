//! Short solutions and local simplifications for the 4×4 move set.
use crate::model::{Stickers, Turn};
use std::{collections::HashMap, sync::LazyLock};

// Meet in the middle after at most two turns from either end. A short
// scramble can disturb every edge in a slice and look expensive to reduce.
pub fn short_solution(cube: Stickers<96>) -> Option<Vec<Turn>> {
    static ENDINGS: LazyLock<HashMap<[u8; 96], Vec<Turn>>> = LazyLock::new(|| {
        let solved = Stickers::<96>::solved();
        let mut endings = HashMap::new();
        for a in (0..54).map(Turn) {
            let one = solved.apply(&[a]);
            endings.insert(one.0, vec![a.inverse()]);
            for b in (0..54).map(Turn).filter(|b| b.follows(Some(a))) {
                let two = one.apply(&[b]);
                endings
                    .entry(two.0)
                    .or_insert_with(|| vec![b.inverse(), a.inverse()]);
            }
        }
        endings
    });
    if let Some(turns) = ENDINGS.get(&cube.0) {
        return Some(turns.clone());
    }
    for a in (0..54).map(Turn) {
        let one = cube.apply(&[a]);
        if let Some(tail) = ENDINGS.get(&one.0) {
            let mut turns = vec![a];
            turns.extend(tail);
            return Some(turns);
        }
    }
    for a in (0..54).map(Turn) {
        let one = cube.apply(&[a]);
        for b in (0..54).map(Turn).filter(|b| b.follows(Some(a))) {
            if let Some(tail) = ENDINGS.get(&one.apply(&[b]).0) {
                let mut turns = vec![a, b];
                turns.extend(tail);
                return Some(turns);
            }
        }
    }
    None
}

// Turns around the same axis commute. Sum quarter turns separately for
// each of the four layers, measured clockwise from its nearer face.
pub fn compact(moves: &[Turn]) -> Vec<Turn> {
    let mut runs = Vec::<(usize, [usize; 4])>::new();
    for &turn in moves {
        let axis = turn.face() % 3;
        let mut layers = runs
            .pop_if(|(last, _)| *last == axis)
            .map_or([0; 4], |(_, layers)| layers);
        let side = 2 * (turn.face() / 3);
        for layer in turn.layers() {
            let power = &mut layers[side + layer];
            *power = (*power + turn.power()) % 4;
        }
        if layers != [0; 4] {
            runs.push((axis, layers));
        }
    }
    let mut result = Vec::with_capacity(moves.len());
    for (axis, layers) in runs {
        for (side, &[outer, inner]) in layers.as_chunks::<2>().0.iter().enumerate() {
            let face = axis + 3 * side;
            if outer == inner && outer != 0 {
                result.push(Turn(18 + 3 * face + outer - 1));
                continue;
            }
            if outer != 0 {
                result.push(Turn(3 * face + outer - 1));
            }
            if inner != 0 {
                result.push(Turn(36 + 3 * face + inner - 1));
            }
        }
    }
    result
}
