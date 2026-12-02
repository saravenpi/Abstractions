//! Loading the journey when a world starts and keeping it as it changes.

use bevy::prelude::*;

use super::progress::Progress;
use super::save::{kept, old_path, read, remote_path, saved, write};
use crate::saves::{ActiveWorld, SaveDir, Unsaved};

/// True on the frame a world was loaded: the trackers that read what the world already holds
/// run once, whether or not it changed.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Recount(pub bool);

/// Run condition: a world was just loaded.
pub fn recounting(recount: Res<Recount>) -> bool {
    recount.0
}

/// Where the journey of a server world is kept, when the world is one.
type Remote<'w> = (Option<Res<'w, Unsaved>>, Option<Res<'w, SaveDir>>);

/// Reads the journey of the world that was just made active: from its file, or for a world on
/// a server from the file of this machine. A world without one starts with nothing unlocked.
pub(super) fn load(
    active: Res<ActiveWorld>,
    (unsaved, dir): Remote,
    mut progress: ResMut<Progress>,
    mut recount: ResMut<Recount>,
) {
    let save = &active.0.save;
    let loaded = match (unsaved, dir) {
        (Some(_), Some(dir)) => {
            read(&remote_path(&dir.0, save)).or_else(|| read(&old_path(&dir.0, save.seed)))
        }
        _ => saved(save),
    };
    *progress = loaded.unwrap_or_default();
    recount.0 = true;
}

/// Writes the journey into the active world whenever it changes, so the next save keeps it. For
/// a world on a server it writes the file of this machine instead: it is small and changes
/// only when the player achieves something.
pub(super) fn store(
    progress: Res<Progress>,
    active: Option<ResMut<ActiveWorld>>,
    (unsaved, dir): Remote,
) {
    let Some(mut active) = active else {
        return;
    };
    let (Some(_), Some(dir)) = (unsaved, dir) else {
        let value = kept(&progress);
        if active.0.save.journey != value {
            active.0.save.journey = value;
        }
        return;
    };
    let path = remote_path(&dir.0, &active.0.save);
    if let Err(error) = write(&path, &progress) {
        warn!("could not keep the journey in {}: {error}", path.display());
    }
}

/// Ends the frame of a load.
pub(super) fn settle(mut recount: ResMut<Recount>) {
    recount.0 = false;
}
