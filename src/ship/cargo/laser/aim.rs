//! Where the beam of the mining laser goes: from the hull along the nose for a fixed mount, or to
//! the point under the crosshair for a turret, as far as the laser spalls rock. Near the ship the
//! beam meets the colliders of the ground, a rock or a hull; beyond them the shape of the ground.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::meet::march;
use super::tune::SOLID_REACH;
use crate::craft::fit::reach;
use crate::craft::ground::Lies;
use crate::player::Player;
use crate::ship::body::Ship;
use crate::space::{Anchor, Frame, Location, Placed, up};
use crate::universe::BodyId;
use crate::view::CameraPose;
use crate::world::caves::CaveRock;
use crate::world::digs::Digs;
use crate::world::globe::Grain;
use crate::world::vox::Dug;
use crate::world::{Chunks, Terrain};

/// Metres past where the shape of the ground is met that a collider still counts as the ground:
/// the drawn ground and its shape differ by a little.
const SNAP: f32 = 2.0;

/// The beam of the laser this frame, in render space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    /// Where it leaves the hull.
    pub from: Vec3,
    /// Where it stops: what it met, or as far as the laser reaches.
    pub to: Vec3,
    /// The body and the place in its turning frame of the ground it met, if it met ground.
    pub ground: Option<(BodyId, DVec3)>,
}

/// What the beam is found from: the ship, the camera, the physics world and the ground.
#[derive(SystemParam)]
pub struct Sight<'w, 's> {
    space: SpatialQuery<'w, 's>,
    ships: Query<'w, 's, (Entity, &'static Placed), With<Ship>>,
    anchor: Res<'w, Anchor>,
    pose: Res<'w, CameraPose>,
    location: Res<'w, Location>,
    terrain: Option<Res<'w, Terrain>>,
    chunks: Res<'w, Chunks>,
    dug: Query<'w, 's, (), Or<(With<Dug>, With<CaveRock>)>>,
    through: Query<'w, 's, (), Or<(With<Player>, With<Lies>)>>,
}

impl Sight<'_, '_> {
    /// Returns the beam of the lasers, aimed where the pilot looks when they sit on a `turret`,
    /// else along the nose, over the ground of `digs`.
    pub fn beam(&self, turret: bool, digs: &Digs) -> Option<Beam> {
        let (ship, placed) = self.ships.iter().next()?;
        let from = self.anchor.to_render(placed.pos);
        let nose = self.anchor.rotation_to_render(placed.rot) * Vec3::NEG_Z;
        let (eye, look) = match turret {
            true => (self.pose.position, self.pose.rotation * Vec3::NEG_Z),
            false => (from, nose),
        };
        let range = reach() + eye.distance(from);
        let met = self.meet(ship, (eye, Dir3::new(look).ok()?), range, digs);
        let to = eye + look * met.map_or(range, |(t, _)| t);
        let body = self.location.body;
        let ground = met.filter(|(_, ground)| *ground);
        Some(Beam {
            from,
            to,
            ground: ground.map(|_| (body, self.anchor.to_frame(to))),
        })
    }

    /// Returns the local up at `at` in render space.
    pub fn up(&self, at: Vec3) -> Vec3 {
        up(&self.anchor, at)
    }

    /// Returns how far along the ray from `eye` along `look` it meets something within `range`
    /// metres, and whether that is ground: the nearer of the colliders and the shape of the ground.
    fn meet(
        &self,
        ship: Entity,
        (eye, look): (Vec3, Dir3),
        range: f32,
        digs: &Digs,
    ) -> Option<(f32, bool)> {
        let seen = |entity: Entity| entity != ship && !self.through.contains(entity);
        let filter = SpatialQueryFilter::default();
        let solid = self
            .space
            .cast_ray_predicate(eye, look, SOLID_REACH.min(range), true, &filter, &seen)
            .map(|hit| (hit.distance, self.is_ground(hit.entity)));
        let far = self.shape(eye, *look, range, digs).map(|t| (t, true));
        match (solid, far) {
            (Some(near), Some(shape)) if near.0 > shape.0 + SNAP => Some(shape),
            (near, shape) => near.or(shape),
        }
    }

    /// Returns true when `entity` is ground: loaded terrain, dug ground or the rock of a cave.
    fn is_ground(&self, entity: Entity) -> bool {
        self.chunks.is_terrain(entity) || self.dug.contains(entity)
    }

    /// Returns how far along the ray from `eye` along `look` it meets the shape of the ground of the
    /// planet underfoot, its craters in `digs` dug out, within `range` metres.
    fn shape(&self, eye: Vec3, look: Vec3, range: f32, digs: &Digs) -> Option<f32> {
        let terrain = self.terrain.as_deref()?;
        let Frame::Surface(body) = self.anchor.frame else {
            return None;
        };
        let globe = terrain.globe();
        let radius = globe.radius();
        let gap = |at: DVec3| {
            let dir = at.normalize_or(DVec3::Y);
            let ground =
                f64::from(globe.height_seen(dir, Grain::Fine) - digs.depth_at(body, dir, radius));
            at.length() - radius - ground
        };
        let from = self.anchor.to_frame(eye);
        let way = self.anchor.rotation.inverse() * look.as_dvec3();
        march(gap, (from, way), (0.0, f64::from(range))).map(|t| t as f32)
    }
}
