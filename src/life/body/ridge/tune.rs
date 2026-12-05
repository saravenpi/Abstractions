//! Tuning of the dorsal ridge: how its blades are spaced, graded, swept and shaped, and how tall they
//! grow on a body.
//!
//! Sizes follow two real rows. The largest plates of Stegosaurus stood over the hips, up to 100 cm tall
//! and 60 cm wide on an animal 6.5 m long (<https://en.wikipedia.org/wiki/Stegosaurus>): about 0.15 of
//! the length from nose to tail, about 0.3 of the body scale of a behemoth. The green iguana carries a
//! row of spines along its back and tail, taller in males, on a body of 1.2 to 2 m with a snout to
//! vent length of 30 to 42 cm (<https://en.wikipedia.org/wiki/Green_iguana>, which gives no spine
//! length): its longest nape spines, a few centimetres, are taken as about a tenth of the snout to vent
//! length, an estimate.

/// Height of the tallest spine of a ridge over the body length scale, unitless: a tenth of the snout to
/// vent length of an iguana, which is about 0.8 of the body scale.
pub const SPINE: f32 = 0.08;

/// Height of the tallest plate of an armoured ridge over the body length scale, unitless: two thirds of
/// the stegosaur plate, so a harmless armoured grazer is not a stegosaur and a boss, at 1.5 times, is.
pub const PLATE: f32 = 0.2;

/// Thickness of a spine across the back over its height, unitless.
pub const SPINE_THICK: f32 = 0.4;

/// Thickness of a plate across the back over its height, unitless: a stegosaur plate is thin.
pub const PLATE_THIN: f32 = 0.07;

/// Thickness over height under which a blade is drawn as a plate and not a spine, unitless.
pub const FLAT: f32 = 0.25;

/// Distance between two blades over the height of the tallest blade of their row, unitless.
pub const PITCH: f32 = 0.9;

/// Share of its slot along the row the base of the tallest blade fills, unitless.
pub const FILL: f32 = 0.7;

/// Share of its slot along the row the base of the tallest plate fills, unitless: over 1, so each plate
/// laps over the next.
pub const LAP: f32 = 1.2;

/// Share of the height of a plate at which it is widest, and its width there over that of its base,
/// unitless: the shoulder of the pentagon.
pub const SHOULDER: f32 = 0.45;

/// Width of a plate at its shoulder over the width of its base, unitless.
pub const WIDEST: f32 = 1.25;

/// Most blades in the row of one part, in blades.
pub const ROW: usize = 4;

/// Least blades in the row over the torso, in blades.
pub const LEAST: usize = 3;

/// Most blades in the whole ridge, in blades.
pub const MOST: usize = 9;

/// Share of the height of the tallest blade a blade loses per whole row length away from it, unitless.
pub const FALL: f32 = 0.5;

/// Height of the first blade of a row over the last blade of the row before it, unitless: the ridge
/// keeps falling across a joint.
pub const JOIN: f32 = 0.9;

/// Distance the tip of a blade leans back over its height, unitless.
pub const SWEEP: f32 = 0.35;

/// Depth the ends of a row sink into a round back over the row length, unitless: a row laid straight
/// over a ball would leave its end blades in the air.
pub const ARCH: f32 = 0.08;

/// Share of the length of a torso its row runs along, unitless.
pub const COVER: f32 = 0.7;

/// Share of the length of a neck or a tail link its row runs along, unitless.
pub const COVER_LINK: f32 = 0.8;

/// Where along the row over the torso the tallest spine stands, 0 at the front to 1 at the back: over
/// the shoulders, as on an iguana.
pub const SHOULDERS: f32 = 0.3;

/// Where along the row over the torso the tallest plate stands: over the middle of the back, a little
/// towards the hips, so the row is largest in its middle.
pub const HIPS: f32 = 0.55;

/// Most links of a neck or a tail that carry a row, in parts.
pub const LINKS: usize = 2;

/// Points around a blade drawn from afar.
pub const SIDES: usize = 6;

/// Angle a blade drawn near curls back over its length, in radians.
pub const CURL: f32 = 0.3;
