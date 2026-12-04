//! A carcass at rest: it lies on the drawn ground under its body, tilted to the slope there, and lies
//! down on it again whenever that ground is drawn anew.
//!
//! A body that fell kept the height its root had when the animal was spawned, and a carcass drawn again
//! lay level on the finest ground under its middle: on a slope, or once its animal had walked uphill,
//! it lay in the ground.

use bevy::prelude::*;

use crate::fauna::beast::Beast;
use crate::fauna::cave::floor_or;
use crate::fauna::ground::Heights;
use crate::fauna::motion::root::yaw_of;
use crate::fauna::place::Spot;
use crate::space::Placed;
use crate::world::{Chunks, SolidGround, Terrain};

/// How a dead body lies in the flat frame of its animal, before it is laid on the ground.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Lain {
    /// The point of its pose it lies about.
    pub pivot: Vec3,
    /// How it is turned about that point on level ground.
    pub turn: Quat,
    /// Where in the frame, `(x, z)`, that point rests.
    pub at: Vec2,
    /// Where its middle lies from that point along the ground, `(x, z)`.
    pub middle: Vec2,
    /// Metres that point rests over the ground, along the normal of the ground.
    pub side: f32,
    /// Metres from its middle at which the ground under it is read: about half its length.
    pub reach: f32,
}

impl Lain {
    /// Returns the place of the root of the body lying as this says on `ground` of the frame `spot`: the
    /// plane of the ground read around its middle carries its resting point, and tilts the body with it.
    pub fn rest(&self, spot: &Spot, ground: &dyn Fn(Vec2) -> f32) -> Placed {
        let mid = self.at + self.middle;
        let reach = self.reach.max(0.05);
        let read = |d: Vec2| ground(mid + d * reach);
        let (east, west) = (read(Vec2::X), read(Vec2::NEG_X));
        let (north, south) = (read(Vec2::Y), read(Vec2::NEG_Y));
        let rise = Vec2::new(east - west, north - south) / (2.0 * reach);
        let height = 0.25 * (east + west + north + south) + rise.dot(self.at - mid);
        let normal = Vec3::new(-rise.x, 1.0, -rise.y).normalize();
        let turn = Quat::from_rotation_arc(Vec3::Y, normal) * self.turn;
        let land = Vec3::new(self.at.x, height, self.at.y) + normal * self.side;
        Placed {
            pos: spot.planet(land - turn * self.pivot),
            rot: (spot.rot * turn.as_dquat()).normalize(),
        }
    }

    /// Returns how a carcass lies about the ground point `at` under its torso, turned to face `facing`,
    /// a body `length` metres long: its pose is in its body frame, whose origin rests on the ground there.
    pub fn under(at: Vec2, facing: Vec3, length: f32) -> Self {
        Self {
            pivot: Vec3::ZERO,
            turn: Quat::from_rotation_y(yaw_of(facing)),
            at,
            middle: Vec2::ZERO,
            side: 0.0,
            reach: (0.5 * length).max(0.05),
        }
    }
}

/// Lays every carcass on the drawn ground under it, as the chunks draw it this frame: a carcass stays on
/// the ground when a chunk under it streams in at another level. A carcass in a cave lies on the floor
/// of its chamber.
pub fn settle(
    (terrain, chunks, under): (Res<Terrain>, Option<Res<Chunks>>, SolidGround),
    mut bodies: Query<(&Beast, &Lain, &mut Placed)>,
    heights: Local<Heights>,
) {
    if under.changed() {
        heights.clear();
    }
    heights.regrid();
    let (chunks, solid) = (chunks.as_deref(), under.solid());
    for (beast, lain, mut placed) in &mut bodies {
        let (spot, cave) = (beast.spot, beast.cave);
        let drawn = |x: f32, z: f32| heights.drawn(&solid, chunks, x, z);
        let surface = |p: Vec2| spot.ground_by(&terrain, p, drawn);
        let ground = |p: Vec2| floor_or(cave.as_ref(), p, &surface);
        placed.set_if_neq(lain.rest(&spot, &ground));
    }
}

/// Registers the laying of the carcasses on the drawn ground: in play, after the collapse of the bodies
/// that just died, while there is a carcass.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        settle
            .after(super::slump::slump)
            .run_if(any_with_component::<Lain>)
            .run_if(crate::screens::playing),
    );
}
