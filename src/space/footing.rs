//! The footing rules every body that walks shares: how steep ground still holds it, how far a step
//! is, how close the ground must be to land on it, how a body slides on ground too steep, and how
//! a slope changes the walking speed. The robot and the animals read their numbers here.
//!
//! Every slope is measured against the local up of the body, never against world Y. A normal is a
//! unit vector in a frame whose +Y is the local up, so its height is the cosine of the slope.

use bevy::prelude::*;

/// Least height of the unit normal of ground the robot gains footing on: a slope of 50.2 degrees,
/// a rise of 1.2 metres per metre.
pub const WALKABLE: f32 = 0.64;

/// Degrees past [`WALKABLE`] that ground the robot already stands on keeps holding it, so a slope
/// near the limit never flips between standing and sliding from one frame to the next.
pub const HYSTERESIS: f32 = 4.0;

/// Highest step the robot walks up without a jump, in metres above the ground it stands on.
pub const STEP: f32 = 0.35;

/// Highest ledge of the hide of an animal the robot pulls itself up onto from the air, in metres
/// above its soles: its hands grip fur, scales or a leg about head high. With a 1.1 m jump it climbs
/// a tail, a lowered leg or a flank up to 2.3 m from the ground, and from there the back.
pub const MANTLE: f32 = 1.2;

/// Highest step an animal walks up or down without a fall, as a share of its leg length.
pub const ANIMAL_STEP: f32 = 0.25;

/// Shortest reach in metres of the snap that keeps a body on the ground it walks over.
pub const SNAP: f32 = 0.4;

/// Metres of slack past one frame of fall within which a falling body counts as landed.
pub const LAND_SLACK: f32 = 0.02;

/// Fastest a body slides down ground too steep to stand on, in metres per second.
pub const SLIDE_CAP: f32 = 8.0;

/// Kinetic friction of a body sliding on ground too steep to stand on.
pub const SLIDE_FRICTION: f32 = 0.3;

/// Seconds after walking off the ground during which a jump still works.
pub const COYOTE: f32 = 0.12;

/// Seconds a jump pressed just before landing waits for the ground.
pub const BUFFER: f32 = 0.12;

/// Metres of free height under the soles under which a jump pressed in the air, at most
/// [`BUFFER`] seconds before it lands, waits for the ground instead of opening the wingsuit.
pub const BUFFER_CLEARANCE: f32 = 2.5;

/// Share of the walking speed lost climbing straight up a slope, per unit of the sine of its angle.
pub const UPHILL: f32 = 0.4;

/// Share of the walking speed gained going straight down a slope, per unit of the sine of its angle.
pub const DOWNHILL: f32 = 0.1;

/// Returns the least normal height that holds a body: [`WALKABLE`] to gain footing, and
/// [`HYSTERESIS`] degrees steeper for a body that `held` it on the last step.
pub fn least(held: bool) -> f32 {
    match held {
        true => (WALKABLE.acos() + HYSTERESIS.to_radians()).cos(),
        false => WALKABLE,
    }
}

/// Returns the rise per metre of the steepest walkable slope, about 1.2.
pub fn rise() -> f32 {
    (1.0 - WALKABLE * WALKABLE).sqrt() / WALKABLE
}

/// Returns the factor of the walking speed of a body that heads along the flat unit direction `way`
/// on ground of unit normal `normal`: below 1 uphill, a little above 1 downhill, 1 across.
pub fn pace(way: Vec3, normal: Vec3) -> f32 {
    let along = way - normal * way.dot(normal);
    let sine = along.normalize_or_zero().y;
    match sine >= 0.0 {
        true => 1.0 - UPHILL * sine,
        false => 1.0 - DOWNHILL * sine,
    }
}

/// Returns how far under a body that walked on at `speed` metres per second for `dt` seconds the
/// snap looks for the ground: [`SNAP`], or further when one step at that speed over the steepest
/// walkable crest drops further.
pub fn reach(speed: f32, dt: f32) -> f32 {
    SNAP.max(speed * dt * rise())
}

/// Returns the gap under which a body that was not on the ground lands, falling at `fall` metres per
/// second for `dt` seconds and resting `skin` metres over the ground: one frame of its fall and a
/// little slack. Further down the move carries it on and it lands on a later frame.
pub fn landing(fall: f32, dt: f32, skin: f32) -> f32 {
    skin + (fall * dt).max(0.0) + LAND_SLACK
}

/// Returns the seconds before a body `clearance` metres over the ground, rising at `rise` metres per
/// second under `gravity`, comes down on it along the arc it flies.
pub fn landing_in(clearance: f32, rise: f32, gravity: f32) -> f32 {
    let g = gravity.max(1e-3);
    (rise + (rise * rise + 2.0 * g * clearance.max(0.0)).sqrt()) / g
}

/// Returns the velocity of a body sliding at `velocity` on ground of unit normal `normal` too steep
/// to stand on, after `dt` seconds under `gravity`: along the ground, never up it, sped downhill
/// by gravity less [`SLIDE_FRICTION`], and never faster than [`SLIDE_CAP`]. A body pushed into
/// the slope slides down or across it: the push never turns into a climb.
pub fn slide(velocity: Vec3, normal: Vec3, (gravity, dt): (f32, f32)) -> Vec3 {
    let downhill = (normal * normal.y - Vec3::Y).normalize_or_zero();
    let along = velocity - normal * velocity.dot(normal);
    let along = along - downhill * along.dot(downhill).min(0.0);
    let (sine, cosine) = ((1.0 - normal.y * normal.y).max(0.0).sqrt(), normal.y);
    let pull = gravity * (sine - SLIDE_FRICTION * cosine).max(0.0);
    (along + downhill * pull * dt).clamp_length_max(SLIDE_CAP)
}
