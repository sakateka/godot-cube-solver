// Build the search tables on the host. The extension embeds the resulting
// bytes, so neither the Godot editor nor the game writes a table cache.
#[path = "src/coordinates.rs"]
pub mod coordinates;
#[path = "build/four.rs"]
mod four;
#[path = "src/model.rs"]
pub mod model;
#[path = "src/reduction.rs"]
pub mod reduction;

fn save(name: &str, data: &[u8]) {
    let root = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(root.join(name), data).unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build");
    println!("cargo:rerun-if-changed=src/model.rs");
    println!("cargo:rerun-if-changed=src/coordinates.rs");
    println!("cargo:rerun-if-changed=src/reduction.rs");
    println!("cargo:rerun-if-changed=tables");
    four::generate();
}
