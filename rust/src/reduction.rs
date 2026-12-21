//! Cube4 coordinates shared by the route generator and the search.
use crate::{
    coordinates::{selected, subset},
    model::{Stickers, Turn, centre_sticker, odd},
};
use std::{array, sync::LazyLock};

pub const SECOND: [usize; 23] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 21, 22, 23, 19, 25,
];
pub const THIRD: [usize; 17] = [0, 1, 2, 4, 6, 7, 8, 9, 10, 11, 13, 15, 16, 17, 19, 22, 25];
pub const SPLIT_DEPTH: usize = 4;
pub const JOINT_DEPTH: usize = 6;
pub const WINGS: usize = 24;
pub type Slots = [u8; WINGS];
pub type Matching = [u8; 12];

// Two phase-3 orbits. Each low slot's partner is the adjacent slot (i ^ 1).
// The edge database numbers the four U/D-F/B edges first.
pub const LOW: [usize; 12] = [3, 6, 10, 15, 0, 5, 8, 13, 17, 18, 21, 22];
const UD: [usize; 8] = [0, 1, 2, 3, 12, 13, 14, 15];
const FB: [usize; 8] = [8, 9, 10, 11, 20, 21, 22, 23];
const RL: [usize; 8] = [4, 5, 6, 7, 16, 17, 18, 19];

pub struct Move {
    pub centres: Slots,
    pub wings: Slots,
    pub odd: bool,
}

impl Move {
    fn new(m: usize) -> Self {
        let perm = Stickers::<96>::permutation(Turn(m));
        let centres = array::from_fn(|i| {
            let from = perm[centre_sticker(i)];
            (0..24).find(|&j| centre_sticker(j) == from).unwrap() as u8
        });
        let solved = Stickers::<96>::solved();
        let wings = Stickers(perm.map(|i| solved.0[i])).pieces().unwrap().wings;
        Self {
            centres,
            wings,
            odd: odd(&wings),
        }
    }
}

pub static MOVES: LazyLock<[Move; 27]> = LazyLock::new(|| array::from_fn(Move::new));

// Cube4's files contain length-prefixed byte arrays and little-endian u32s.
pub fn section<'a>(input: &mut &'a [u8], len: usize) -> &'a [u8] {
    assert_eq!(word(input, 0), len);
    let (slice, rest) = input[4..].split_at(len);
    *input = rest;
    slice
}

pub fn word(bytes: &[u8], index: usize) -> usize {
    u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap()) as usize
}

pub struct Tables {
    pub first: &'static [u8],
    pub second: &'static [u8],
    pub third: &'static [u8],
    side: &'static [u8],
    rl: &'static [u8],
    ud: &'static [u8],
    fb: &'static [u8],
    pll_flip: &'static [u8],
}

pub static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let mut data = include_bytes!("../tables/reduction_tables.bin").as_slice();
    let tables = Tables {
        first: section(&mut data, 735471),
        side: section(&mut data, 12870 * 27 * 4),
        rl: section(&mut data, 70 * 27 * 4),
        second: section(&mut data, 12870 * 70 * 2),
        ud: section(&mut data, 70 * 27 * 4),
        fb: section(&mut data, 70 * 27 * 4),
        pll_flip: section(&mut data, 27),
        third: section(&mut data, 70 * 70 * 70 * 2),
    };
    assert!(data.is_empty());
    tables
});

fn rank(centres: &Slots, slots: [usize; 8], colour: u8) -> usize {
    subset(selected(&slots.map(|i| centres[i]), |v| v == colour))
}

pub fn split_index(centres: &Slots, parity: bool) -> usize {
    let side = [0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 20, 21, 22, 23].map(|i| centres[i]);
    let ud = subset(selected(&side, |c| c == 0 || c == 3));
    (ud * 70 + rank(centres, RL, 1)) * 2 + usize::from(parity)
}

pub fn move_split(index: usize, m: usize) -> usize {
    let side = word(TABLES.side, index / 140 * 27 + m);
    let rl = word(TABLES.rl, index / 2 % 70 * 27 + m);
    (side * 70 + rl) * 2 + ((index & 1) ^ usize::from(MOVES[m].odd))
}

pub fn centre_index(c: &Slots, pll: bool) -> usize {
    ((rank(c, UD, 0) * 70 + rank(c, FB, 2)) * 70 + rank(c, RL, 1)) * 2 + usize::from(pll)
}

// A half turn of the whole cube exchanges the colours on two pairs of
// opposite faces. Complementing a four-of-eight subset maps rank i to 69-i.
// All four labellings have the same edge matching and permutation parity.
pub fn orientations(index: usize) -> [usize; 4] {
    let u = index / 9800;
    let f = index / 140 % 70;
    let r = index / 2 % 70;
    [
        (u, f, r),
        (u, 69 - f, 69 - r),
        (69 - u, f, 69 - r),
        (69 - u, 69 - f, r),
    ]
    .map(|(a, b, c)| ((a * 70 + b) * 70 + c) * 2 + (index & 1))
}

pub fn canonical_centre(index: usize) -> usize {
    orientations(index).into_iter().min().unwrap()
}

pub fn move_centres(index: usize, m: usize) -> usize {
    let ud = word(TABLES.ud, index / 9800 * 27 + m);
    let fb = word(TABLES.fb, index / 140 % 70 * 27 + m);
    let rl = word(TABLES.rl, index / 2 % 70 * 27 + m);
    ((ud * 70 + fb) * 70 + rl) * 2 + ((index & 1) ^ TABLES.pll_flip[m] as usize)
}

pub const PAIRED: Matching = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

pub fn move_matching(state: Matching, m: usize) -> Matching {
    // sigma maps each low position to the high position with the same colours.
    static MAPS: LazyLock<[(Matching, Matching); 27]> = LazyLock::new(|| {
        let mut maps = [(PAIRED, PAIRED); 27];
        for m in THIRD {
            let wings = MOVES[m].wings;
            for (i, &slot) in LOW.iter().enumerate() {
                let lo = wings[slot] as usize;
                let hi = wings[slot ^ 1] as usize;
                maps[m].0[i] = LOW.iter().position(|&s| s == lo).unwrap() as u8;
                maps[m].1[LOW.iter().position(|&s| s ^ 1 == hi).unwrap()] = i as u8;
            }
        }
        maps
    });
    let (source, target) = &MAPS[m];
    source.map(|i| target[state[i as usize] as usize])
}

// Pack a short route with the first move in the least significant digit.
// Zero terminates the sequence, so move indices are stored one-based.
#[derive(Clone, Copy, Default)]
pub struct Route(pub u32);

impl Iterator for Route {
    type Item = Turn;
    fn next(&mut self) -> Option<Turn> {
        if self.0 == 0 {
            return None;
        }
        let m = (self.0 & 31) - 1;
        self.0 >>= 5;
        Some(Turn(m as usize))
    }
}

pub fn route_group(
    index: usize,
    offsets: &'static [u8],
    bytes: &'static [u8],
) -> &'static [[u8; 8]] {
    let (offsets, _) = offsets.as_chunks::<8>();
    let Ok(group) = offsets.binary_search_by_key(&index, |row| word(row, 0)) else {
        return &[];
    };
    let start = word(&offsets[group], 1);
    let end = word(&offsets[group + 1], 1);
    bytes[start..end].as_chunks::<8>().0
}
