//! Where the field guide of a player is kept for a world on a server. The world file there is the
//! server's and the guide is each player's own, so it stays on their machine, in a small file beside
//! the worlds, named after the server world as the journey is. Nothing of it is sent.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::life::SpeciesId;
use crate::saves::{WorldSave, server_key};

/// The field guide of one player in one server world, as its file holds it.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    /// The species seen.
    seen: Vec<SpeciesId>,
}

/// Returns the file that keeps the field guide of this player in the server world `save`, for the
/// worlds folder `dir`: `guides/<key>.toml` beside it.
pub fn path(dir: &Path, save: &WorldSave) -> PathBuf {
    let base = dir.parent().unwrap_or(dir);
    base.join("guides")
        .join(format!("{}.toml", server_key(save)))
}

/// Reads the species seen from the file `path`, or nothing when there is none or it does not read.
pub fn read(path: &Path) -> Option<Vec<SpeciesId>> {
    let text = fs::read_to_string(path).ok()?;
    let kept: Kept = toml::from_str(&text).ok()?;
    Some(kept.seen)
}

/// Writes the species `seen` into the file `path`: a temporary file first, then a rename.
pub fn write(path: &Path, seen: &[SpeciesId]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let kept = Kept {
        seen: seen.to_vec(),
    };
    let text = toml::to_string(&kept).map_err(io::Error::other)?;
    let temporary = path.with_extension("toml.tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, path)
}
