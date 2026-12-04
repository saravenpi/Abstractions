//! Proportions of the four-legged skeletons: chests deeper than wide, legs of three bones in a
//! zigzag, and sockets at the shoulder and the hip joint.
//!
//! Cuyer 1905, "Anatomy for artists" (<https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>): the
//! thorax of a quadruped is "flattened laterally. Its vertical diameter ... is greater than the
//! transverse measurement". Every chest here is drawn deeper than wide, as a share of the body length
//! scale: width, depth, then length.

use bevy::math::Vec3;

use super::super::Knee;

/// Chest of the plain grazer, in body length scales: deeper than wide by a third, as the chest of a
/// horse or a cow is (Cuyer).
pub const GRAZER: Vec3 = Vec3::new(0.3, 0.4, 0.7);

/// Chest of the towering titan browser, in body length scales: narrow and deep under a tall neck, as a
/// giraffe's is.
pub const TITAN: Vec3 = Vec3::new(0.3, 0.46, 0.7);

/// Chest of the armoured siege charger, in body length scales: broad and still deeper than wide, as a
/// rhinoceros's barrel is.
pub const CHARGER: Vec3 = Vec3::new(0.4, 0.44, 0.76);

/// Chest of the sail-backed behemoth, in body length scales: deep and flat-sided, as an elephant's is.
pub const BEHEMOTH: Vec3 = Vec3::new(0.38, 0.48, 0.82);

/// Chest of the heavy brute, in body length scales: deep and barely narrower, as a boar's or a bear's.
pub const BRUTE: Vec3 = Vec3::new(0.42, 0.46, 0.78);

/// Chest of the tall-legged deer, in body length scales: narrow and deep, as a deer's or an antelope's.
pub const DEER: Vec3 = Vec3::new(0.24, 0.32, 0.58);

/// Shares of a front leg in its upper arm, forearm and cannon with the hoof, unitless, close to a
/// horse's: humerus about 0.3, radius about 0.38, cannon, pastern and hoof about 0.32 of the free leg.
pub const FORE: [f32; 3] = [0.3, 0.38, 0.32];

/// Shares of a hind leg in its thigh, shin and cannon with the hoof, unitless, close to a horse's:
/// femur about 0.36, tibia about 0.34, cannon, pastern and hoof about 0.3 of the leg.
pub const HIND: [f32; 3] = [0.36, 0.34, 0.3];

/// Shares of a column leg in its two bones, unitless: a tortoise stands on pillars with no free foot.
pub const PILLAR: [f32; 3] = [0.48, 0.52, 0.0];

/// Socket of the right fore leg mirrored back to the hind leg, over the torso extent: on the side of
/// the chest a little under its middle, where the point of the shoulder of a horse sits, 0.15 of the
/// chest depth under the middle and 0.36 of the length from it. The hip joint shares its height, as
/// every leg of a body must, and both are sunk in by the thigh root.
pub const SHOULDER: Vec3 = Vec3::new(0.26, -0.15, 0.36);

/// Socket of a column leg over the torso extent: low on the side, under the rim of a shell.
pub const LOW: Vec3 = Vec3::new(0.32, -0.3, 0.34);

/// The legs of a four-legged body: where they join the torso, and the bone shares and knee of the
/// front pair, then of the hind pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limbs {
    /// Socket of the right fore leg over the torso extent; the hind one is mirrored along the body.
    pub socket: Vec3,
    /// Bone shares and knee of the front legs.
    pub fore: ([f32; 3], Knee),
    /// Bone shares and knee of the hind legs.
    pub hind: ([f32; 3], Knee),
    /// True when the hips are kept close along the body so it paces, as a boxy or shelled body must.
    pub paced: bool,
}

/// Legs of a mammal: the elbow points back and the knee forward, and a cannon bone stands under each,
/// so the hock points back (Cuyer: the femur runs down and forward, the shin down and back).
pub const MAMMAL: Limbs = Limbs {
    socket: SHOULDER,
    fore: (FORE, Knee::Back),
    hind: (HIND, Knee::Forward),
    paced: false,
};

/// Legs of a tortoise or an armadillo: two-bone pillars under the shell, the front knees forward and
/// the hind ones back so the two legs of a side bend away from each other.
pub const COLUMN: Limbs = Limbs {
    socket: LOW,
    fore: (PILLAR, Knee::Forward),
    hind: (PILLAR, Knee::Back),
    paced: true,
};
