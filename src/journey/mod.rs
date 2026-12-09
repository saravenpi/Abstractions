//! The journey: an achievement tree and the default quests that walk the player along it, from
//! the first steps to the first orbit, another world and back. It guides and never blocks.
//!
//! - [`deed`] names what the game can prove the player did; [`node`] is one achievement, as
//!   data; [`tree`] is the whole tree, a root at the landing and four branches.
//! - [`progress`] is what one player has done in one world; [`track`] raises it from what the
//!   game says; [`judge`] unlocks the nodes it proves and tells the player.
//! - [`quest`] is the chain of the quests, one current step at a time.
//! - [`save`] and [`keep`] keep the journey per world and per player.
//! - [`screen`] is the full screen of the quests and the achievements; [`hud`] is the line of
//!   the current step over the game.
//!
//! The journey reads the areas under it and none of them knows it. A deed is read from the
//! state of the game where it can be, so a world saved before the journey is credited with
//! what it holds.

pub mod deed;
pub mod hud;
pub mod judge;
pub mod keep;
pub mod node;
pub mod notice;
pub mod progress;
pub mod quest;
pub mod save;
pub mod screen;
pub mod track;
pub mod tree;

#[cfg(test)]
mod tests_hud;
#[cfg(test)]
mod tests_judge;
#[cfg(test)]
mod tests_notice;
#[cfg(test)]
mod tests_onward;
#[cfg(test)]
mod tests_quest;
#[cfg(test)]
mod tests_save;
#[cfg(test)]
mod tests_servers;
#[cfg(test)]
mod tests_tree;
#[cfg(test)]
mod tests_unlock;

use bevy::prelude::*;

pub use progress::Progress;
pub use screen::{Journey, shown};

use crate::saves::ActiveWorld;
use crate::screens::playing;

/// The order of a frame of the journey.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// The journey of a world that was just made active is read.
    Load,
    /// A world saved before the journey is credited with what its file proves.
    Credit,
    /// The trackers raise the deeds.
    Track,
    /// The nodes the deeds prove are unlocked.
    Judge,
    /// The journey is kept for the next save.
    Keep,
}

/// Puts the phases of a frame in order.
fn order(app: &mut App) {
    let phases = (
        Phase::Load,
        Phase::Credit,
        Phase::Track,
        Phase::Judge,
        Phase::Keep,
    );
    app.configure_sets(Update, phases.chain());
}

/// Registers the journey: its state, its trackers, its screen and its line on the HUD.
pub(crate) fn plugin(app: &mut App) {
    let changed = resource_changed::<Progress>;
    let loading = keep::load.run_if(resource_added::<ActiveWorld>);
    let judging = playing.pipe(judge::judge).run_if(changed);
    let keeping = (
        keep::store.run_if(changed),
        keep::settle.run_if(keep::recounting),
    );
    app.init_resource::<Progress>()
        .init_resource::<keep::Recount>()
        .add_systems(
            Update,
            (
                loading.in_set(Phase::Load),
                judging.in_set(Phase::Judge),
                keeping.in_set(Phase::Keep),
            ),
        );
    order(app);
    app.add_plugins((track::plugin, screen::plugin, hud::plugin));
}
