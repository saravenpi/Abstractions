//! Tuning of the posture of upright legs, how far a leg stands bent with the mass of its body, of the
//! neck and the dorsal sail every build shares, of the sole and the lobes of a soft body, and of the bias
//! the animals of one planet share.
//!
//! Biewener 2005, "Biomechanical consequences of scaling", J Exp Biol 208
//! (<https://www.sccs.swarthmore.edu/users/08/bblonder/phys120/docs/biewener.pdf>): the effective
//! mechanical advantage of mammal limbs grows as `mass^0.25` from about 0.04 to 300 kg, because larger
//! animals stand on straighter legs. Past 300 kg it stops growing.

use bevy::math::Vec3;

/// Hip to rest foot distance over the leg length of the smallest animals, unitless: a shrew or a mouse
/// runs crouched on deeply bent limbs (Biewener 2005). Over the 0.6 the motion model reaches.
pub const CROUCH: f32 = 0.7;

/// Hip to rest foot distance over the leg length of the largest animals, unitless: a horse stands on
/// nearly straight legs (Biewener 2005). Under the 0.9 a foot is moved out to for its lane.
pub const UPRIGHT: f32 = 0.86;

/// Mass in kilograms at and under which an animal stands as crouched as [`CROUCH`]: the lightest
/// mammals of Biewener's range.
pub const SMALL: f32 = 0.04;

/// Mass in kilograms from which an animal stands as straight as [`UPRIGHT`]: the heaviest mammals of
/// Biewener's range, a horse.
pub const LARGE: f32 = 300.0;

/// Width of the root of a neck over the body length scale (first), and its depth from nape to throat
/// over the depth of the chest it leaves (second), unitless: a neck is deeper than wide and about as
/// deep at its root as the front of the chest. Both shares are estimates read off side views.
pub const NECK: (f32, f32) = (0.12, 0.5);

/// Girth of a neck at the head over its girth at the root, unitless, for a short neck and for one of
/// more than two links: it tapers to the skull, and a long neck, a giraffe's or a camel's, is two to
/// three times as deep where it leaves the withers as under the head (an estimate from side views).
pub const NECK_END: (f32, f32) = (0.6, 0.42);

/// Least width of the root of a neck over its depth, unitless: a neck is an oval, not a blade.
pub const NECK_FLAT: f32 = 0.5;

/// Least length of a neck past the part of its root that is sunk in the chest, over the length of the
/// trunk, unitless: the head stands clear of the chest, however short the appendages of a cold world.
pub const NECK_CLEAR: f32 = 0.15;

/// Length of a neck over its plain length for a hunter or an ambusher, a grazer or a browser, and any
/// other eater, unitless: a grazer reaches out on a longer neck than a predator. A shorter predator
/// neck sank the head into the chest as it bit.
pub const NECK_REACH: [f32; 3] = [1.0, 1.2, 1.0];

/// Pitch added to the plain direction of a neck, in radians, for the same three diets: a predator
/// holds its head level and low before its chest, a grazer holds it higher.
pub const NECK_PITCH: [f32; 3] = [-0.15, 0.2, 0.0];

/// Depth of a neck over its plain one for the same three diets, unitless: a predator's neck is deep
/// from crest to throat with the muscles that hold its bite, and no wider, so that its root keeps
/// clear of the shoulders.
pub const NECK_GIRTH: [f32; 3] = [1.2, 1.0, 1.0];

/// Thickness, length and width of the plume at the tip of a tail over the body length scale, unitless.
pub const PLUME: Vec3 = Vec3::new(0.03, 0.3, 0.16);

/// Thickness of the base of a dorsal sail over the width of the torso, unitless.
pub const SAIL_THICK: f32 = 0.2;

/// Where along its base the crown of a dorsal sail stands, 0 at the front to 1 at the back: over the
/// front third, as on a Dimetrodon, so it slopes down to the hips.
pub const SAIL_PEAK: f32 = 0.3;

/// Width, height and length of the sole of a soft body over its size scale, unitless; width and length
/// also grow with how round the body is. A slime sags under its own weight into a pad three times as
/// wide as it is high, as the foot of a slug or a dropped jelly does, so its flat underside meets the
/// ground over most of its width.
pub const SOLE: [f32; 3] = [1.2, 0.4, 1.4];

/// Width, height and length of the hump of a soft body over those of its sole, unitless: narrower,
/// longer than wide and a little taller, the mass that swells out of the pad.
pub const HUMP: [f32; 3] = [0.62, 1.25, 0.66];

/// Where the middle of the hump lies in the sole: up from its middle over its height, and back from its
/// middle over its length, both unitless. It sits deep and behind the middle, as the visceral hump of a
/// slug does, so its bottom stays over the ground and the hide blends it into the sole.
pub const HUMP_AT: (f32, f32) = (0.15, 0.1);

/// Width, height and length of each lobe a mounded soft body piles on its hump over those of the lobe
/// under it, unitless: each smaller than the last.
pub const LOBE: [f32; 3] = [0.75, 0.85, 0.7];

/// Where the middle of a lobe lies in the lobe under it: up from its middle over its height, and back
/// from its middle over its length, both unitless. Its middle stays well inside the lobe under it, so
/// the mound slopes up toward the back as the mantle of a sea hare does and shows no crease.
pub const LOBE_AT: (f32, f32) = (0.2, 0.25);

/// Width, height and length of the leading lobe of a soft body over those of its sole, unitless: the
/// head end, which carries the eyes.
pub const LEAD: [f32; 3] = [0.45, 0.95, 0.5];

/// Where the middle of the leading lobe lies in the sole: up from its middle over its height, and
/// forward from its middle over its length, both unitless. It reaches out past the front of the sole
/// and rises over it, so the front reads from any side.
pub const LEAD_AT: (f32, f32) = (0.1, 0.34);

/// Pitch of the leading lobe of a soft body in radians, its front up, as a slug lifts its head.
pub const LEAD_PITCH: f32 = 0.3;

/// Most turn in radians of the last lobe of a soft body about the vertical, either way, drawn per
/// species: the mass leans a little to one side, so it never reads as a stack of round discs.
pub const TWIST: f32 = 0.3;

/// Most share by which the animals of one planet all have longer or shorter limbs, unitless. Under the
/// 10 percent the dice of each species draw, so species differ more than planets do.
pub const LEG_BIAS: f32 = 0.08;

/// Most share by which the animals of one planet all have longer or shorter muzzles, unitless. Under
/// the 15 percent the dice of each species draw (`head::tune::MUZZLE_VARY`).
pub const SNOUT_BIAS: f32 = 0.08;

/// Most share by which the animals of one planet all have wider and deeper or slimmer torsos,
/// unitless.
pub const BUILD_BIAS: f32 = 0.06;
