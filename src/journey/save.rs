//! Where a journey is kept. In a world of this machine it rides in the world file, as an
//! optional table: a file from before the journey has none and loads with nothing unlocked. On
//! a server the world file is the server's, so the journey of each player stays on their own
//! machine, in a small file beside the worlds, named after the server world. Nothing of it is sent.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::progress::Progress;
use crate::saves::{WorldSave, server_key};

/// Returns the journey kept in `save`, or nothing when it has none or it does not read.
pub fn saved(save: &WorldSave) -> Option<Progress> {
    save.journey.clone()?.try_into().ok()
}

/// Returns `progress` as the table a world file keeps.
pub fn kept(progress: &Progress) -> Option<toml::Value> {
    toml::Value::try_from(progress).ok()
}

/// Returns the file that keeps the journey of this player in the server world `save`, for the
/// worlds folder `dir`: `journeys/<key>.toml` beside it, the key being [`server_key`], so two servers
/// that run the same seed keep two journeys.
pub fn remote_path(dir: &Path, save: &WorldSave) -> PathBuf {
    let base = dir.parent().unwrap_or(dir);
    base.join("journeys")
        .join(format!("{}.toml", server_key(save)))
}

/// Returns the file a journey on a server of `seed` was kept in before the files were told apart by
/// server: `journeys/<seed>.toml`. It is read when the new file is not there yet, and never written.
pub fn old_path(dir: &Path, seed: u64) -> PathBuf {
    let base = dir.parent().unwrap_or(dir);
    base.join("journeys").join(format!("{seed}.toml"))
}

/// Reads the journey in the file `path`, or nothing when there is none or it does not read.
pub fn read(path: &Path) -> Option<Progress> {
    let text = fs::read_to_string(path).ok()?;
    toml::from_str(&text).ok()
}

/// Writes `progress` into the file `path`: a temporary file first, then a rename.
pub fn write(path: &Path, progress: &Progress) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let text = toml::to_string(progress).map_err(io::Error::other)?;
    let temporary = path.with_extension("toml.tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, path)
}
