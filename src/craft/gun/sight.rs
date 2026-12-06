//! The aimed point: where the ray of the view through the crosshair first meets the ground, a
//! collider, an animal or the robot of another player, or its far end. A round leaves the muzzle
//! toward that point, raised by as much as it falls on the way when the ray met something, so in
//! first and in third person it lands where the crosshair is, though the muzzle is off the view.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::robots::puppet_reach;
use super::tune::{AIM_RANGE, AIM_SHORT};
use crate::avatar::Own;
use crate::avatar::strike::sense::{Parts, first};
use crate::avatar::strike::{Land, Meets, Solids};
use crate::fauna::Live;
use crate::net::{Remote, Remotes};
use crate::space::up;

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
    /// The other players, whose robots the ray meets as their rounds strike them.
    remotes: Option<Res<'w, Remotes>>,
    /// Where the puppets of the other players are.
    puppets: Query<'w, 's, &'static GlobalTransform, With<Remote>>,
}

impl Sight<'_, '_> {
    /// Returns the point the view at `from` looking along `look` aims at, for a round leaving
    /// `muzzle`.
    pub fn point(&self, view: (Vec3, Vec3), muzzle: Vec3) -> Vec3 {
        let own = self
            .own
            .body()
            .map_or(Entity::PLACEHOLDER, |(player, _)| player);
        let solids = Solids::new(&self.world, &self.land, own);
        aimed(view, |a, b| {
            let wall = solids.meet(a, b).map(|touch| touch.at);
            let seg = [a, wall.unwrap_or(b)];
            let animal = first(&self.parts, &self.creatures, (seg, seg), 0.0).map(|(_, _, at)| at);
            let robot = self.robot(seg, (muzzle, view.1));
            let nearer = |x: &Vec3, y: &Vec3| x.distance(a).total_cmp(&y.distance(a));
            animal.into_iter().chain(robot).min_by(nearer).or(wall)
        })
    }

    /// Returns the point of `seg` nearest its start that passes by the robot of another player, as
    /// a round strikes it, if any does: only on a planet the anchor places, as the rounds fly, and
    /// only ahead of the `muzzle` along `look`, so a robot beside the shooter or behind the camera
    /// does not hide the target.
    fn robot(&self, seg: [Vec3; 2], (muzzle, look): (Vec3, Vec3)) -> Option<Vec3> {
        self.land.0.as_ref()?;
        let remotes = self.remotes.as_deref()?;
        let ahead = |at: &Vec3| (*at - muzzle).dot(look.normalize_or(Vec3::NEG_Z)) >= AIM_SHORT;
        remotes
            .robots
            .values()
            .filter_map(|track| self.puppets.get(track.puppet?).ok())
            .filter_map(|body| puppet_reach(seg, body.translation()))
            .filter(ahead)
            .min_by(|x, y| x.distance(seg[0]).total_cmp(&y.distance(seg[0])))
    }

    /// Returns the way a round leaving `muzzle` at `speed` metres per second and falling `drop`
    /// metres per second squared leaves, with the crosshair of `view`, to land on the point the
    /// crosshair aims at: see [`launched`].
    pub fn way(&self, muzzle: Vec3, view: (Vec3, Vec3), (speed, drop): (f32, f32)) -> Vec3 {
        let sky = self
            .land
            .0
            .as_deref()
            .map_or(Vec3::Y, |anchor| up(anchor, muzzle));
        launched(muzzle, self.point(view, muzzle), view, (speed, drop, sky))
    }
}

/// Returns the point the view at `from` looking along `look` aims at: the first point `meets`
/// finds on the ray out to [`AIM_RANGE`], or the far end of the ray.
pub fn aimed((from, look): (Vec3, Vec3), meets: impl Fn(Vec3, Vec3) -> Option<Vec3>) -> Vec3 {
    let far = far_end((from, look));
    meets(from, far).unwrap_or(far)
}

/// Returns the far end of the ray of the view at `from` looking along `look`, [`AIM_RANGE`] out:
/// the one point a ray that meets nothing aims at.
fn far_end((from, look): (Vec3, Vec3)) -> Vec3 {
    from + look.normalize_or(Vec3::NEG_Z) * AIM_RANGE
}

/// Returns the point a round leaving `muzzle` flies to for the `point` the view at `from` looking
/// along `look` aims at. A point less than [`AIM_SHORT`] ahead of the muzzle, such as a leaf
/// between the camera and the robot, is passed by: the round then flies to the far end of the ray.
pub fn target(muzzle: Vec3, point: Vec3, (from, look): (Vec3, Vec3)) -> Vec3 {
    match (point - muzzle).dot(look.normalize_or(Vec3::NEG_Z)) < AIM_SHORT {
        true => far_end((from, look)),
        false => point,
    }
}

/// Returns the way a round leaving `muzzle` at `speed` and falling `drop` along `-up` leaves to
/// fall onto `target`: raised over the straight line by as much as it falls on the way, on the
/// lower of its two arcs. A target past the reach of the round is shot at straight.
pub fn lofted(muzzle: Vec3, target: Vec3, (speed, drop, up): (f32, f32, Vec3)) -> Vec3 {
    let gap = target - muzzle;
    let rise = gap.dot(up);
    let flat = gap - up * rise;
    let (x, v2) = (flat.length(), speed * speed);
    let open = v2 * v2 - drop * (drop * x * x + 2.0 * rise * v2);
    if x < 1e-3 || drop <= 0.0 || open < 0.0 {
        return gap.normalize_or(Vec3::NEG_Z);
    }
    let angle = ((v2 - open.sqrt()) / (drop * x)).atan();
    flat / x * angle.cos() + up * angle.sin()
}

/// Returns the way a round leaving `muzzle` at `speed`, falling `drop` along `-up`, leaves for the
/// `point` the view at `from` looking along `look` aims at: lofted onto the point when the ray met
/// something before its far end, straight at the far end when it met nothing, so a round shot at
/// the sky climbs no higher than the crosshair.
pub fn launched(
    muzzle: Vec3,
    point: Vec3,
    (from, look): (Vec3, Vec3),
    air: (f32, f32, Vec3),
) -> Vec3 {
    let at = target(muzzle, point, (from, look));
    match at != far_end((from, look)) {
        true => lofted(muzzle, at, air),
        false => (at - muzzle).normalize_or(Vec3::NEG_Z),
    }
}
