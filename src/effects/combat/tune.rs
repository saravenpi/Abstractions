//! Tuning of the marks of a fight. Sizes are in metres, times in seconds, colours in linear RGB,
//! where a channel above 1 glows under bloom.

/// Effects alive at once. A new one past this takes the slot of the one nearest its end.
pub const SLOTS: usize = 24;

/// Quads each effect may draw, its share of the one mesh.
pub const QUADS: usize = 20;

/// Size, life and spikes of the mark of a light, a heavy and a crushing blow.
pub const WEIGHED: [(f32, f32, u8); 3] = [(0.35, 0.16, 6), (0.6, 0.24, 8), (1.0, 0.34, 12)];

/// Width of a spike at its base, as a share of the size of its star.
pub const SPIKE_WIDTH: f32 = 0.22;

/// Width of a streak, as a share of the size of its burst.
pub const STREAK_WIDTH: f32 = 0.07;

/// Share of the size its burst a streak flies out to, at the least.
pub const STREAK_REACH: f32 = 0.6;

/// How far a streak leans off the way out of the struck surface, unitless: 1 is 45 degrees.
pub const SPREAD: f32 = 1.2;

/// Segments of a ring.
pub const RING_SEGMENTS: usize = 20;

/// Width of a ring as a share of its size, when it starts.
pub const RING_WIDTH: f32 = 0.18;

/// Metres a ring laid on the ground floats over it, so the ground does not hide it.
pub const RING_LIFT: f32 = 0.08;

/// Share of its life an effect takes to reach its full size: the pop comes in the first quarter.
pub const POP: f32 = 0.25;

/// Angle in radians of one row of the 540-row picture at the default field of view of 75 degrees.
pub const ROW: f32 = 0.002_424;

/// Rows a mark spans at least however far it is, so a far blow still shows.
pub const LEAST_ROWS: f32 = 6.0;

/// Seconds between two flashes over the picture at the least: under three a second, the general
/// flash threshold of WCAG 2.3.1.
pub const FLASH_GAP: f32 = 0.34;

/// Seconds a flash over the picture lasts once the hitstop lets it go.
pub const FLASH_LIFE: f32 = 0.1;

/// Peak opacity of a flash over the picture.
pub const FLASH_PEAK: f32 = 0.4;

/// Metres in front of the eye the flash quad stands, and half its side there: it covers a field
/// of view up to 157 degrees across, a 110 degree view on an ultrawide screen included.
pub const FLASH_AT: (f32, f32) = (0.3, 1.5);

/// Share of their brightness the marks keep when the flashes are reduced.
pub const REDUCED: f32 = 0.6;

/// Colour of a blow taken on a guard: a cold white.
pub const GUARD: [f32; 3] = [1.8, 2.2, 3.0];

/// Colour of a parry: the brightest white.
pub const PARRY: [f32; 3] = [3.0, 3.0, 3.0];

/// Colour of the lines of a dodge: a soft white.
pub const DASH: [f32; 3] = [1.3, 1.4, 1.5];

/// Width in metres and life of the lines of a dodge.
pub const DASH_LOOK: (f32, f32) = (0.04, 0.28);

/// Heights in metres over the feet of the lines of a dodge.
pub const DASH_HEIGHTS: [f32; 4] = [0.25, 0.6, 0.95, 1.3];

/// Metres a dodging body must have moved before its lines show.
pub const DASH_LEAST: f32 = 0.3;

/// Cracks a stomp lays, each of two quads.
pub const CRACKS: usize = 7;

/// Colour of the glint over a body winding up a heavy blow: a hot red.
pub const GLINT: [f32; 3] = [3.0, 0.9, 0.3];

/// Size and life of the glint of a heavy windup.
pub const GLINT_LOOK: (f32, f32) = (0.5, 0.4);

/// Colour of the warning over a body winding up a blow a guard cannot parry: a deep crimson.
pub const PERIL: [f32; 3] = [3.0, 0.1, 0.15];

/// Size and life of the warning of a blow a guard cannot parry, metres and seconds: larger and
/// longer than the glint, so it reads at a glance.
pub const PERIL_LOOK: (f32, f32) = (0.8, 0.6);

/// Metres over its feet the glint of a body with no drawn part stands, and a parry flashes.
pub const LIFT: f32 = 1.1;

/// Seconds the cracks of a stomp last: they open at once, hold, then fade over their second half.
pub const CRACK_LIFE: f32 = 4.5;

/// Length of the cracks of a stomp as a share of its reach, and the least and the most in metres.
pub const CRACK_SIZE: (f32, f32, f32) = (0.35, 0.4, 3.0);

/// Share of the colour of the ground a crack keeps: cracks are dark.
pub const CRACK_TONE: f32 = 0.25;

/// Share of the colour of the ground a puff of dust is lightened to: dust is the soil, dry and fine.
pub const PUFF_TONE: f32 = 1.3;

/// Billows of dust of a footfall and of a stomp, at the least and the most.
pub const BILLOWS: [(f32, f32); 2] = [(2.0, 5.0), (6.0, 12.0)];

/// Radius in metres of a billow as a share of the reach of its shock, and the least and the most, of a
/// footfall and of a stomp.
pub const BILLOW_SIZE: [(f32, f32, f32); 2] = [(0.35, 0.3, 1.0), (0.12, 0.5, 2.0)];

/// Speed in metres per second a billow rolls out at from a shock of a metre of reach; it grows as the
/// square root of the reach.
pub const BILLOW_SPEED: f32 = 1.6;

/// Most seconds a billow of a footfall and of a stomp lives; the shortest lives half that.
pub const BILLOW_LIFE: [f32; 2] = [1.2, 2.5];

/// Opacity at the middle of a billow of dust, and of a puff of spray.
pub const BILLOW_ALPHA: (f32, f32) = (0.6, 0.45);

/// Puffs of the low, fast skirt of dust a stomp runs out at its ring.
pub const SKIRT: usize = 8;

/// Size, speed and life of a puff of the skirt, as shares of those of a billow.
pub const SKIRT_LOOK: (f32, f32, f32) = (0.45, 2.2, 0.4);

/// Puffs of mist a splash of spit raises, their size as a share of its reach, and their life.
pub const MIST: (usize, f32, f32) = (3, 0.25, 0.6);

/// Drops a stomp in water throws, the radius in metres of the largest from a shock of a metre of reach,
/// and their speed in metres per second.
pub const SPRAY: (usize, f32, f32) = (12, 0.02, 3.5);

/// Debris chunks a stomp throws.
pub const DEBRIS: usize = 10;

/// Radius in metres of the largest chunk thrown by a stomp of a metre of reach.
pub const CHUNK: f32 = 0.05;

/// Speed in metres per second a chunk of a stomp of a metre of reach leaves at.
pub const CHUNK_SPEED: f32 = 3.0;

/// Reach in metres at which a shock shakes the view fully; and how many reaches away its shake ends.
pub const SHAKE: (f32, f32) = (4.0, 6.0);
