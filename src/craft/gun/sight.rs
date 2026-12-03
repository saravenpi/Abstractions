//! The aimed point: where the ray of the view through the crosshair first meets the ground, a
//! collider or an animal, or its far end. A round leaves the muzzle toward that point, so in first
//! and in third person it lands where the crosshair is, though the muzzle is off the view.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::tune::{AIM_RANGE, AIM_SHORT};
use crate::avatar::Own;
use crate::avatar::strike::sense::{Parts, first};
use crate::avatar::strike::{Land, Meets, Solids};
use crate::fauna::Live;

/// What the ray of the view can meet: the colliders, the drawn ground and the animals.
#[derive(SystemParam)]
pub struct Sight<'w, 's> {
    /// The colliders of the world.
    world: SpatialQuery<'w, 's>,
    /// Render space, the height field and the drawn ground.
    land: Land<'w>,
    /// The boxes of the parts of the animals.
    parts: Parts<'w, 's>,
    /// The animals still alive.
    creatures: Query<'w, 's, (), Live>,
    /// The local player, whose own body the ray passes through.
    own: Own<'w, 's>,
}

impl Sight<'_, '_> {
    /// Returns the point the view at `from` looking along `look` aims at.
    pub fn point(&self, view: (Vec3, Vec3)) -> Vec3 {
        let own = self
            .own
            .body()
            .map_or(Entity::PLACEHOLDER, |(player, _)| player);
        let solids = Solids::new(&self.world, &self.land, own);
        aimed(view, |a, b| {
            let wall = solids.meet(a, b).map(|touch| touch.at);
            let seg = [a, wall.unwrap_or(b)];
            let animal = first(&self.parts, &self.creatures, (seg, seg), 0.0);
            animal.map(|(_, _, at)| at).or(wall)
        })
    }
}

/// Returns the point the view at `from` looking along `look` aims at: the first point `meets`
/// finds on the ray out to [`AIM_RANGE`], or the far end of the ray.
pub fn aimed((from, look): (Vec3, Vec3), meets: impl Fn(Vec3, Vec3) -> Option<Vec3>) -> Vec3 {
    let far = from + look.normalize_or(Vec3::NEG_Z) * AIM_RANGE;
    meets(from, far).unwrap_or(far)
}

/// Returns the way a round leaves `muzzle` to reach `point` aimed along `look`. A point less than
/// [`AIM_SHORT`] ahead of the muzzle, such as a leaf between the camera and the robot, is passed
/// by: the round then flies to the far end of the ray instead.
pub fn toward(muzzle: Vec3, point: Vec3, (from, look): (Vec3, Vec3)) -> Vec3 {
    let look = look.normalize_or(Vec3::NEG_Z);
    let target = match (point - muzzle).dot(look) < AIM_SHORT {
        true => from + look * AIM_RANGE,
        false => point,
    };
    (target - muzzle).normalize_or(look)
}
