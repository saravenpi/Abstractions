//! Tuning of the surface of a hide: how large its features are for a body, how they stretch and
//! shrink over the regions of the body, and the shells of its fur.
//!
//! The game renders 360 to 540 rows, so one pixel is about 3 cm at 10 m: only features over about
//! 5 cm and tone steps over 10 percent read at play distance. Every size below follows from that.

use bevy::math::Vec3;

use super::warp::REGIONS;

/// Metres of one feature, a lock of fur, a scale or the gap between two folds, on a body
/// [`REFERENCE`] metres long.
pub const FEATURE: f32 = 0.06;

/// Body length in metres at which a feature measures [`FEATURE`].
pub const REFERENCE: f32 = 2.0;

/// Exponent of the growth of a feature with the body length, no unit: under 1, so a giant has more
/// scales than a calf, each larger.
pub const GROWTH: f32 = 0.7;

/// Smallest feature in metres on a body long enough to hold [`FEWEST`] of them: under it a feature
/// is less than a pixel at play distance.
pub const FINEST: f32 = 0.03;

/// Fewest features along the length of a small body, a count: a feature never grows past this
/// share of it.
pub const FEWEST: f32 = 12.0;

/// How fast a point shared between two parts counts as a crease, no unit: the share of the weight
/// its heaviest part does not hold, times this, is the crease from 0 to 1. Two parts share at most
/// half each, so 2 makes the middle of a joint a full crease.
pub const CREASE_GAIN: f32 = 2.0;

/// Lowest fraction the crease takes in the number a point carries beside its feature size in whole
/// millimetres, no unit. Above 0, so rounding between two points never falls to the millimetre
/// below. `hide.wesl` reads it back with the same number.
pub const CREASE_LOW: f32 = 0.05;

/// Width of the fraction the crease takes in that number, no unit: a full crease stays under the
/// next millimetre.
pub const CREASE_SPAN: f32 = 0.9;

/// Shells of fur over a near hide, a count. Lengyel, Praun, Finkelstein and Hoppe, "Real-Time Fur
/// over Arbitrary Surfaces", 2001, <https://www.hhoppe.com/fur.pdf>: fur is "a series of textured,
/// concentric shells, offset from the original surface", shown with 8 shells and 4, fewer with
/// distance. Six over a short pile lie close enough that no shell reads as a slab at the outline; the
/// far hide has none.
pub const SHELLS: usize = 6;

/// Length of the guard hair of the trunk, in features: the outer layer of the coat, "longer,
/// generally coarser" than the down under it (<https://en.wikipedia.org/wiki/Fur>). Short, as the
/// hair of a horse or a deer, and still long enough to soften the outline near the camera, since
/// "the silhouette play a critical role in perceiving the characteristics" of fur
/// (<https://www.hhoppe.com/fur.pdf>).
pub const PILE: f32 = 0.35;

/// The longest fur of any body in metres, and the longest as a share of the length of its body: a
/// feature grows with the body, and fur that grew with it stood off a giant in sheets.
pub const PILE_MOST: (f32, f32) = (0.06, 0.02);

/// Share of its length the fur of a point may lose at random, no unit, so the shells of two
/// neighbours do not end at one height and the outline does not step.
pub const RAGGED: f32 = 0.25;

/// How much longer the fur hangs where the hide faces straight down, as a share of its length: the
/// fringe of the belly.
pub const FRINGE: f32 = 0.3;

/// Length of the fur of each region as a share of [`PILE`], in the order of the regions: long on
/// the neck and the tail, short on the legs and the face, and next to none from the knee to the
/// toe, where a pile turns a foot into a pom-pom.
pub const PILES: [f32; REGIONS] = [1.0, 0.2, 1.3, 1.4, 0.4, 0.05];

/// The way a coat is combed in the body frame at rest, not a unit vector: to the tail, +z, and down.
pub const COMB: Vec3 = Vec3::new(0.0, -0.45, 0.9);

/// How far a hair on the back lies over along [`COMB`] where the hide runs along it, as the sine
/// of its angle to the normal, no unit. The coat lies flat on the back, so the outline is smooth
/// there; under the belly it hangs straight, and where the hide faces along the comb or against
/// it, on the chest and the rump, a hair has nowhere to lie and stands out.
pub const LEAN: f32 = 0.7;

/// Fur by region, in the order of the regions: how many times longer than wide a lock lies along
/// the bone, and how many times finer than on the trunk. Guard hairs "have nearly straight shafts"
/// (<https://en.wikipedia.org/wiki/Fur>) and lie along the body, down the limbs and back over the
/// head, so the locks run along the bone of each part.
pub const FUR_WARP: [(f32, f32); REGIONS] = [
    (4.0, 1.0),
    (2.5, 1.5),
    (4.0, 1.0),
    (5.0, 1.0),
    (3.5, 1.2),
    (3.0, 1.5),
];

/// Scales by region, in the order of the regions: round, and how many times finer than on the
/// trunk. The radius of a scale follows the body: lacertids "have large head plates", and lizard
/// scales "vary in form from tubercular to platelike"
/// (<https://en.wikipedia.org/wiki/Reptile_scale>); RepTile lays scale centres "according to a user
/// created radius map"
/// (<https://animallogic.com/wp-content/uploads/2023/06/RepTile-How-To-Skin-A-Dinosaur.pdf>). So the
/// head has plates, and the tail, the limbs and the feet have small grains.
pub const SCALE_WARP: [(f32, f32); REGIONS] = [
    (1.0, 1.0),
    (1.0, 0.7),
    (1.0, 1.0),
    (1.0, 1.3),
    (1.0, 1.4),
    (1.0, 1.7),
];

/// Bare skin by region, in the order of the regions: how many times longer along the bone than
/// around it a fold lies, and how many times finer than on the trunk. Skin folds where it bends:
/// rings around the trunk, the tail and the limbs, long folds along the neck.
pub const SKIN_WARP: [(f32, f32); REGIONS] = [
    (0.6, 1.0),
    (1.0, 1.3),
    (2.5, 1.0),
    (0.5, 1.2),
    (0.4, 1.2),
    (0.4, 1.4),
];

/// Horn and bone on every region: fibres five times longer than wide along the part.
pub const HORN_WARP: (f32, f32) = (5.0, 1.0);
