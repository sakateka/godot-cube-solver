//! Dense coordinates, numbered from the solved state.
const fn binomials() -> [[usize; 9]; 24] {
    let mut c = [[0; 9]; 24];
    let mut n = 0;
    while n < 24 {
        c[n][0] = 1;
        let mut k = 1;
        while k <= 8 && k <= n {
            c[n][k] = c[n - 1][k - 1] + c[n - 1][k];
            k += 1;
        }
        n += 1;
    }
    c
}

pub fn subset(mut mask: u32) -> usize {
    const CHOOSE: [[usize; 9]; 24] = binomials();
    let mut rank = 0;
    let mut count = 0;
    while mask != 0 {
        count += 1;
        rank += CHOOSE[mask.trailing_zeros() as usize][count];
        mask &= mask - 1;
    }
    rank
}

pub fn selected(values: &[u8], belongs: impl Fn(u8) -> bool) -> u32 {
    values
        .iter()
        .enumerate()
        .fold(0, |mask, (i, &v)| mask | (u32::from(belongs(v)) << i))
}
