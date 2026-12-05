//! Proportions of the four-legged skeletons: chests deeper than wide, legs of three bones in a
//! zigzag, sockets at the shoulder and the hip joint, and the stations of the lofted trunks.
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

/// Plain length of the head of the plain grazer over the body length scale, unitless: with the skull
/// of its kin about 0.42 of the trunk, the head of a horse or a wolf drawn a little larger than life so
/// it reads from afar (a horse's is about 0.4 of its trunk, a wolf's 0.35 to 0.4, estimates from side
/// views).
pub const GRAZER_HEAD: f32 = 0.3;

/// Plain length of the head of the titan browser over the body length scale, unitless.
pub const TITAN_HEAD: f32 = 0.28;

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

/// Spread of the half widths of a lofted trunk from one species to the next, unitless.
pub const LOFT_WIDTH: f32 = 0.08;

/// Spread of how far the back line of a lofted trunk falls under its withers, and of how far its belly
/// line rises from its chest, from one species to the next, unitless.
pub const LOFT_LINE: f32 = 0.15;

/// Trunk of the plain grazer, a horse: the breast, the withers highest over a chest deepest and widest
/// low down, the ribcage under the dip of the back, the loin over a flank that rises, the croup a little
/// under the withers, and the rump rounding down to the root of the tail.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const GRAZER_LOFT: &[[f32; 5]] = &[
    [-0.86, 0.50, 0.50, -0.55, 0.50],
    [-0.55, 0.82, 1.00, -1.00, 0.36],
    [-0.10, 0.92, 0.84, -0.94, 0.42],
    [0.30, 0.74, 0.86, -0.62, 0.55],
    [0.62, 0.84, 0.94, -0.72, 0.55],
    [0.88, 0.50, 0.66, -0.30, 0.55],
];

/// Trunk of the towering titan browser, a giraffe: the back falls all the way from very high withers to
/// a low croup, over a deep chest and a flank that rises.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const TITAN_LOFT: &[[f32; 5]] = &[
    [-0.86, 0.50, 0.62, -0.50, 0.50],
    [-0.56, 0.80, 1.05, -1.00, 0.36],
    [-0.12, 0.88, 0.88, -0.92, 0.42],
    [0.28, 0.72, 0.76, -0.66, 0.52],
    [0.60, 0.80, 0.70, -0.74, 0.55],
    [0.88, 0.48, 0.40, -0.36, 0.55],
];

/// Trunk of the two-legged runner and of the flightless strider, an ostrich: the breast, a deep chest
/// forward, the belly, the hips over the legs, and a rump that narrows to the tail.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const RUNNER_LOFT: &[[f32; 5]] = &[
    [-0.84, 0.55, 0.60, -0.55, 0.50],
    [-0.45, 0.90, 0.98, -1.00, 0.40],
    [0.05, 0.95, 0.92, -0.96, 0.45],
    [0.45, 0.80, 0.84, -0.84, 0.50],
    [0.86, 0.45, 0.50, -0.36, 0.50],
];

/// Trunk of the armoured siege charger, a rhinoceros: a barrel with a low belly from the chest to the
/// hips and hardly a flank, the withers over the croup.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const CHARGER_LOFT: &[[f32; 5]] = &[
    [-0.86, 0.62, 0.55, -0.60, 0.50],
    [-0.52, 0.92, 1.00, -0.98, 0.42],
    [-0.08, 1.00, 0.90, -1.00, 0.45],
    [0.30, 0.94, 0.88, -0.92, 0.48],
    [0.62, 0.92, 0.92, -0.86, 0.50],
    [0.88, 0.62, 0.62, -0.50, 0.50],
];

/// Trunk of the apex theropod, with a crocodile's depth: the breast, a deep chest held forward, the
/// belly, the hips over the legs, and a rump that narrows into the heavy tail.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const THEROPOD_LOFT: &[[f32; 5]] = &[
    [-0.84, 0.55, 0.62, -0.50, 0.50],
    [-0.45, 0.88, 1.00, -1.00, 0.40],
    [0.00, 0.95, 0.94, -0.96, 0.45],
    [0.42, 0.84, 0.86, -0.84, 0.52],
    [0.84, 0.50, 0.56, -0.30, 0.52],
];

