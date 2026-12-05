//! Tuning of the posture of upright legs, how far a leg stands bent with the mass of its body, of the
//! neck and the dorsal sail every build shares, of how a head hangs on its neck, of the sole and the
//! lobes of a soft body, and of the bias the animals of one planet share.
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

/// Girth of a neck at its waist over the lesser of its girths at the chest and at the throat-latch,
/// unitless, for a neck of one or two links and for a longer one. A neck is broad where it leaves the
/// chest, waisted, and flares again into the jaw and the poll, not a column of equal discs (Proko,
/// <https://www.proko.com/course-lesson/how-to-draw-neck-muscles-form>); a long neck, a giraffe's,
/// keeps a slimmer waist. Both shares are estimates read off side views.
pub const NECK_WAIST: (f32, f32) = (0.82, 0.66);

/// Where along a neck its waist lies, 0 at the chest to 1 at the back of the skull.
pub const WAIST_AT: f32 = 0.5;

/// Depth of a neck at the throat-latch over the depth of the head (first), and the most girth it has
/// there over its girth at the chest (second), both unitless: the neck flares into the back of the
/// jaw, about as deep as the skull is there.
pub const LATCH: (f32, f32) = (0.75, 0.9);

/// Most depth of the end of a neck at the middle of the head over the depth of the head, unitless:
/// the end runs on inside the skull and never shows through it.
pub const LATCH_IN: f32 = 0.85;

/// Share by which the dice of a species widen or narrow the waist and the throat-latch of its neck.
pub const NECK_VARY: f32 = 0.08;

/// Share of the loss of girth at a joint of a neck by which that joint is raised, unitless: the
/// cervical spine runs near the top of the neck under the nuchal ligament, from the withers to the
/// back of the skull, and the throat hangs under it (Physiopedia,
/// <https://www.physio-pedia.com/Equine_Spine_and_Head_Anatomy>), so the top line stays a smooth
/// curve where the neck narrows and the waist shows on the underline.
pub const CREST: f32 = 0.6;

/// Share of the rise of its first link by which a neck of two or more links bends back toward level
/// at the head, unitless: it rises off the withers and comes forward to the poll.
pub const ARCH: f32 = 0.35;

/// Most bend at one joint of a neck at rest, in radians: under the 0.5 a neck joint may bend in motion.
pub const NECK_BEND: f32 = 0.42;

/// Share of the rise of the end of its neck by which a head rises, unitless: a head held up on a
/// tall neck is carried higher, but less steeply than the neck.
pub const FOLLOW: f32 = 0.3;

/// Radians a head hangs under the line [`FOLLOW`] gives it, for a hunter or an ambusher, a grazer
/// or a browser, and any other eater: a predator holds its head level to look ahead, a grazer lets
/// it hang toward the grass.
pub const CARRIAGE: [f32; 3] = [0.0, 0.12, 0.05];

/// Least and most angle in radians under the long axis of a head, behind its middle, at which the
/// neck enters the skull. The occipital condyles sit at the back of the skull under the foramen
/// magnum and point back to the atlas (<https://en.wikipedia.org/wiki/Occipital_condyle>; Ungulate
/// anatomy, <https://pressbooks.umn.edu/ungulateanatomylabguide/chapter/part-1-neck/>), so the neck
/// meets the back and the underside of the head, never its middle or its top.
pub const OCCIPUT: (f32, f32) = (0.2, 1.2);

/// Share of the way from the middle of a head to its outline at which its neck ends, unitless: the
/// condyles lie just inside the back of the skull.
pub const CONDYLE: f32 = 0.8;

/// Least share of its length a neck shows outside the head, unitless.
pub const SHOWN: f32 = 0.45;

/// Parts a body must still have room for to grow a neck of two links where its builder asks for one:
/// the second link, the head, its two eyes, a jaw or a beak, a pair of horns and two tail links. One
/// link has no waist.
pub const NECK_ROOM: usize = 9;

/// Least length of the first link of a neck split in two for its waist, over the width of the neck,
/// unitless: a shorter first link is a stub sunk in the chest, and the neck keeps one link.
pub const STUB: f32 = 0.75;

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
