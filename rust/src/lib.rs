mod coordinates;
mod four;
mod joint;
mod model;
mod pairing;
mod reduction;
mod scanner;
mod shorten;
mod three;

use godot::prelude::*;
use model::{Error, Result, Stickers, Turn};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};

struct CubeSolverExtension;

#[gdextension]
unsafe impl ExtensionLibrary for CubeSolverExtension {}

struct Search<'a>(&'a AtomicBool);

impl Search<'_> {
    fn check(&self) -> Result<()> {
        if self.0.load(Ordering::Relaxed) {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }

    fn solve(&self, facelets: &str, size: i64) -> Result<Vec<Turn>> {
        self.check()?;
        match size {
            3 => {
                let cube = Stickers::<54>::parse(facelets)?;
                let moves = three::solve(cube, self)?;
                self.verify(cube, moves)
            }
            4 => {
                let cube = Stickers::<96>::parse(facelets)?;
                let moves = four::solve(cube, self)?;
                self.verify(cube, moves)
            }
            _ => Err(Error::Invalid("invalid-length")),
        }
    }

    fn verify<const N: usize>(&self, cube: Stickers<N>, moves: Vec<Turn>) -> Result<Vec<Turn>> {
        self.check()?;
        if cube.apply(&moves).is_solved() {
            Ok(moves)
        } else {
            Err(Error::Search)
        }
    }
}

// Only owned Rust values cross the thread boundary. All Godot objects and
// collections are constructed on the caller's thread.
struct Job {
    cancel: Arc<AtomicBool>,
    worker: JoinHandle<Result<Vec<Turn>>>,
}

#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct CubeSolver {
    job: Option<Job>,
}

fn response(result: Result<Vec<Turn>>) -> VarDictionary {
    match result {
        Ok(moves) => {
            let tokens: PackedStringArray = moves
                .iter()
                .map(|m| GString::from(&m.to_string()))
                .collect();
            vdict! { "status" => "ok", "moves" => &tokens }
        }
        Err(Error::Invalid(reason)) => vdict! { "status" => "invalid", "error" => reason },
        Err(Error::FlippedEdge) => vdict! { "status" => "invalid", "error" => "flipped-edge" },
        Err(Error::PermutationParity) => {
            vdict! { "status" => "invalid", "error" => "permutation-parity" }
        }
        Err(Error::Cancelled) => vdict! { "status" => "cancelled" },
        Err(Error::Search) => {
            vdict! { "status" => "error", "error" => "Could not verify a solution." }
        }
    }
}

#[godot_api]
impl CubeSolver {
    #[func]
    fn scan_colors(samples: PackedColorArray) -> VarDictionary {
        let rgb: Vec<_> = samples.as_slice().iter().map(|s| [s.r, s.g, s.b]).collect();
        let Some(reading) = scanner::classify(&rgb) else {
            return VarDictionary::new();
        };
        let text: String = reading
            .labels
            .iter()
            .map(|&i| b"URFDLB"[i] as char)
            .collect();
        let uncertain = PackedInt32Array::from(reading.uncertain.as_slice());
        vdict! { "facelets" => text.as_str(), "uncertain" => &uncertain }
    }

    #[func]
    fn scan_orientation(facelets: GString) -> VarDictionary {
        match scanner::check(&facelets.to_string()) {
            Ok(code) => {
                let turns: PackedInt32Array =
                    (0..6).map(|i| ((code >> (2 * i)) & 3) as i32).collect();
                vdict! { "status" => "ok", "turns" => &turns }
            }
            Err(reason) => vdict! { "status" => reason },
        }
    }

    #[func]
    fn scan_autofix(samples: PackedColorArray, original: GString) -> VarDictionary {
        let rgb: Vec<_> = samples.as_slice().iter().map(|s| [s.r, s.g, s.b]).collect();
        let Some((text, code)) = scanner::autofix(&rgb, &original.to_string()) else {
            return VarDictionary::new();
        };
        let turns: PackedInt32Array = (0..6).map(|i| ((code >> (2 * i)) & 3) as i32).collect();
        vdict! { "facelets" => text.as_str(), "turns" => &turns }
    }

    #[func]
    fn parse_turn(token: GString, size: i64) -> VarDictionary {
        let Ok(turn) = token.to_string().parse::<Turn>() else {
            return VarDictionary::new();
        };
        let layers = turn.layers();
        if size != 4 && (size != 3 || *layers.end() > 0) {
            return VarDictionary::new();
        }
        vdict! {
            "face" => turn.face() as i64,
            "power" => turn.power() as i64,
            "first_layer" => *layers.start() as i64,
            "last_layer" => *layers.end() as i64,
        }
    }

    #[func]
    fn solve(facelets: GString, size: i64) -> VarDictionary {
        response(Search(&AtomicBool::new(false)).solve(&facelets.to_string(), size))
    }

    #[func]
    fn start(&mut self, facelets: GString, size: i64) -> bool {
        if self.job.is_some() {
            return false;
        }
        let input = facelets.to_string();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let Ok(worker) = thread::Builder::new()
            .name("cube-solver".into())
            .spawn(move || Search(&flag).solve(&input, size))
        else {
            return false;
        };
        self.job = Some(Job { cancel, worker });
        true
    }

    #[func]
    fn cancel(&self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }

    #[func]
    fn poll(&mut self) -> VarDictionary {
        let Some(job) = self.job.take_if(|job| job.worker.is_finished()) else {
            return VarDictionary::new();
        };
        let result = job.worker.join().unwrap_or(Err(Error::Search));
        if job.cancel.load(Ordering::Relaxed) {
            response(Err(Error::Cancelled))
        } else {
            response(result)
        }
    }
}

impl Drop for CubeSolver {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
            let _ = job.worker.join();
        }
    }
}

#[cfg(test)]
mod tests;