/// Trunk of the sail-backed behemoth, an elephant: a deep flat-sided barrel, its belly lowest under the
/// ribs, its back nearly level from the withers to a croup a little lower.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const BEHEMOTH_LOFT: &[[f32; 5]] = &[
    [-0.86, 0.60, 0.60, -0.60, 0.50],
    [-0.50, 0.90, 1.00, -0.96, 0.42],
    [-0.06, 1.00, 0.94, -1.00, 0.45],
    [0.32, 0.94, 0.90, -0.94, 0.48],
    [0.62, 0.90, 0.90, -0.84, 0.50],
    [0.88, 0.60, 0.56, -0.46, 0.50],
];

/// Trunk of the sprawling lizard or crocodile: low and wide, every section widest near the belly it
/// rests on, fullest at the middle and narrowing evenly to the neck and to the tail.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const SPRAWLER_LOFT: &[[f32; 5]] = &[
    [-0.90, 0.55, 0.60, -0.66, 0.42],
    [-0.55, 0.88, 0.90, -0.94, 0.36],
    [0.00, 1.00, 1.00, -1.00, 0.34],
    [0.50, 0.90, 0.90, -0.94, 0.36],
    [0.90, 0.50, 0.60, -0.60, 0.42],
];

/// Trunk of the long low weasel, a stoat or an otter: a long even tube, its back a little arched over
/// the loin and its flank hardly tucked.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const WEASEL_LOFT: &[[f32; 5]] = &[
    [-0.90, 0.60, 0.60, -0.60, 0.50],
    [-0.60, 0.90, 0.94, -0.96, 0.45],
    [-0.15, 0.94, 0.96, -0.94, 0.48],
    [0.30, 0.90, 1.00, -0.86, 0.50],
    [0.66, 0.92, 0.94, -0.90, 0.50],
    [0.90, 0.58, 0.60, -0.50, 0.50],
];

/// Trunk of the heavy brute, a bison or a bear: a barrel deepest and widest at the shoulders, the back
/// falling from high withers to a lower croup, the belly low with little flank.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const BRUTE_LOFT: &[[f32; 5]] = &[
    [-0.86, 0.64, 0.60, -0.62, 0.50],
    [-0.50, 0.96, 1.00, -0.96, 0.44],
    [-0.06, 1.00, 0.92, -1.00, 0.46],
    [0.32, 0.92, 0.86, -0.90, 0.48],
    [0.62, 0.90, 0.84, -0.84, 0.50],
    [0.88, 0.60, 0.52, -0.46, 0.50],
];

/// Trunk of the tall-legged deer, an antelope or a greyhound in its lines: a deep narrow chest, a level
/// back, and a flank tucked high and narrow before the hips.
/// Each station is its place along the half length (-1 at the head end), its half width, its back line,
/// its belly line and where it is widest, as `Station` gives them, unitless.
pub const DEER_LOFT: &[[f32; 5]] = &[
    [-0.86, 0.46, 0.55, -0.50, 0.50],
    [-0.54, 0.80, 1.00, -1.00, 0.36],
    [-0.10, 0.86, 0.86, -0.90, 0.42],
    [0.30, 0.64, 0.86, -0.46, 0.56],
    [0.62, 0.80, 0.96, -0.62, 0.56],
    [0.88, 0.46, 0.70, -0.20, 0.56],
];

/// The lofted trunk of each skeletal archetype, in archetype order: none for the hexapod stalker, the
/// shelled tortoise, the eight-legged strider and the crawler, whose trunks stay plain. The flyer at 3
/// stays plain too; its flightless strider takes the loft listed there.
pub const LOFTS: [Option<&[[f32; 5]]>; 15] = [
    Some(GRAZER_LOFT),
    Some(TITAN_LOFT),
    Some(RUNNER_LOFT),
    Some(RUNNER_LOFT),
    Some(CHARGER_LOFT),
    Some(THEROPOD_LOFT),
    None,
    Some(BEHEMOTH_LOFT),
    Some(SPRAWLER_LOFT),
    Some(WEASEL_LOFT),
    Some(BRUTE_LOFT),
    None,
    Some(DEER_LOFT),
    None,
    None,
];
