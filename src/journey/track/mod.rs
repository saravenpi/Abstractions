//! The trackers: small systems that read what the game already says and raise the level of a
//! deed. Each one is gated by the message or the change it reads, so nothing here runs on a
//! frame where nothing happened. Most read the state of the game and not a moment of it, so a
//! world saved before the journey is credited with what it holds.
//!
//! - [`pack`] reads what the robot carries, wears and holds.
//! - [`craft`] reads the props put on the ground and the workshop.
//! - [`fauna`] reads the species met, the cuts and the bosses.
//! - [`flight`] reads the wingsuit and the ship.
//! - [`places`] reads the worlds walked on, the map, the autopilot and other players.
//! - [`worlds`] reads the class of ground of each world walked on.
//! - [`credit`] reads the file of a world saved before the journey.

pub mod craft;
pub mod credit;
pub mod fauna;
pub mod flight;
pub mod pack;
pub mod places;
pub mod worlds;

#[cfg(test)]
mod rig;
#[cfg(test)]
mod tests_craft;
#[cfg(test)]
mod tests_credit;
#[cfg(test)]
mod tests_fauna;
#[cfg(test)]
mod tests_flight;
#[cfg(test)]
mod tests_mine;
#[cfg(test)]
mod tests_pack;
#[cfg(test)]
mod tests_places;
#[cfg(test)]
mod tests_worlds;

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use super::Phase;
use super::deed::Deed;
use super::keep::recounting;
use super::progress::Progress;
use super::screen::Journey;
use crate::computer::{Computer, RouteStatus};
use crate::craft::chest::{Near, PropPlaced};
use crate::craft::harvest::Harvest;
use crate::craft::{Held, Pack};
use crate::fauna::BossSlain;
use crate::fauna::guide::{Guide, Seen};
use crate::map::Places;
use crate::net::{Players, Session};
use crate::player::Spread;
use crate::screens::playing;
use crate::ship::{ShipEvent, ShipTelemetry, seated};
use crate::space::on_foot;
use crate::universe::Universe;

/// Seconds between two counts of the animals met on the planet underfoot.
const COUNT: u64 = 5;

/// Raises `deed` to `level` when that is higher. It leaves the journey untouched otherwise, so
/// nothing that waits for a change of it runs.
pub fn note(progress: &mut ResMut<Progress>, deed: Deed, level: u32) {
    if progress.level(deed) < level {
        progress.raise(deed, level);
    }
}

/// Run condition: the journey has not seen the player in the world yet.
fn asleep(progress: Res<Progress>) -> bool {
    progress.level(Deed::Woke) == 0
}

/// Marks that the player is in the world, past the boot screen.
fn woke(mut progress: ResMut<Progress>) {
    note(&mut progress, Deed::Woke, 1);
}

/// Marks that the journey screen was opened.
fn journal(mut progress: ResMut<Progress>) {
    note(&mut progress, Deed::Journal, 1);
}

/// Registers the trackers that read the robot and what it makes.
fn hands(app: &mut App) {
    let carried = resource_exists_and_changed::<Pack>.or_else(recounting);
    let count = on_foot.and_then(on_timer(Duration::from_secs(COUNT)));
    let met = resource_exists_and_changed::<Seen>.or_else(count);
    app.add_systems(
        Update,
        (
            woke.run_if(playing.and_then(asleep)),
            pack::pack.run_if(carried),
            pack::held.run_if(resource_exists_and_changed::<Held>),
            craft::placed.run_if(on_message::<PropPlaced>),
            craft::station.run_if(resource_exists_and_changed::<Near>),
            fauna::animals.run_if(resource_exists::<Seen>.and_then(met)),
            fauna::cuts.run_if(on_message::<Harvest>),
            fauna::boss.run_if(on_message::<BossSlain>),
        )
            .in_set(Phase::Track),
    );
}

/// Registers the trackers that read flight, places and company.
fn travels(app: &mut App) {
    let aloft = || resource_exists::<ShipTelemetry>.and_then(seated);
    let charted = resource_exists_and_changed::<Universe>.or_else(recounting);
    let pinned = resource_exists_and_changed::<Places>.or_else(recounting);
    let joined =
        resource_exists_and_changed::<Session>.or_else(resource_exists_and_changed::<Players>);
    app.add_systems(
        Update,
        (
            flight::wings.run_if(on_message::<Spread>),
            flight::ship.run_if(on_message::<ShipEvent>),
            flight::aloft.run_if(aloft()),
            flight::beyond.run_if(aloft()),
            places::walk.run_if(on_foot),
            worlds::revisit.run_if(charted),
            places::pins.run_if(pinned),
            places::course.run_if(resource_exists_and_changed::<RouteStatus>),
            places::session.run_if(joined),
        )
            .in_set(Phase::Track),
    );
}

/// Registers every tracker.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Guide::Open), fauna::guide)
        .add_systems(OnEnter(Computer::Open), places::map)
        .add_systems(OnEnter(Journey::Open), journal)
        .add_systems(
            Update,
            credit::recount.run_if(recounting).in_set(Phase::Credit),
        );
    hands(app);
    travels(app);
}
