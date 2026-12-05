//! Jointed legs: the thin legs of a spider, a crab, an insect or a centipede. The femur leaves the side
//! of the body up and out, the knee stands over the hip, and the tibia comes down to the ground outside
//! the body and narrows to a blunt tip.
//!
//! The motion model bends such a knee up and out too (`Knee::Out`), so a leg keeps this shape as it
//! walks. How bent the leg stands and how thin it is are design values (`tune`).

use bevy::math::Vec3;

use super::tune::{CLEARANCE, CROUCHED, FEMUR, PACED, RISE, ROOTED, SLENDER, SLIM, SLIM_POWER};
use super::{LegSpec, put};
use crate::life::body::kit::Kit;
use crate::life::body::sink::sink;
use crate::life::body::{Knee, Part, ShapeKind};

/// How a body stands on jointed legs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crouch {
    /// Length of each leg in metres, hip to tip along its bones.
    pub leg: f32,
    /// Height of the hips over the ground in metres.
    pub hip: f32,
    /// Distance in metres from under a hip out to its foot.
    pub splay: f32,
}

impl Crouch {
    /// Returns the pair of legs of this stance of `rank` whose right hip is at `hip`, of hip radius
    /// `radius`, its foot `fan` times as far back as out from under the hip.
    pub fn pair(&self, hip: Vec3, radius: f32, (fan, rank): (f32, u8)) -> LegSpec {
        LegSpec {
            hip,
            bones: [FEMUR * self.leg, (1.0 - FEMUR) * self.leg, 0.0],
            radius,
            knee: Knee::Out,
            out: Vec3::new(1.0, 0.0, fan).normalize() * self.splay,
            rank,
            shapes: [ShapeKind::Taper; 2],
        }
    }

    /// Returns the distance in metres along the body between two neighbouring hips of one side that
    /// are wanted `wanted` metres apart: no more than [`PACED`] hip heights, so the legs of a side
    /// step together and never into each other.
    pub fn gap(&self, wanted: f32) -> f32 {
        wanted.min(PACED * self.hip)
    }
}

/// Returns the stance of jointed legs `leg` metres long under a body whose belly hangs `belly` metres
/// under its hips. Legs too short to carry that belly clear of the ground are lengthened until they do.
pub fn crouch(leg: f32, belly: f32) -> Crouch {
    let leg = leg.max(CLEARANCE * belly / RISE);
    let hip = RISE * leg;
    let reach = CROUCHED * leg;
    Crouch {
        leg,
        hip,
        splay: (reach * reach - hip * hip).sqrt(),
    }
}

/// Returns the hip radius in metres of a jointed leg under a body `width` metres wide whose limbs are
/// `thick` times the plain thickness.
pub fn slender(width: f32, thick: f32) -> f32 {
    SLIM * width * thick.powf(SLIM_POWER)
}

/// Returns `hip` in the frame of the `body` part a jointed leg of hip radius `radius` grows from, sunk
/// [`ROOTED`] radii inside it.
pub fn rooted(body: &Part, hip: Vec3, radius: f32) -> Vec3 {
    sink(body, hip, ROOTED * radius)
}

/// Adds the pair of jointed legs `spec` under `parent`, left leg first, and lists both legs. The hip
/// is first sunk inside the parent ([`rooted`]).
pub fn jointed(kit: &mut Kit, parent: u8, spec: &LegSpec) {
    let hip = kit
        .body
        .parts
        .get(usize::from(parent))
        .map_or(spec.hip, |host| rooted(host, spec.hip, spec.radius));
    put(kit, parent, &LegSpec { hip, ..*spec }, &SLENDER);
}
