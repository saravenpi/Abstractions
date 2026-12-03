//! Where the field guide of a player is kept for a world on a server. The world file there is the
//! server's and the guide is each player's own, so it stays on their machine, in a small file beside
//! the worlds, named after the server world as the journey is. Nothing of it is sent. The systems
//! here read the guide when a world opens and write it back when it changes, into the world file or
//! into the file of this machine.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::seen::Seen;
use crate::life::SpeciesId;
use crate::saves::{ActiveWorld, SaveDir, Unsaved, WorldSave, server_key};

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

/// Where the field guide of a server world is kept, when the world is one.
type Remote<'w> = (Option<Res<'w, Unsaved>>, Option<Res<'w, SaveDir>>);

/// Reads the seen species of the world that was just made active: from its file, or for a world on
/// a server from the file of this machine, so a guest who comes back still knows the animals met.
/// A world without any starts with none.
pub(super) fn load(
    active: Option<Res<ActiveWorld>>,
    (unsaved, dir): Remote,
    mut seen: ResMut<Seen>,
) {
    let Some(active) = active.filter(|active| active.is_added()) else {
        return;
    };
    let save = &active.0.save;
    let own = match (unsaved, dir) {
        (Some(_), Some(dir)) => read(&path(&dir.0, save)),
        _ => None,
    };
    *seen = Seen(
        own.unwrap_or_else(|| save.seen.clone())
            .into_iter()
            .collect(),
    );
}

/// Writes the seen species into the active world whenever they change, so the next save keeps them.
/// For a world on a server it also writes the file of this machine, once the world is loaded.
pub(super) fn store(seen: Res<Seen>, active: Option<ResMut<ActiveWorld>>, (unsaved, dir): Remote) {
    let Some(mut active) = active.filter(|_| seen.is_changed()) else {
        return;
    };
    let mut saved: Vec<SpeciesId> = seen.0.iter().copied().collect();
    saved.sort();
    if let (Some(_), Some(dir), false) = (unsaved, dir, active.is_added()) {
        let path = path(&dir.0, &active.0.save);
        if let Err(error) = write(&path, &saved) {
            warn!(
                "could not keep the field guide in {}: {error}",
                path.display()
            );
        }
    }
    if active.0.save.seen != saved {
        active.0.save.seen = saved;
    }
}
