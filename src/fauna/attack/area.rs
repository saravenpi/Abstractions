//! Hit shapes that cover an area instead of following one part: the disc of ground a slam, a rear or a
//! pounce shakes, the cone a roar blasts, and the skirt round a body a crush sits on or a kick sweeps.
//! Each tests the hurtboxes of the robot in the frame of the animal against the real ground under the
//! robot, not a plane at the feet of the animal: a robot on a ledge over the disc, or whose soles are
//! off the ground, is passed under; a robot downslope on the same ground is struck. Nothing passes
//! through a rock, a trunk or the wall of a cave.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::fight::moves::tune::{LEDGE, SAMPLE, WALL};
use super::touch::Rod;
use super::tune::WAVE_HIGH;
use crate::fauna::cave::CaveBound;
use crate::player::BODY_RADIUS;

/// Most reads of the ground along one way, however long it is.
const READS: u32 = 256;

/// The ground an animal fights on, in its frame.
#[derive(Clone, Copy)]
pub struct Ground<'a> {
    /// Height of the floor over `(x, z)`: the chamber floor in a cave, else the drawn ground (see
    /// `crate::fauna::cave::floor_or`).
    pub height: &'a dyn Fn(Vec2) -> f32,
    /// Free metres from the root of the animal along a flat unit way before a rock, a trunk or a
    /// prop, as its whiskers feel them; infinite where nothing stands.
    pub free: &'a dyn Fn(Vec2) -> f32,
    /// The chamber of the cave the animal fights in, if any.
    pub cave: Option<&'a CaveBound>,
}

/// A disc of ground a blow shakes, in the frame of the animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disc {
    /// Its middle, on the ground.
    pub centre: Vec3,
    /// Its radius in metres.
    pub radius: f32,
}

/// A band of ground round the flat line under a body, in the frame of the animal: the belly a crush
/// sits on reaches from the line out to its girth, a kick from its girth out to its hooves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skirt {
    /// One end of the line under the body, on the ground: the chest.
    pub from: Vec3,
    /// The other end: the rump.
    pub to: Vec3,
    /// Least and most metres from the line at which the middle of the robot is struck.
    pub reach: (f32, f32),
    /// Metres over the ground under them the soles of the robot may be and still be struck.
    pub high: f32,
}

/// Returns true when `at` lies outside the chamber `cave`: past its walls, under its floor or over
/// its roof, as a robot on the ground above the cave is. Always false outside a cave.
pub fn walled(cave: Option<&CaveBound>, at: Vec3) -> bool {
    cave.is_some_and(|c| {
        let flat = at.xz();
        let off = flat.distance(c.center) > WALL * c.radius;
        off || at.y < c.floor(flat) - BODY_RADIUS || at.y > c.roof(flat)
    })
}

/// Returns the middle of the hurtboxes `hurt` of a robot, and the lowest point of their skins: its
/// soles.
pub fn body(hurt: &[Rod]) -> (Vec3, Vec3) {
    let count = hurt.len().max(1) as f32;
    let middle = hurt.iter().map(|r| 0.5 * (r.from + r.to)).sum::<Vec3>() / count;
    let low = |r: &Rod| {
        let end = if r.from.y < r.to.y { r.from } else { r.to };
        end - Vec3::Y * r.radius
    };
    let soles = hurt.iter().map(low).min_by(|a, b| a.y.total_cmp(&b.y));
    (middle, soles.unwrap_or(middle))
}

impl Ground<'_> {
    /// Returns true when nothing stands between the root of the animal at `from` and the point `to`:
    /// no rock or trunk closer along that way, and no wall of its cave.
    pub fn sees(&self, from: Vec2, to: Vec3) -> bool {
        let gap = to.xz() - from;
        let open = gap.length() <= (self.free)(gap.normalize_or_zero()) + BODY_RADIUS;
        open && !walled(self.cave, to)
    }

    /// Returns true when the ground runs from `from` to `to` without a ledge: no two reads of it
    /// within [`SAMPLE`] differ by more than [`LEDGE`], so a slope carries a shake and a cliff does not.
    pub fn joined(&self, from: Vec2, to: Vec2) -> bool {
        let span = from.distance(to);
        let reads = ((span / SAMPLE).ceil() as u32).clamp(1, READS);
        let most = LEDGE * span / (reads as f32 * SAMPLE);
        let at = |k: u32| (self.height)(from.lerp(to, k as f32 / reads as f32));
        (1..=reads).all(|k| (at(k) - at(k - 1)).abs() <= most)
    }

    /// Returns true when `disc`, shaken by an animal whose root is at `from`, strikes a robot of
    /// hurtboxes `hurt`: its soles are within the disc, on the ground under them or within
    /// [`WAVE_HIGH`] of it, that ground runs on from the disc without a ledge, and nothing stands
    /// between the animal and the robot.
    pub fn shakes(&self, disc: &Disc, from: Vec2, hurt: &[Rod]) -> bool {
        let (middle, soles) = body(hurt);
        let near = soles.xz().distance(disc.centre.xz()) <= disc.radius + BODY_RADIUS;
        let grounded = soles.y - (self.height)(soles.xz()) <= WAVE_HIGH;
        near && grounded && self.joined(disc.centre.xz(), soles.xz()) && self.sees(from, middle)
    }

    /// Returns true when `skirt`, struck by an animal whose root is at `from`, strikes a robot of
    /// hurtboxes `hurt`: its middle is within the reach of the skirt from the line under the body, its
    /// soles are within the height of the skirt over the ground under them, and nothing stands between.
    pub fn sweeps(&self, skirt: &Skirt, from: Vec2, hurt: &[Rod]) -> bool {
        let (middle, soles) = body(hurt);
        let (a, b, at) = (skirt.from.xz(), skirt.to.xz(), middle.xz());
        let line = b - a;
        let share = ((at - a).dot(line) / line.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let off = at.distance(a + line * share);
        let within = off >= skirt.reach.0 && off <= skirt.reach.1;
        let low = soles.y - (self.height)(soles.xz()) <= skirt.high;
        within && low && self.sees(from, middle)
    }

    /// Returns true when a cone from `apex` along the flat unit `way`, `reach` metres long and `half`
    /// radians wide on each side, blasted by an animal whose root is at `from`, takes in a robot of
    /// hurtboxes `hurt` that it sees.
    pub fn blasts(
        &self,
        (apex, way): (Vec3, Vec2),
        (reach, half): (f32, f32),
        from: Vec2,
        hurt: &[Rod],
    ) -> bool {
        let (middle, _) = body(hurt);
        let gap = middle - apex;
        let within = gap.length() <= reach + BODY_RADIUS;
        let ahead =
            half >= std::f32::consts::PI || way.dot(gap.xz().normalize_or_zero()) >= half.cos();
        within && ahead && self.sees(from, middle)
    }
}
