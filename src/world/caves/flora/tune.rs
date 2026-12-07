//! Tuning of the living flora of a cave: the shape of its fungi, how a cluster varies, and the roots,
//! leaves and threads that hang from its roof.

/// Sides around the cap of a fungus, and around its stem. Counts.
pub const SIDES: (usize, usize) = (32, 16);

/// Rings of the upper face of a cap from its rim to its crown, of the roll of its rim, and of its
/// underside from the stem out to the rim. Counts.
pub const RINGS: (usize, usize, usize) = (10, 6, 5);

/// Rings of a stem from its foot to its top. A count.
pub const STEM_RINGS: usize = 12;

/// Height of the crown of a cap over the top of its stem, as a share of its radius: on a young
/// button and on an old flat cap. Unit: none.
pub const DOME: (f32, f32) = (0.72, 0.22);

/// How far the rim of a young cap droops under the top of its stem, as a share of its radius; an old
/// cap droops none. Unit: none.
pub const DROOP: f32 = 0.12;

/// Radius of the roll of the rim of a cap, as a share of its radius. Unit: none.
pub const ROLL: f32 = 0.08;

/// Radians the rim of a young cap curls in under itself past straight down; an old one flares out by
/// the second. Unit: radians.
pub const CURL: (f32, f32) = (0.8, 0.25);

/// Gill plates under a cap, every other one a short one from halfway out, as on a real mushroom. A count.
pub const GILLS: usize = 40;

/// Rows of a gill plate from the stem out to the rim. A count.
pub const GILL_ROWS: usize = 5;

/// Depth of the gills under a cap, as a share of its radius. Unit: none.
pub const GILL_DEPTH: f32 = 0.1;

/// Share of the radius of a cap where the underside meets the stem. Unit: none.
pub const GILL_INNER: f32 = 0.1;

/// How far the rim of a cap strays from a circle, out and up, as shares of its radius. Unit: none.
pub const WOBBLE: (f32, f32) = (0.06, 0.03);

/// Radius of the bulb at the foot of a stem, and of the shaft under the cap, as shares of the radius
/// of its cap. The bulb is the foot `feet::fungus_foot` seats. Unit: none.
pub const STEM: (f32, f32) = (0.22, 0.11);

/// Share of a stem from its foot where its bulb swells widest, and half the share it spans. Unit: none.
pub const BULB: (f32, f32) = (0.07, 0.14);

/// Share of a stem from its foot where its ring hangs, and the most the ring stands out, as a share of
/// the radius of its cap. Unit: none.
pub const SKIRT: (f32, f32) = (0.8, 0.2);

/// Most lean of a fungus from the upright, as the tangent of its angle: about 12 degrees. Unit: none.
pub const TILT: f32 = 0.22;

/// Most sideways bow of a stem at its middle, as a share of its height. Unit: none.
pub const BEND: f32 = 0.12;

/// Most small fungi growing at the foot of a giant one, and the least and most of its size they take.
/// A count, and shares.
pub const KIN: (u32, f32, f32) = (5, 0.18, 0.6);

/// The youngest and oldest a giant fungus is, from 0 a closed button to 1 an old flat cap. Unit: none.
pub const RIPE: (f32, f32) = (0.45, 0.95);

/// Most a fungus shifts the colour of its kind, up or down, as a share. Unit: none.
pub const TINT: f32 = 0.12;

/// Share of the colour of a cap its gills and the underside keep: they are in the shade. Unit: none.
pub const UNDER: f32 = 0.45;

/// The pale colour a stem takes, in linear RGB, mixed with the colour of its cap by [`STEM_PALE`].
pub const BONE: [f32; 3] = [0.62, 0.58, 0.5];

/// Share of [`BONE`] in the colour of a stem. Unit: none.
pub const STEM_PALE: f32 = 0.65;

/// The colour of the bark of a hanging root, in linear RGB. Unit: none.
pub const BARK: [f32; 3] = [0.11, 0.075, 0.05];

/// Least and most strands in one clump of roots, a count, and the shortest a strand is, as a share of
/// the length of its clump.
pub const STRANDS: (u32, u32, f32) = (3, 7, 0.45);

/// Sides around a strand. A count.
pub const STRAND_SIDES: usize = 6;

/// Metres of strand between two rings along it, and the fewest and most rings one takes.
pub const STRAND_STEP: (f32, usize, usize) = (0.08, 12, 40);

/// Radius of a strand at its crack, the least and the most, in metres.
pub const STRAND_WIDTH: (f32, f32) = (0.012, 0.03);

/// Metres a strand bows out from its crack before it falls plumb, least and most, as a share of its
/// length. Unit: none.
pub const REACH: (f32, f32) = (0.06, 0.22);

/// Metres a strand kinks to the side, as a share of its length. Unit: none.
pub const KINK: f32 = 0.03;

/// Metres the tip of a strand swings in a full sway, as a share of its length. Unit: none.
pub const SWING: f32 = 0.05;

/// Metres of strand between two leaves or tufts, least and most.
pub const LEAF_GAP: (f32, f32) = (0.12, 0.3);

/// Length of a leaf in metres, least and most, and its width as a share of its length.
pub const LEAF: (f32, f32, f32) = (0.06, 0.14, 0.36);

/// Least and most glow-worm threads around a clump of the bioluminescent grotto, and their least and
/// most length in metres. Their larvae on the roof are real lights: Arachnocampa hangs 30 to 50 cm.
pub const THREADS: (u32, u32, f32, f32) = (6, 14, 0.12, 0.5);

/// Radius of a glow-worm thread in metres: a real one is under a millimetre, drawn wider so that it
/// does not shimmer away.
pub const THREAD_WIDTH: f32 = 0.004;
