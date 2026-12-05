//! Tuning of anatomy: how much room the focal feature keeps, how it grows with danger, its sizes, and
//! the shares of the muscle masses.

use bevy::math::Vec3;

/// Parts a vertebrate keeps free for its focal feature while it is built, in parts.
pub const ROOM: usize = 2;

/// Last skeletal archetype that keeps [`ROOM`]: the deer. The eight-legged strider and the crawler
/// after it need every part for their legs.
pub const VERTEBRATES: u8 = 12;

/// Share the focal feature grows at full danger, unitless: a boss draws it 1.5 times its plain size.
pub const GAIN: f32 = 0.5;

/// Lightest boss at home gravity in kilograms, as `web::boss` draws it: from this mass on, a species
/// is as dangerous as a boss.
pub const GIANT: f32 = 18_000.0;

/// Least and most of the gravity factor on [`GIANT`], unitless, as `web::boss` clamps it: light worlds
/// carry heavier bosses.
pub const HEAVY: (f32, f32) = (0.4, 3.0);

/// Coldness from which a species grows a mane, on the scale of -1 (hot) to 1 (cold) of the rule table:
/// a world about 21 kelvin under 288.
pub const MANE_COLD: f32 = 0.35;

/// Danger, 0 to 1, from which a reptile build grows a ridge of spines or plates down its back: a hunter
/// of about 80 kg, a grazer of about a tonne on a home-gravity world.
pub const RIDGE_DANGER: f32 = 0.45;

/// Decades of mass over 1 kg at which the belly sags all it can on a home-gravity world: 10 tonnes.
pub const SAG_DECADES: f32 = 4.0;

/// Share of its half extent a muscle mass may stand out past its part, unitless.
pub const BULGE: f32 = 0.15;

/// Crest height over head height, unitless.
pub const CREST: f32 = 0.7;

/// Shares along the head between which the base of a crest lies: this far behind the eye, where the
/// forehead has risen, and this far along the skull, before its back closes round. Unitless.
pub const CREST_SPAN: (f32, f32) = (0.12, 0.84);

/// Thickness of the base of a crest over the width of the head, unitless.
pub const CREST_THICK: f32 = 0.22;

/// Where along its base the crown of a crest stands, 0 at the brow to 1 at the nape: it sweeps back.
pub const CREST_PEAK: f32 = 0.7;

/// Club radius over tail width, unitless.
pub const CLUB: f32 = 1.2;

/// Mane height over the nape over the body length scale, unitless.
pub const MANE: f32 = 0.14;

/// Length of a grown horn over the plain horn length of its head, unitless.
pub const HORN: f32 = 1.0;

/// Shares down a neck link, from its root, between which the base of a mane lies. Unitless.
pub const MANE_SPAN: (f32, f32) = (0.1, 0.9);

/// Thickness of the base of a mane over the width of the neck, unitless.
pub const MANE_THICK: f32 = 0.5;

/// Where along its base the crown of a mane stands, 0 at the head end to 1 at the shoulders.
pub const MANE_PEAK: f32 = 0.6;

/// Height of the plates an armoured build carries before any grows them, over the height of the plates
/// of a ridge of its size, unitless: low scutes, not a stegosaur's.
pub const ARMOUR: f32 = 0.6;

/// Where the base of a dorsal sail starts and ends along the torso, from -1 at its head end to 1 at
/// its tail end: from behind the withers to over the hips, inside the stations of every loft.
pub const SAIL_SPAN: (f32, f32) = (-0.45, 0.65);

/// Places along the base of a sail at which the back line under it is read, in places.
pub const SAMPLES: usize = 32;

/// Half axes of a shoulder or haunch mass over the half extent of the torso, at a donor share of 1.
pub const GIRDLE: Vec3 = Vec3::new(0.7, 0.6, 0.45);

/// Height of a shoulder or haunch mass over its hip, as a share of the torso half height.
pub const RISE: f32 = 0.6;

/// Half axes of the belly over the half extent of the torso, unitless.
pub const BELLY: Vec3 = Vec3::new(0.8, 0.55, 0.75);

/// Share of the torso half height the belly drops at full sag, unitless.
pub const DROP: f32 = 0.3;

/// Half axes of the belly under a lofted trunk over the half extent of the torso, unitless: shorter and
/// narrower than [`BELLY`], since the loft already draws the chest and the flank.
pub const PAUNCH: Vec3 = Vec3::new(0.7, 0.45, 0.4);

/// Where the belly under a lofted trunk sits over the half extent of the torso, unitless: how far under
/// the middle its lowest point lies without sag (y, inside the belly line of every loft), and how far
/// towards the head its centre lies (z, under the ribs).
pub const PAUNCH_AT: Vec3 = Vec3::new(0.0, 0.8, -0.1);

/// Share of the torso half height the belly under a lofted trunk drops at full sag, unitless.
pub const PAUNCH_DROP: f32 = 0.5;

/// Where the neck root mass sits over the socket of the neck in the torso, unitless: lower and further
/// back, into the chest.
pub const NECK_IN: Vec3 = Vec3::new(1.0, 0.8, 0.85);

/// Length of the neck root mass along the body over its width, unitless.
pub const NECK_LONG: f32 = 1.3;

/// Share of the thigh length from the hip at which the thigh muscle is thickest, unitless.
pub const THIGH_AT: f32 = 0.35;

/// Half length of the thigh muscle over the thigh length, unitless.
pub const THIGH_LONG: f32 = 0.3;
