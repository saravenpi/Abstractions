//! Where the beam of the mining laser goes: from the hull along the nose for a fixed mount, or to
//! the point under the crosshair for a turret, as far as the laser spalls rock. Near the ship the
//! beam meets the colliders of the ground, a rock or a hull; beyond them the shape of the ground.
//! A sea stops it at its surface: water takes 1 µm light within centimetres, so the beam never
//! reaches the sea floor.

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
use crate::world::{Chunks, Liquid, Terrain};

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
    /// The liquid of the sea it stopped on, if it met a sea.
    pub sea: Option<Liquid>,
}

/// What the beam meets: a thing, the ground, or the surface of the sea.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Met {
    Thing,
    Ground,
    Sea,
}

/// Query matching chunk and cave rock meshes hit by the mining laser.
type DugMask<'w, 's> = Query<'w, 's, (), Or<(With<Dug>, With<CaveRock>)>>;

/// Query matching actors and heaps ignored along the mining laser ray.
type SkipMask<'w, 's> = Query<'w, 's, (), Or<(With<Player>, With<Lies>)>>;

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
    dug: DugMask<'w, 's>,
    through: SkipMask<'w, 's>,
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
        let kind = met.map(|(_, kind)| kind);
        let ground =
            (kind == Some(Met::Ground)).then(|| (self.location.body, self.anchor.to_frame(to)));
        let liquid = self
            .terrain
            .as_deref()
            .map(|terrain| Liquid::of(terrain.globe()));
        Some(Beam {
            from,
            to,
            ground,
            sea: liquid.filter(|_| kind == Some(Met::Sea)),
        })
    }

    /// Returns the local up at `at` in render space.
    pub fn up(&self, at: Vec3) -> Vec3 {
        up(&self.anchor, at)
    }

    /// Returns how far along the ray from `eye` along `look` it meets something within `range`
    /// metres, and what: the nearer of the colliders and the shape of the ground. A sea surface
    /// before a collider wins, as the collider is the floor under it.
    fn meet(
        &self,
        ship: Entity,
        (eye, look): (Vec3, Dir3),
        range: f32,
        digs: &Digs,
    ) -> Option<(f32, Met)> {
        let seen = |entity: Entity| entity != ship && !self.through.contains(entity);
        let filter = SpatialQueryFilter::default();
        let solid = self
            .space
            .cast_ray_predicate(eye, look, SOLID_REACH.min(range), true, &filter, &seen)
            .map(|hit| {
                (
                    hit.distance,
                    [Met::Thing, Met::Ground][usize::from(self.is_ground(hit.entity))],
                )
            });
        let far = self.shape(eye, *look, range, digs);
        match (solid, far) {
            (Some(near), Some(sea)) if sea.1 == Met::Sea && near.0 > sea.0 => Some(sea),
            (Some(near), Some(shape)) if near.0 > shape.0 + SNAP => Some(shape),
            (near, shape) => near.or(shape),
        }
    }

    /// Returns true when `entity` is ground: loaded terrain, dug ground or the rock of a cave.
    fn is_ground(&self, entity: Entity) -> bool {
        self.chunks.is_terrain(entity) || self.dug.contains(entity)
    }

    /// Returns how far along the ray from `eye` along `look` it meets the shape of the ground of the
    /// planet underfoot, its craters in `digs` dug out, or the surface of its sea over it, within
    /// `range` metres, and which of the two.
    fn shape(&self, eye: Vec3, look: Vec3, range: f32, digs: &Digs) -> Option<(f32, Met)> {
        let terrain = self.terrain.as_deref()?;
        let Frame::Surface(body) = self.anchor.frame else {
            return None;
        };
        let globe = terrain.globe();
        let radius = globe.radius();
        let sea = f64::from(globe.sea_level());
        let floor = |at: DVec3| {
            let dir = at.normalize_or(DVec3::Y);
            f64::from(globe.height_seen(dir, Grain::Fine) - digs.depth_at(body, dir, radius))
        };
        let gap = |at: DVec3| at.length() - radius - floor(at).max(sea);
        let from = self.anchor.to_frame(eye);
        let way = self.anchor.rotation.inverse() * look.as_dvec3();
        let t = march(gap, (from, way), (0.0, f64::from(range)))?;
        let wet = floor(from + way * t) < sea;
        Some((t as f32, [Met::Ground, Met::Sea][usize::from(wet)]))
    }
}
