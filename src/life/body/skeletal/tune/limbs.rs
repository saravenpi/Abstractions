//! The legs of the four-legged skeletons: their bone shares, where they join the trunk, how far apart
//! along the body the shoulders stand from the hips, and how much room the legs keep to the belly and
//! to each other.
//!
//! Cuyer 1905, "Anatomy for artists" (<https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>): the
//! scapula lies on the side of the chest and the upper arm in the muscle of the trunk; the femur runs
//! down and forward, the shin down and back. The elbow and the knee of one side therefore point at each
//! other, and the trunk between the shoulder and the hip must be long enough to hold both. A horse
//! stands in a square, its trunk about as long as it is tall at the withers: the classical canon of
//! its proportions, taken here as a design rule and not read again in a source for this file.
//! Numbers without a source below are design rules too.

use bevy::math::Vec3;

use super::super::super::Knee;
use super::super::super::leg::PACED;

/// Shares of a front leg in its upper arm, forearm and cannon with the hoof, unitless, close to a
/// horse's: humerus about 0.3, radius about 0.38, cannon, pastern and hoof about 0.32 of the free leg.
pub const FORE: [f32; 3] = [0.3, 0.38, 0.32];

/// Shares of a hind leg in its thigh, shin and cannon with the hoof, unitless, close to a horse's:
/// femur about 0.36, tibia about 0.34, cannon, pastern and hoof about 0.3 of the leg.
pub const HIND: [f32; 3] = [0.36, 0.34, 0.3];

/// Shares of a column leg in its two bones, unitless: a tortoise stands on pillars with no free foot.
pub const PILLAR: [f32; 3] = [0.48, 0.52, 0.0];

/// Socket of the right fore leg mirrored back to the hind leg, over the torso extent: on the side of
/// the chest just under its middle and 0.38 of the length from it, so the shoulders and the hips stand
/// three quarters of the trunk apart, as the point of the shoulder and the hip joint of a horse do.
/// The hip joint shares its height, as every leg of a body must. Each hip is then moved in from the
/// side until it lies in the trunk (see [`DEEP`]), never along the body.
pub const SHOULDER: Vec3 = Vec3::new(0.26, -0.05, 0.38);

/// Socket of a column leg over the torso extent: low on the side, under the rim of a shell.
pub const LOW: Vec3 = Vec3::new(0.32, -0.3, 0.34);

/// Least hip spacing along the body, in hip heights, of a body whose fore and hind legs step apart, at
/// a trot or a gallop. Its elbow and its knee point at each other and a stance carries a foot 0.8 hip
/// heights, so a shorter body puts its hind leg into its fore leg; the motion model has the legs of a
/// side step apart from 1 hip height (`fauna::motion::tune::PACE`), and this keeps well over it. For a
/// straight-legged body it is about one leg length, as in the horse. A trunk too short for it is
/// lengthened. Design rule, sized on the reach of the two legs of a side over a stride.
pub const FAR: f32 = 1.2;

/// Hip spacing along the body, in hip heights, of a long-legged body that paces, as giraffes and
/// camels do: under the 1 hip height from which the legs of a side step apart, with room, and as far
/// apart as that allows so its elbow and its knee clear each other. Design rule.
pub const NEAR: f32 = 0.9;

/// Least hip to rest foot distance over the leg length of a long-legged body that paces, unitless: a
/// small antelope stands on legs as straight as a large one's, and a deeper zigzag would put its
/// elbow into its knee. Inside the posture range of `body::tune`. Design rule.
pub const STRAIGHT: f32 = 0.84;

/// Air kept between the top of a cannon and the belly over it, as a share of the torso length: more
/// than two cells of the near hide (a forty-eighth of the body length each), so the hide never grows
/// a web of skin from a folded lower leg to the trunk.
pub const BELLY: f32 = 0.12;

/// How far under the middle of the torso its belly is taken to hang where the legs stand, over the
/// half height of the torso: the belly line of every lofted trunk under the shoulder and the hip.
pub const UNDER: f32 = 0.9;

/// Lowest the hips are set under the middle of the torso, over its height, when the cannon would not
/// clear the belly: a squat body on short bent legs carries them lower on its sides. Design rule.
pub const LOWEST: f32 = 0.27;

/// Least height of a hip over the belly line of the trunk where it sits, over the half height of the
/// torso: a lowered hip stays in the trunk the hide draws, where the trunk is still wide.
pub const SIT: f32 = 0.35;

/// Air an elbow and a knee that point at each other keep between them at rest, in thigh radii. The
/// trunk is lengthened until the shoulder and the hip leave that room; only a body that paces, whose
/// span is capped, has its legs thinned to it instead. Design rule.
pub const APART: f32 = 4.0;

/// Least thigh radius a leg keeps when it is thinned, over its plain radius, unitless.
pub const THIN: f32 = 0.35;

