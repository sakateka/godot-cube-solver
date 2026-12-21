//! Sticker geometry shared by table generation, input validation and replay.
//! Face and piece order follow the URFDLB layout used by Min2Phase and Cube4.
use std::{array, fmt, ops::RangeInclusive, str::FromStr, sync::LazyLock};

const FACES: &[u8; 6] = b"URFDLB";
const CORNERS: [[u8; 3]; 8] = [
    [0, 1, 2],
    [0, 2, 4],
    [0, 4, 5],
    [0, 5, 1],
    [3, 2, 1],
    [3, 4, 2],
    [3, 5, 4],
    [3, 1, 5],
];
const EDGES: [[u8; 2]; 12] = [
    [0, 1],
    [0, 2],
    [0, 4],
    [0, 5],
    [3, 1],
    [3, 2],
    [3, 4],
    [3, 5],
    [2, 1],
    [2, 4],
    [5, 4],
    [5, 1],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Invalid(&'static str),
    FlippedEdge,
    PermutationParity,
    Cancelled,
    Search,
}

pub type Result<T> = std::result::Result<T, Error>;

// Each face has three powers. The external Cube4 tables use the first 27
// entries: all outer turns followed by the wide u, r and f turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn(pub usize);

impl Turn {
    pub fn face(self) -> usize {
        self.0 / 3 % 6
    }

    pub fn power(self) -> usize {
        self.0 % 3 + 1
    }

    pub fn inverse(self) -> Self {
        Self(self.0 / 3 * 3 + 3 - self.power())
    }

    pub fn layers(self) -> RangeInclusive<usize> {
        match self.0 / 18 {
            0 => 0..=0,
            1 => 0..=1,
            _ => 1..=1,
        }
    }

    pub fn follows(self, last: Option<Self>) -> bool {
        last.is_none_or(|prev| self.face() % 3 != prev.face() % 3 || self.0 / 3 > prev.0 / 3)
    }
}

impl fmt::Display for Turn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let face = FACES[self.face()] as char;
        match self.0 / 18 {
            0 => write!(f, "{face}")?,
            1 => write!(f, "{}", face.to_ascii_lowercase())?,
            _ => write!(f, "M{face}")?,
        }
        f.write_str(["", "2", "'"][self.power() - 1])
    }
}

impl FromStr for Turn {
    type Err = Error;

    fn from_str(token: &str) -> Result<Self> {
        let (body, power) = match token.as_bytes() {
            [body @ .., b'2'] => (body, 1),
            [body @ .., b'\''] => (body, 2),
            body => (body, 0),
        };
        let invalid = Error::Invalid("invalid-move");
        let (face, offset) = match body {
            [f] if f.is_ascii_lowercase() => (f.to_ascii_uppercase(), 18),
            [f] => (*f, 0),
            [f, b'w'] => (*f, 18),
            [b'M' | b'2', f] => (*f, 36),
            _ => return Err(invalid),
        };
        let index = FACES.iter().position(|&x| x == face).ok_or(invalid)?;
        Ok(Self(offset + 3 * index + power))
    }
}

pub fn parse_moves(text: &str) -> Result<Vec<Turn>> {
    text.split_whitespace().map(str::parse).collect()
}

pub fn odd(p: &[u8]) -> bool {
    p.iter().enumerate().fold(false, |odd, (i, x)| {
        odd ^ (p[..i].iter().filter(|&y| y > x).count() % 2 == 1)
    })
}

type Vector = [i8; 3];
const NORMAL: [Vector; 6] = [
    [0, 1, 0],
    [1, 0, 0],
    [0, 0, 1],
    [0, -1, 0],
    [-1, 0, 0],
    [0, 0, -1],
];
const RIGHT: [Vector; 6] = [
    [1, 0, 0],
    [0, 0, -1],
    [1, 0, 0],
    [1, 0, 0],
    [0, 0, 1],
    [-1, 0, 0],
];
const DOWN: [Vector; 6] = [
    [0, 0, 1],
    [0, -1, 0],
    [0, -1, 0],
    [0, 0, -1],
    [0, -1, 0],
    [0, -1, 0],
];

