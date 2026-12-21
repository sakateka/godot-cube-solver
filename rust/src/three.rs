//! Shared finish for a 3×3 and a reduced 4×4.
use crate::{
    Search,
    model::{Error, Result, Stickers, Turn, parse_moves},
};

// Limit the time spent looking for short solutions on positions such as the superflip.
const MAX_MOVES: u8 = 22;

pub fn solve(cube: Stickers<54>, search: &Search) -> Result<Vec<Turn>> {
    let facelets = cube.validated_facelets()?;
    if cube.is_solved() {
        return Ok(Vec::new());
    }
    search.check()?;
    let solution = min2phase::solve(&facelets, MAX_MOVES);
    search.check()?;
    parse_moves(&solution).map_err(|_| Error::Search)
}
