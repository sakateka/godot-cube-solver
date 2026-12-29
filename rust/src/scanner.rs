//! Camera samples follow the same URFDLB order as the solver. No images are retained.
use crate::{four, model::Stickers};
use std::array;

type Lab = [f32; 3];

// Initial sRGB references only. The six measured groups replace these after capture.
const PALETTE: [[f32; 3]; 6] = [
    [0.95, 0.95, 0.95],
    [0.83, 0.12, 0.18],
    [0.1, 0.69, 0.32],
    [0.98, 0.9, 0.1],
    [1.0, 0.48, 0.08],
    [0.08, 0.36, 0.85],
];

fn lab(rgb: [f32; 3]) -> Lab {
    let [r, g, b] = rgb.map(|x| {
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    });
    let f = |x: f32| {
        if x > 0.008856 {
            x.cbrt()
        } else {
            7.787 * x + 16.0 / 116.0
        }
    };
    let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047);
    let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn distance(a: Lab, b: Lab) -> f32 {
    // Give shadows less influence than differences in chromaticity.
    0.4 * (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

// Hungarian assignment with one slot per sticker. Repeating each reference n/6
// times enforces the exact colour counts even when reds and oranges overlap.
fn assign(samples: &[Lab], refs: &[Lab; 6]) -> Vec<usize> {
    let n = samples.len();
    let costs: Vec<_> = samples
        .iter()
        .map(|&s| refs.map(|r| distance(s, r)))
        .collect();
    let colour = |j: usize| (j - 1) / (n / 6);
    let mut row = vec![0; n + 1];
    let mut prev = vec![0; n + 1];
    let mut u = vec![0.0; n + 1];
    let mut v = vec![0.0; n + 1];
    for i in 1..=n {
        row[0] = i;
        let mut j = 0;
        let mut used = vec![false; n + 1];
        let mut slack = vec![f32::INFINITY; n + 1];
        while row[j] != 0 {
            used[j] = true;
            let r = row[j];
            let mut next = 0;
            for k in 1..=n {
                if used[k] {
                    continue;
                }
                let cost = costs[r - 1][colour(k)] - u[r] - v[k];
                if cost < slack[k] {
                    slack[k] = cost;
                    prev[k] = j;
                }
                if slack[k] < slack[next] {
                    next = k;
                }
            }
            let delta = slack[next];
            for k in 0..=n {
                if used[k] {
                    u[row[k]] += delta;
                    v[k] -= delta;
                } else {
                    slack[k] -= delta;
                }
            }
            j = next;
        }
        while j != 0 {
            row[j] = row[prev[j]];
            j = prev[j];
        }
    }
    let mut labels = vec![0; n];
    for j in 1..=n {
        labels[row[j] - 1] = colour(j);
    }
    labels
}

pub struct Reading {
    pub labels: Vec<usize>,
    pub uncertain: Vec<i32>,
}

pub fn classify(rgb: &[[f32; 3]]) -> Option<Reading> {
    if !matches!(rgb.len(), 9 | 16 | 54 | 96)
        || rgb.iter().flatten().any(|x| !(0.0..=1.0).contains(x))
    {
        return None;
    }
    let samples: Vec<_> = rgb.iter().copied().map(lab).collect();
    let mut refs = PALETTE.map(lab);
    if rgb.len() < 54 {
        // A cyan-leaning blue can be closer to white than to the deep blue
        // reference. Include it only for previews, before all six faces exist.
        let sky_blue = lab([0.20, 0.65, 0.91]);
        let labels = samples
            .iter()
            .map(|&s| {
                let mut costs = refs.map(|r| distance(s, r));
                costs[5] = costs[5].min(distance(s, sky_blue));
                (0..6)
                    .min_by(|&a, &b| costs[a].total_cmp(&costs[b]))
                    .unwrap()
            })
            .collect();
        return Some(Reading {
            labels,
            uncertain: Vec::new(),
        });
    }

    // Fix the six 3x3 centres to distinct colours. A 4x4 has no fixed centres.
    let mut labels = vec![0; samples.len()];
    let mut free = Vec::new();
    if samples.len() == 54 {
        let centres: [Lab; 6] = array::from_fn(|i| samples[9 * i + 4]);
        for (i, c) in assign(&centres, &refs).into_iter().enumerate() {
            labels[9 * i + 4] = c;
            refs[c] = centres[i];
        }
    }
    for (i, &sample) in samples.iter().enumerate() {
        if samples.len() != 54 || i % 9 != 4 {
            free.push(sample);
        }
    }
    for _ in 0..6 {
        let mut fitted = assign(&free, &refs).into_iter();
        let mut sums = [[0.0; 3]; 6];
        let mut changed = false;
        for (i, &s) in samples.iter().enumerate() {
            if samples.len() != 54 || i % 9 != 4 {
                let c = fitted.next().unwrap();
                changed |= labels[i] != c;
                labels[i] = c;
            }
            for (out, x) in sums[labels[i]].iter_mut().zip(s) {
                *out += x;
            }
        }
        refs = sums.map(|s| s.map(|x| x / (samples.len() / 6) as f32));
        if !changed {
            break;
        }
    }
    // Without six distinguishable colours the quotas can invent a solved cube.
    if refs
        .iter()
        .enumerate()
        .any(|(i, &r)| refs[..i].iter().any(|&p| distance(p, r) < 64.0))
    {
        return None;
    }
    let mut uncertain = Vec::new();
    for (i, &s) in samples.iter().enumerate() {
        let c = labels[i];
        let d = distance(s, refs[c]).sqrt();
        if d > 30.0 || (0..6).any(|k| k != c && distance(s, refs[k]).sqrt() < d + 8.0) {
            uncertain.push(i as i32);
        }
    }
    Some(Reading { labels, uncertain })
}

fn rotate(face: &mut [u8], side: usize) {
    let mut copy = [0; 16];
    copy[..face.len()].copy_from_slice(face);
    for (i, dst) in face.iter_mut().enumerate() {
        *dst = copy[(side - 1 - i % side) * side + i / side];
    }
}

// Honour a valid guided scan. Otherwise only correct rotations if every valid
// combination produces the same stickers (some faces have rotational symmetry).
fn orientations<const N: usize>(
    input: Stickers<N>,
    valid: impl Fn(Stickers<N>) -> bool,
) -> Result<usize, &'static str> {
    if valid(input) {
        return Ok(0);
    }
    let mut found = None;
    let mut candidate = input;
    for code in 1usize..4096 {
        for face in candidate
            .0
            .chunks_exact_mut(N / 6)
            .take(1 + code.trailing_zeros() as usize / 2)
        {
            rotate(face, Stickers::<N>::SIDE);
        }
        if valid(candidate) {
            if found.is_some_and(|(prev, _)| prev != candidate) {
                return Err("ambiguous");
            }
            found.get_or_insert((candidate, code));
        }
    }
    found.map(|(_, code)| code).ok_or("invalid")
}

pub fn check(text: &str) -> Result<usize, &'static str> {
    match text.len() {
        54 => orientations(
            Stickers::<54>::parse(text).map_err(|_| "invalid")?,
            |cube| cube.validated_facelets().is_ok(),
        ),
        96 => orientations(
            Stickers::<96>::parse(text).map_err(|_| "invalid")?,
            |cube| four::validated(cube).is_ok(),
        ),
        _ => Err("invalid"),
    }
}

