//! What the hold of the ship flown fits for mining: the lasers that fire and where they aim, the
//! collector, and the heat and the power of the ship with its lasers at rest and firing.
//!
//! The lasers on turrets fire when there are any, aimed where the pilot looks; else those on fixed
//! mounts, aimed where the nose points. The others rest.

use abstractions_net::chest::PlacedProp;
use bevy::prelude::*;

use super::super::current;
use crate::craft::chest::ChestWorld;
use crate::craft::chest::hold::{self, Holds};
use crate::craft::fit::{Budget, Fitting, Mount, Point};
use crate::ship::board::{Fleet, piloting};

/// The mining fittings of the ship flown and what they spend.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Rig {
    /// Lasers that fire together.
    pub lasers: u8,
    /// True when those lasers sit on turrets and aim where the pilot looks.
    pub turret: bool,
    /// True when a collector is fitted.
    pub collector: bool,
    /// Watts of heat made over what the radiators shed while the lasers rest: negative cools.
    pub idle: f32,
    /// Watts of heat made over what the radiators shed while the lasers fire.
    pub firing: f32,
    /// Watts the reactor lacks while the lasers fire: zero when it gives enough.
    pub short: f32,
}

/// Returns the mining fittings of the ship whose hold is `prop`.
pub fn rig_of(prop: &PlacedProp) -> Rig {
    let laser = |(point, fitting): &(Point, Option<Fitting>)| {
        fitting.is_some_and(Fitting::fired).then_some(point.mount)
    };
    let turret = hold::mounts(prop).any(|mount| laser(&mount) == Some(Mount::Turret));
    let kind = [Mount::Fixed, Mount::Turret][usize::from(turret)];
    let fires = |mount: &(Point, Option<Fitting>)| laser(mount) == Some(kind);
    let rests = |mount: &(Point, Option<Fitting>)| laser(mount).is_none();
    let idle = Budget::of(hold::mounts(prop).filter(rests).filter_map(|(_, f)| f));
    let firing = Budget::of(
        hold::mounts(prop)
            .filter(|mount| rests(mount) || fires(mount))
            .filter_map(|(_, f)| f),
    );
    Rig {
        lasers: hold::mounts(prop).filter(fires).count() as u8,
        turret,
        collector: hold::fittings(prop).any(|fitting| fitting == Fitting::Collector),
        idle: -idle.heat_left(),
        firing: -firing.heat_left(),
        short: (-firing.power_left()).max(0.0),
    }
}

/// Reads the mining fittings of the hold of the ship flown, the bare hull when it has none.
pub fn read(
    (world, holds, fleet): (Res<ChestWorld>, Res<Holds>, Option<Res<Fleet>>),
    mut rig: ResMut<Rig>,
) {
    let prop = current(&holds, fleet.as_deref()).and_then(|id| world.chests.find(id));
    let next = prop.map_or_else(rig_of_bare, rig_of);
    rig.set_if_neq(next);
}

/// Returns the rig of a bare hull: no laser, no collector, its own heat against its skin.
fn rig_of_bare() -> Rig {
    let bare = Budget::bare();
    Rig {
        idle: -bare.heat_left(),
        firing: -bare.heat_left(),
        ..Rig::default()
    }
}

/// Run condition: a collector is fitted and the pilot flies the ship.
pub fn collecting(rig: Option<Res<Rig>>, fleet: Option<Res<Fleet>>) -> bool {
    rig.is_some_and(|rig| rig.collector) && piloting(fleet)
}
