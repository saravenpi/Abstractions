//! The hold of the ship from the ship's side: which hold the ship in this machine has, what it
//! weighs on the flight, whether it stands at the home base for the workshop to build fittings
//! into, a new empty hold for a ship that has none in a world played alone, and the pack key that
//! opens it from the cockpit. What its mounts carry works from here too: the mining laser in
//! [`laser`], the collector that fills the hold in `collect`.

mod collect;
pub mod laser;

use std::time::Duration;

use abstractions_net::chest::PlaceableKind;
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use super::ShipSet;
use super::board::Fleet;
use super::body::Ship;
use super::save::saved;
use super::tune::{DOCK_REACH, SHIP_MASS};
use super::view::seated;
use crate::audio::AudioCue;
use crate::craft::chest::hold::{self, Holds};
use crate::craft::chest::{ChestScreen, ChestWorld, OpenChest};
use crate::home::Base;
use crate::saves::ActiveWorld;
use crate::screens::{in_control, playing};
use crate::settings::{Persistent, Settings};
use crate::space::Frame;
use crate::universe::BodyId;

/// Seconds between two weighings of the ship when nothing said its hold changed.
const WEIGH_EVERY: f32 = 1.0;

/// Returns the hold of the ship loaded in this machine: the player's own, or that of the friend
/// whose ship the player flies or rides.
pub fn current(holds: &Holds, fleet: Option<&Fleet>) -> Option<u64> {
    let owner = fleet.and_then(|fleet| fleet.active.or(fleet.riding));
    holds.of(owner, fleet.and_then(|fleet| fleet.joined))
}

/// Returns true when `ship` stands landed at `base`.
fn at_base(ship: &Ship, base: Option<&Base>) -> bool {
    let on =
        |base: &Base| ship.frame == Frame::Surface(base.body) && base.covers(ship.pos, DOCK_REACH);
    ship.landed && base.is_some_and(on)
}

/// Puts on the ship the mass of the hull with its crew, its fittings and its cargo, and notes its
/// hold as the one at the base while it stands landed there.
fn weigh(
    (world, mut holds, fleet): (Res<ChestWorld>, ResMut<Holds>, Option<Res<Fleet>>),
    (mut ship, base): (Single<&mut Ship>, Option<Res<Base>>),
) {
    let id = current(&holds, fleet.as_deref());
    let docked = id.filter(|_| at_base(&ship, base.as_deref()));
    if holds.docked != docked {
        holds.docked = docked;
    }
    let aboard = id
        .and_then(|id| world.chests.find(id))
        .map_or(0.0, hold::mass);
    let mass = f64::from(SHIP_MASS) + f64::from(aboard);
    if ship.mass != mass {
        ship.mass = mass;
    }
}

/// Takes the hold the saved ship of a world that becomes active had, to claim again. The holds of
/// other ships a server told stay.
fn load(active: Res<ActiveWorld>, mut holds: ResMut<Holds>) {
    holds.own = saved(Some(&active)).and_then(|state| state.hold);
    holds.claimed = false;
}

/// Gives the ship of a world played alone a new, empty hold when it has none in the world.
fn ensure(mut world: ResMut<ChestWorld>, mut holds: ResMut<Holds>) {
    let found = holds
        .own
        .and_then(|id| world.chests.find(id))
        .is_some_and(|prop| prop.kind == PlaceableKind::Hold);
    if world.remote || found {
        return;
    }
    let up = [0.0, 1.0, 0.0];
    let made = world
        .chests
        .place(BodyId::default(), up, 0.0, PlaceableKind::Hold);
    holds.own = made.map(|prop| prop.id);
}

/// Opens the hold of the ship on the pack key while the player sits in it, as a chest opens.
fn open(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (world, holds, fleet): (Res<ChestWorld>, Res<Holds>, Option<Res<Fleet>>),
    (mut chest, mut next): (ResMut<OpenChest>, ResMut<NextState<ChestScreen>>),
    mut cues: MessageWriter<AudioCue>,
) {
    if !keys.just_pressed(settings.controls.keys.pack) {
        return;
    }
    let Some(id) = current(&holds, fleet.as_deref()).filter(|id| world.chests.find(*id).is_some())
    else {
        return;
    };
    chest.id = Some(id);
    chest.selected = None;
    next.set(ChestScreen::Open);
    cues.write(AudioCue::UiConfirm);
}

/// Run condition: the chests of the world or which hold is whose changed.
fn stirred(world: Option<Res<ChestWorld>>, holds: Option<Res<Holds>>) -> bool {
    world.is_some_and(|world| world.is_changed()) || holds.is_some_and(|holds| holds.is_changed())
}

/// Registers the hold of the ship: read from the save, made where it is missing, weighed before
/// the flight steps and opened from the cockpit.
pub(super) fn plugin(app: &mut App) {
    let weighing = stirred
        .or_else(resource_exists_and_changed::<Fleet>)
        .or_else(on_timer(Duration::from_secs_f32(WEIGH_EVERY)));
    let closed = in_state(ChestScreen::Closed);
    let fresh = resource_added::<ActiveWorld>.and_then(resource_exists::<Holds>);
    app.add_systems(Update, load.run_if(fresh));
    laser::plugin(app);
    collect::plugin(app);
    app.add_systems(
        Update,
        (
            ensure.run_if(playing.and_then(stirred)),
            open.run_if(in_control.and_then(seated).and_then(closed)),
            weigh.run_if(weighing).before(ShipSet::Flight),
        )
            .chain()
            .after(load)
            .run_if(resource_exists::<Holds>.and_then(resource_exists::<ChestWorld>))
            .run_if(any_with_component::<Ship>),
    );
}