fn facelets(labels: &[usize]) -> String {
    labels.iter().map(|&c| b"URFDLB"[c] as char).collect()
}

// The guided scan already fixes the orientation. Only search nearby colour
// assignments when the fitted colours alone cannot explain the puzzle.
fn nearby(rgb: &[[f32; 3]], raw: &str, fit: &Reading) -> Option<String> {
    let samples: Vec<_> = rgb.iter().copied().map(lab).collect();
    let mut refs = [[0.0; 3]; 6];
    for (&c, sample) in fit.labels.iter().zip(&samples) {
        for (sum, &x) in refs[c].iter_mut().zip(sample) {
            *sum += x / (samples.len() / 6) as f32;
        }
    }
    let plausible = |i: usize, c: usize| {
        distance(samples[i], refs[c]).sqrt()
            <= distance(samples[i], refs[fit.labels[i]]).sqrt() + 10.0
    };
    let suspects: Vec<_> = (0..samples.len())
        .filter(|&i| {
            fit.uncertain.contains(&(i as i32)) || raw.as_bytes()[i] != b"URFDLB"[fit.labels[i]]
        })
        .collect();
    let mut best = None;
    let mut fewest = usize::MAX;
    let mut labels = fit.labels.clone();
    for (pos, &i) in suspects.iter().enumerate() {
        for &j in &suspects[..pos] {
            if labels[i] == labels[j] || !plausible(i, labels[j]) || !plausible(j, labels[i]) {
                continue;
            }
            labels.swap(i, j);
            let text = facelets(&labels);
            labels.swap(i, j);
            let changes = text
                .bytes()
                .zip(raw.bytes())
                .filter(|(a, b)| a != b)
                .count();
            if changes > fewest || !valid(&text) {
                continue;
            }
            // Multiple equally small fixes are for the user to resolve.
            best = (changes < fewest).then_some(text);
            fewest = changes;
        }
    }
    best
}

fn valid(text: &str) -> bool {
    match text.len() {
        54 => Stickers::<54>::parse(text).is_ok_and(|s| s.validated_facelets().is_ok()),
        96 => Stickers::<96>::parse(text).is_ok_and(|s| four::validated(s).is_ok()),
        _ => false,
    }
}