/// How much further from the midline the hind feet stand than the fore feet, in thigh radii: a hind
/// leg that reaches forward passes outside the fore leg, as the hind feet of a trotting horse track
/// outside its fore feet. At 2 radii the legs of a side came nearer each other in a turn at a gallop,
/// and the hind leg of a heavy body, moved that far out, stood nearly straight. Design rule.
pub const TRACK: f32 = 1.0;

/// How deep inside the side of the trunk a hip lies, in thigh radii: a quarter of the width of the
/// thigh, so the rest of the thigh stands out of the trunk as the shoulder or the haunch.
pub const DEEP: f32 = 0.3;

/// Least distance of a hip from the midline, in thigh radii: a trunk too narrow at its hips to seat
/// them that far out is widened, so the two thighs of a pair do not grow out of the body into each
/// other. A heavy body on thick columns had its hips moved in to half a radius and its thighs met.
pub const SPREAD: f32 = 1.0;

/// Widest a trunk is widened for its hips, over its depth, unitless: a four-legged chest stays deeper
/// than wide.
pub const BROAD: f32 = 0.97;

/// Least distance of a hip from the midline, in thigh radii, once its trunk is as broad as it may be:
/// a thigh that would still grow into its twin is thinned to it, down to [`SLIM`] of its radius.
/// Design rule.
pub const SNUG: f32 = 0.7;

/// Least thigh radius a thigh thinned to fit its twin keeps, over its plain radius, unitless: thinner,
/// the legs of a heavy world came out thinner than those of a light one.
pub const SLIM: f32 = 0.85;

/// Longest hip to rest foot distance over the leg length a hind foot is moved out to for its track,
/// unitless: inside the 0.9 a foot is moved out to for its lane.
pub const REST: f32 = 0.88;

/// The legs of a four-legged body: where they join the torso, the bone shares and knee of the front
/// pair, then of the hind pair, and how the body is coupled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limbs {
    /// Socket of the right fore leg over the torso extent; the hind one is mirrored along the body.
    pub socket: Vec3,
    /// Bone shares and knee of the front legs.
    pub fore: ([f32; 3], Knee),
    /// Bone shares and knee of the hind legs.
    pub hind: ([f32; 3], Knee),
    /// Least and most distance along the body between the fore and the hind hips, in hip heights.
    pub span: (f32, f32),
    /// Least hip to rest foot distance over the leg length, unitless: 0 to stand by mass alone.
    pub straight: f32,
}

/// Legs of a mammal that trots: the elbow points back and the knee forward, and a cannon bone stands
/// under each, so the hock points back (Cuyer: the femur runs down and forward, the shin down and
/// back). Its hips stand at least [`FAR`] hip heights behind its shoulders.
pub const MAMMAL: Limbs = Limbs {
    socket: SHOULDER,
    fore: (FORE, Knee::Back),
    hind: (HIND, Knee::Forward),
    span: (FAR, f32::MAX),
    straight: 0.0,
};

/// Legs of a long-legged mammal on a short trunk, a giraffe or a deer: a mammal's, held straight, its
/// hips [`NEAR`] hip heights behind its shoulders so the legs of each side swing together.
pub const CURSOR: Limbs = Limbs {
    socket: SHOULDER,
    fore: (FORE, Knee::Back),
    hind: (HIND, Knee::Forward),
    span: (NEAR, NEAR),
    straight: STRAIGHT,
};

/// Legs of a tortoise or an armadillo: two-bone pillars under the shell, the front knees forward and
/// the hind ones back so the two legs of a side bend away from each other, the hips at most
/// [`PACED`] hip heights apart so the body paces.
pub const COLUMN: Limbs = Limbs {
    socket: LOW,
    fore: (PILLAR, Knee::Forward),
    hind: (PILLAR, Knee::Back),
    span: (0.0, PACED),
    straight: 0.0,
};

/// Least hip to rest foot distance over the leg length of a heavy body, a rhinoceros, an elephant or
/// a bear, unitless: it stands on columns held nearly straight, whatever its own mass. At 0.86 and
/// over, with the hind foot moved out for its track, the knee stood within millimetres of the line
/// from the hip to the hock and read as bent the wrong way. Design rule.
pub const COLUMNAR: f32 = 0.84;

/// Legs of a heavy mammal: a mammal's, held as straight as [`COLUMNAR`].
pub const HEAVY: Limbs = Limbs {
    socket: SHOULDER,
    fore: (FORE, Knee::Back),
    hind: (HIND, Knee::Forward),
    span: (FAR, f32::MAX),
    straight: COLUMNAR,
};

/// Most hip to rest foot distance over the leg length of a body on two legs, unitless: a bird or a
/// theropod stands with its knee bent under its chest. Design rule.
pub const BENT: f32 = 0.8;