fn dot(a: Vector, b: Vector) -> i8 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross([a, b, c]: Vector, [x, y, z]: Vector) -> Vector {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

fn rotate(mut v: Vector, turn: Turn) -> Vector {
    let axis = NORMAL[turn.face()];
    for _ in 0..turn.power() {
        let along = dot(axis, v);
        let across = cross(axis, v);
        v = array::from_fn(|i| axis[i] * along - across[i]);
    }
    v
}

fn index(n: usize, face: u8, pos: Vector) -> usize {
    let f = face as usize;
    let offset = |v| ((dot(pos, v) + n as i8 - 1) / 2) as usize;
    f * n * n + offset(DOWN[f]) * n + offset(RIGHT[f])
}

fn position(faces: &[u8], radius: i8) -> Vector {
    array::from_fn(|i| faces.iter().map(|&f| NORMAL[f as usize][i] * radius).sum())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stickers<const N: usize>(pub [u8; N]);

impl<const N: usize> Stickers<N> {
    pub const SIDE: usize = if N == 54 { 3 } else { 4 };

    pub fn parse(text: &str) -> Result<Self> {
        if text.len() != N {
            return Err(Error::Invalid("invalid-length"));
        }
        let mut colours = [0; N];
        let mut count = [0; 6];
        for (out, byte) in colours.iter_mut().zip(text.bytes()) {
            let colour = FACES
                .iter()
                .position(|&f| f == byte)
                .ok_or(Error::Invalid("unknown-colour"))?;
            *out = colour as u8;
            count[colour] += 1;
        }
        if count != [N / 6; 6] {
            return Err(Error::Invalid("colour-count"));
        }
        Ok(Self(colours))
    }

    pub fn solved() -> Self {
        Self(array::from_fn(|i| (i / (N / 6)) as u8))
    }

    pub fn is_solved(&self) -> bool {
        self.0
            .chunks_exact(N / 6)
            .all(|face| face.iter().all(|&x| x == face[0]))
    }

    // Destination to source, including the orientation of face stickers.
    pub fn permutation(turn: Turn) -> [usize; N] {
        let n = Self::SIDE;
        let r = n as i8 - 1;
        let mut perm = array::from_fn(|i| i);
        for src in 0..N {
            let f = src / (n * n);
            let x = 2 * (src % n) as i8 - r;
            let y = 2 * (src / n % n) as i8 - r;
            let pos = array::from_fn(|i| r * NORMAL[f][i] + x * RIGHT[f][i] + y * DOWN[f][i]);
            let depth = (r - dot(pos, NORMAL[turn.face()])) / 2;
            if turn.layers().contains(&(depth as usize)) {
                let normal = rotate(NORMAL[f], turn);
                let face = NORMAL.iter().position(|&v| v == normal).unwrap();
                perm[index(n, face as u8, rotate(pos, turn))] = src;
            }
        }
        perm
    }

    pub fn apply(mut self, moves: &[Turn]) -> Self {
        static THREE: LazyLock<[[usize; 54]; 18]> =
            LazyLock::new(|| array::from_fn(|m| Stickers::<54>::permutation(Turn(m))));
        static FOUR: LazyLock<[[usize; 96]; 54]> =
            LazyLock::new(|| array::from_fn(|m| Stickers::<96>::permutation(Turn(m))));
        for turn in moves {
            let from: &[usize] = if N == 54 {
                &THREE[turn.0]
            } else {
                &FOUR[turn.0]
            };
            self.0 = array::from_fn(|i| self.0[from[i]]);
        }
        self
    }

    fn corners(&self) -> Result<[u8; 8]> {
        let mut corners = [0; 8];
        let mut twists = 0;
        let mut used = [false; 8];
        for (slot, &faces) in CORNERS.iter().enumerate() {
            let pos = position(&faces, Self::SIDE as i8 - 1);
            let mut shown = faces.map(|f| self.0[index(Self::SIDE, f, pos)]);
            let twist = shown
                .iter()
                .position(|&x| x == 0 || x == 3)
                .ok_or(Error::Invalid("invalid-corner"))?;
            shown.rotate_left(twist);
            let piece = CORNERS
                .iter()
                .position(|&c| c == shown)
                .ok_or(Error::Invalid("invalid-or-mirrored-corner"))?;
            if used[piece] {
                return Err(Error::Invalid("duplicate-corner"));
            }
            used[piece] = true;
            corners[slot] = piece as u8;
            twists += twist;
        }
        if !twists.is_multiple_of(3) {
            return Err(Error::Invalid("twisted-corner"));
        }
        Ok(corners)
    }
}

fn edge(shown: [u8; 2]) -> Result<(usize, u8)> {
    EDGES
        .iter()
        .enumerate()
        .find_map(|(i, &[a, b])| {
            if shown == [a, b] {
                Some((i, 0))
            } else if shown == [b, a] {
                Some((i, 1))
            } else {
                None
            }
        })
        .ok_or(Error::Invalid("invalid-wing"))
}

impl Stickers<54> {
    pub fn validated_facelets(mut self) -> Result<String> {
        let mut labels = [u8::MAX; 6];
        for f in 0..6 {
            labels[self.0[9 * f + 4] as usize] = f as u8;
        }
        if labels.contains(&u8::MAX) {
            return Err(Error::Invalid("centre-count"));
        }
        self.0 = self.0.map(|x| labels[x as usize]);
        let corners = self.corners()?;
        let mut edges = [0; 12];
        let mut flip = 0;
        let mut used = [false; 12];
        for (i, &faces) in EDGES.iter().enumerate() {
            let pos = position(&faces, 2);
            let (piece, orientation) = edge(faces.map(|f| self.0[index(3, f, pos)]))?;
            if used[piece] {
                return Err(Error::Invalid("duplicate-wing"));
            }
            used[piece] = true;
            edges[i] = piece as u8;
            flip ^= orientation;
        }
        if flip != 0 {
            return Err(Error::FlippedEdge);
        }
        if odd(&edges) != odd(&corners) {
            return Err(Error::PermutationParity);
        }
        Ok(self.0.iter().map(|&x| FACES[x as usize] as char).collect())
    }
}

pub const fn centre_sticker(slot: usize) -> usize {
    slot / 4 * 16 + [5, 6, 9, 10][slot % 4]
}

#[derive(Clone, Copy)]
pub struct Pieces {
    pub centres: [u8; 24],
    pub wings: [u8; 24],
    pub odd_corners: bool,
}

impl Stickers<96> {
    pub fn pieces(&self) -> Result<Pieces> {
        let corners = self.corners()?;
        let centres = array::from_fn(|i| self.0[centre_sticker(i)]);
        let mut counts = [0; 6];
        for c in centres {
            counts[c as usize] += 1;
        }
        if counts != [4; 6] {
            return Err(Error::Invalid("centre-count"));
        }

        // A rigid rotation preserves the handedness of the two sticker
        // normals and the offset along their edge. This identifies each wing.
        let mut slots = [[[0; 2]; 2]; 12];
        let mut handedness = [0; 12];
        for (i, &[a, b]) in EDGES.iter().enumerate() {
            let centre = position(&[a, b], 3);
            let along = cross(NORMAL[a as usize], NORMAL[b as usize]);
            slots[i] = [-1, 1].map(|sign| {
                let pos = array::from_fn(|j| centre[j] + sign * along[j]);
                [index(4, a, pos), index(4, b, pos)]
            });
            if slots[i][0][0] > slots[i][1][0] {
                slots[i].swap(0, 1);
                handedness[i] = 1;
            }
        }
        let mut wings = [0; 24];
        let mut used = [false; 24];
        for (i, wing) in wings.iter_mut().enumerate() {
            let (piece, flip) = edge(slots[i / 2][i % 2].map(|j| self.0[j]))?;
            let side = (i % 2) as u8 ^ handedness[i / 2] ^ handedness[piece] ^ flip;
            *wing = 2 * piece as u8 + side;
            if used[*wing as usize] {
                return Err(Error::Invalid("duplicate-wing"));
            }
            used[*wing as usize] = true;
        }
        Ok(Pieces {
            centres,
            wings,
            odd_corners: odd(&corners),
        })
    }

    pub fn reduced(&self) -> Option<Stickers<54>> {
        let mut out = [0; 54];
        for (face, stickers) in self.0.as_chunks::<16>().0.iter().enumerate() {
            for (i, &colour) in stickers.iter().enumerate() {
                let small = |x: usize| [0, 1, 1, 2][x];
                let j = face * 9 + 3 * small(i / 4) + small(i % 4);
                if (i / 4 == 2 || i % 4 == 2) && out[j] != colour {
                    return None;
                }
                out[j] = colour;
            }
        }
        Some(Stickers(out))
    }
}