pub fn autofix(rgb: &[[f32; 3]], raw: &str) -> Option<(String, usize)> {
    if rgb.len() != raw.len() || !matches!(rgb.len(), 54 | 96) {
        return None;
    }
    let fit = classify(rgb)?;
    // A unique rotation requires no colour edits.
    match check(raw) {
        Ok(code) => return Some((raw.to_owned(), code)),
        Err("ambiguous") => return None,
        _ => {}
    }
    let text = facelets(&fit.labels);
    if text != raw {
        match check(&text) {
            Ok(code) => return Some((text, code)),
            Err("ambiguous") => return None,
            _ => {}
        }
    }
    nearby(rgb, raw, &fit).map(|text| (text, 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::parse_moves;

    #[test]
    fn fits_both_sizes_with_tinted_light_and_uneven_brightness() {
        let moves = parse_moves("R U F2 D B' L D2 F R2").unwrap();
        for stickers in [
            Stickers::<54>::solved().apply(&moves).0.to_vec(),
            Stickers::<96>::solved().apply(&moves).0.to_vec(),
        ] {
            let input: Vec<_> = stickers
                .iter()
                .enumerate()
                .map(|(i, &c)| {
                    let [r, g, b] = PALETTE[c as usize];
                    let brightness = 0.72 + (i * 7 % 11) as f32 * 0.025;
                    [r, g * 0.94, b * 0.82].map(|x| x * brightness)
                })
                .collect();
            let reading = classify(&input).unwrap();
            assert!(
                reading
                    .labels
                    .iter()
                    .zip(stickers)
                    .all(|(&x, c)| x == c as usize)
            );
        }
    }

    #[test]
    fn preview_distinguishes_sky_blue_from_cool_white() {
        let mut face = [[0.92, 0.95, 1.0]; 9];
        face[0] = [0.40, 0.60, 0.80];
        face[1] = [0.11, 0.62, 0.84];
        face[2] = [0.51, 0.80, 1.0];
        face[3] = [0.79, 0.84, 0.93];
        face[4] = [0.56, 0.60, 0.66];
        assert_eq!(classify(&face).unwrap().labels, [5, 5, 5, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn recovers_one_washed_out_blue_and_rejects_repeated_faces() {
        for area in [9, 16] {
            let mut rgb: Vec<_> = (0..6 * area).map(|i| PALETTE[i / area]).collect();
            rgb[5 * area] = [0.64, 0.72, 0.85];
            let raw: String = rgb
                .chunks(area)
                .map(|face| facelets(&classify(face).unwrap().labels))
                .collect();
            let solved: String = "URFDLB"
                .chars()
                .map(|c| c.to_string().repeat(area))
                .collect();
            assert_eq!(raw.as_bytes()[5 * area], b'U');
            assert_eq!(autofix(&rgb, &raw), Some((solved, 0)));
            rgb[5 * area..].fill(PALETTE[0]);
            assert!(autofix(&rgb, &raw).is_none());
        }
    }

    #[test]
    fn repairs_a_confusable_pair_only_when_supported_by_samples() {
        let mut labels: Vec<usize> = (0..54).map(|i| i / 9).collect();
        let mut rgb: Vec<_> = labels.iter().map(|&i| PALETTE[i]).collect();
        let solved = facelets(&labels);
        labels.swap(9, 36);
        let raw = facelets(&labels);
        let fit = Reading {
            labels,
            uncertain: vec![9, 36],
        };
        rgb[9] = PALETTE[4];
        rgb[36] = PALETTE[1];
        assert_eq!(nearby(&rgb, &raw, &fit), None);
        rgb[9] = [0.92, 0.30, 0.13];
        rgb[36] = rgb[9];
        assert_eq!(nearby(&rgb, &raw, &fit), Some(solved));
    }

    #[test]
    fn rejects_missing_or_bad_samples() {
        assert!(classify(&[[0.5; 3]; 96]).is_none());
        assert!(classify(&[[f32::NAN; 3]; 54]).is_none());
        assert!(classify(&[[0.0; 3]; 13]).is_none());
        assert_eq!(check(&"U".repeat(54)), Err("invalid"));
    }

    #[test]
    fn restores_rotated_faces_and_rejects_ambiguous_scans() {
        let turns = parse_moves("R U B2 F L D' U2 L2 R F2 D B' L' F' U").unwrap();
        let original = Stickers::<54>::solved().apply(&turns);
        let mut input = original;
        rotate(&mut input.0[18..27], 3);
        rotate(&mut input.0[45..54], 3);
        let code = orientations(input, |s| s.validated_facelets().is_ok()).unwrap();
        for (face, data) in input.0.as_chunks_mut::<9>().0.iter_mut().enumerate() {
            for _ in 0..(code >> (2 * face)) & 3 {
                rotate(data, 3);
            }
        }
        assert_eq!(input, original);
        let mut turned = original;
        rotate(&mut turned.0[..9], 3);
        assert_eq!(
            orientations(original, |s| s != original && s != turned),
            Err("ambiguous")
        );
    }
}
