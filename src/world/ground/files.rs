//! The files of the ground materials, read from disk in the order of `lands::KINDS`.

use std::path::{Path, PathBuf};

use crate::world::lands::KINDS;

/// Directory under the working root, executable folder or manifest holding the ground PNGs.
const DIR: &str = "assets/ground";

/// Returns the path of `file` next to the running executable or inside a macOS bundle `Resources` folder.
fn exe_path(file: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let next = dir.join(DIR).join(file);
    if next.is_file() {
        return Some(next);
    }
    dir.parent()
        .map(|up| up.join("Resources").join(DIR).join(file))
        .filter(|p| p.is_file())
}

/// Returns the path of `file` under `assets/ground`, checking the working directory, the executable
/// directory and `CARGO_MANIFEST_DIR`.
fn path(file: &str) -> Option<PathBuf> {
    let local = Path::new(DIR).join(file);
    if local.is_file() {
        return Some(local);
    }
    if let Some(found) = exe_path(file) {
        return Some(found);
    }
    option_env!("CARGO_MANIFEST_DIR")
        .map(|root| Path::new(root).join(DIR).join(file))
        .filter(|p| p.is_file())
}

/// Returns the raw PNG bytes of `<name>-<kind>.png` from disk, or nothing when absent or unreadable.
pub fn read(name: &str, kind: &str) -> Option<Vec<u8>> {
    let file = format!("{name}-{kind}.png");
    std::fs::read(path(&file)?).ok()
}

/// Returns the raw PNG bytes of the `kind` map (`"albedo"` or `"pack"`) for all eight ground materials in
/// the order of [`KINDS`], or nothing when any file is absent or unreadable.
pub fn load(kind: &str) -> Option<[Vec<u8>; 8]> {
    let mut out = Vec::with_capacity(KINDS.len());
    for entry in KINDS {
        out.push(read(entry.name, kind)?);
    }
    out.try_into().ok()
}
