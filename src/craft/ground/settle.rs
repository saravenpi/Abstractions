//! Settling: a thing on the ground rests on the ground under it once that ground is dug. A crater
//! pressed under a heap, or a hole carved under a tool, leaves it on the floor of the hole and not in
//! the air over it, and a heap spilled beside a fresh pit lies in the pit.
//!
//! Nothing is polled. A change of the craters or of the dug regions opens a look of [`SETTLE`]
//! seconds, during which the things drawn near the dig are set on the ground again each frame, and a
//! thing is set on it once when it is drawn. Where it rests is the rule of [`Under`]. Every game
//! reads the same ground, so in a session each one sets the thing on the same floor and the server
//! keeps the place it was told; alone the new place goes into the save.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::magnet::Pull;
use super::rest::Under;
use super::show::{Lies, show};
use super::tune::{FRESH, SETTLE};
use super::{Ground, save};
use crate::space::{Anchor, Placed};
use crate::world::Terrain;
use crate::world::digs::{DigStamp, Digs};
use crate::world::vox::{Lit, Recut, Vox};

/// The places the ground was just dug at, and how long the things near them are still looked at.
#[derive(Resource, Debug, Default)]
pub struct Stir {
    /// Seconds of the look left.
    left: f32,
    /// The fresh craters: the unit direction of each from the planet centre and its radius in metres.
    spots: Vec<(DVec3, f64)>,
    /// True while every thing drawn is looked at: the craters came in bulk, as when a world loads.
    wide: bool,
}

impl Stir {
    /// Returns true when a fresh crater may have lowered the ground under planet position `base`, on
    /// a planet of sea level `radius`.
    fn near(&self, base: DVec3, radius: f64) -> bool {
        let way = base.normalize_or(DVec3::Y);
        let reaches = |(dir, reach): &(DVec3, f64)| way.distance(*dir) * radius <= reach + 1.0;
        self.wide || self.spots.iter().any(reaches)
    }

    /// Lets `dt` seconds of the look pass, and forgets the fresh craters once it ends.
    fn pass(&mut self, dt: f32) {
        self.left -= dt;
        if self.left <= 0.0 {
            self.spots.clear();
            self.wide = false;
        }
    }
}

/// The ground as a system reads it to rest a thing: nothing before a planet is underfoot.
#[derive(SystemParam)]
pub struct Seat<'w> {
    /// The terrain view.
    terrain: Option<Res<'w, Terrain>>,
    /// The render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// The craters.
    digs: Option<Res<'w, Digs>>,
    /// The living dug regions.
    lit: Option<Res<'w, Lit>>,
}

/// Opens the look: the ground was dug. The craters pressed since the last look are remembered as
/// places to look at, or every thing drawn is looked at when they came in bulk.
fn stir(mut stir: ResMut<Stir>, digs: Option<Res<Digs>>, mut seen: Local<usize>) {
    stir.left = SETTLE;
    let Some(digs) = digs.filter(|digs| digs.is_changed()) else {
        return;
    };
    let all = digs.all();
    let fresh = all.len().saturating_sub(*seen);
    let spot = |stamp: &DigStamp| {
        let dir = DVec3::from_array(stamp.dir).normalize_or(DVec3::Y);
        (dir, f64::from(stamp.radius))
    };
    match (1..=FRESH).contains(&fresh) {
        true => stir.spots.extend(all[*seen..].iter().map(spot)),
        false => stir.wide = true,
    }
    *seen = all.len();
}

/// Run condition: the look is open, or a thing was just drawn.
fn due(stir: Res<Stir>, fresh: Query<(), Added<Lies>>) -> bool {
    stir.left > 0.0 || !fresh.is_empty()
}

/// Keeps `to` as the place of the thing `id` in the ground a game keeps alone. A server keeps its
/// own: there the thing is only drawn on the floor, the same floor in every game.
fn keep(ground: &mut ResMut<Ground>, id: u64, to: DVec3) {
    if ground.remote {
        return;
    }
    if let Some(lying) = ground.pile.lying.iter_mut().find(|lying| lying.id == id) {
        lying.at = to.to_array();
    }
}

/// Sets on the dug ground under it every thing just drawn and, while the look is open, every thing
/// drawn near a dig. A thing on its way into the robot is left to its flight.
fn settle(
    seat: Seat,
    (mut stir, mut ground): (ResMut<Stir>, ResMut<Ground>),
    time: Res<Time>,
    mut drawn: Query<(Ref<Lies>, &mut Placed, &mut Transform), Without<Pull>>,
) {
    let (Some(terrain), Some(anchor)) = (seat.terrain.as_deref(), seat.anchor.as_deref()) else {
        return;
    };
    let (digs, lit) = (seat.digs.as_deref(), seat.lit.as_deref());
    let under = Under {
        terrain,
        anchor,
        digs,
        lit,
    };
    let (armed, radius) = (stir.left > 0.0, terrain.globe().radius());
    for (lies, mut placed, mut shown) in &mut drawn {
        let lift = placed.rot * DVec3::Y * f64::from(lies.rise);
        let base = placed.pos - lift;
        let craters = lies.is_added() || stir.near(base, radius);
        let looked = armed || lies.is_added();
        let Some(to) = looked.then(|| under.rest(base, craters)).flatten() else {
            continue;
        };
        placed.pos = to + lift;
        shown.translation = anchor.to_render(placed.pos);
        keep(&mut ground, lies.id, to);
    }
    if armed {
        stir.pass(time.delta_secs());
    }
}

/// Registers the settling: after the things are drawn, before the ground goes into the save.
pub(super) fn plugin(app: &mut App) {
    let dug = resource_exists_and_changed::<Digs>
        .or_else(resource_exists_and_changed::<Vox>)
        .or_else(on_message::<Recut>);
    app.init_resource::<Stir>().add_systems(
        Update,
        (stir.run_if(dug), settle.run_if(due))
            .chain()
            .after(show)
            .before(save::store),
    );
}
