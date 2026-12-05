//! Tuning of the segmented bodies: the outline of a chain of segments from its head end to its tail,
//! and the size of each body and of its legs against the body length scale. All are design values,
//! read off pictures of centipedes, beetles, mantises and spiders.

/// Width of the first segment of a chain, behind the head, over the width of its widest, unitless.
pub const NAPE: f32 = 0.85;

/// Where along a chain its widest segment lies, 0 at the head end to 1 at the tail, unitless.
pub const SWELL: f32 = 0.25;

/// Width of the last segment of a chain over the width of its widest, unitless.
pub const TAIL: f32 = 0.4;

/// Width of the tip of a segment over the width of the root of the next, unitless: the next segment
/// stands out a tenth around the end of the one before, so the joints read as rings.
pub const RING: f32 = 0.9;

/// Width of the tip of the last segment of a chain over the width of its root, unitless.
pub const TAIL_TIP: f32 = 0.45;

/// Length a segment is drawn at over the distance between two joints of its chain, unitless: each
/// segment reaches inside the next, so a chain that bends shows no gap.
pub const OVERLAP: f32 = 1.25;

/// Depth of a segment over its width, unitless: a little flat.
pub const DEEP: f32 = 0.8;

/// Width of the widest segment of a crawler over the body length scale, unitless.
pub const CRAWLER_WIDTH: f32 = 0.18;

/// Length of a crawler from its first segment to its last over the body length scale, unitless, when
/// its segments are not held shorter for its legs to step together.
pub const CRAWLER_LENGTH: f32 = 0.9;

/// Leg length of a crawler over the body length scale, unitless: short legs, long enough that the
/// knee shows clear of the body from the side.
pub const CRAWLER_LEG: f32 = 0.38;

/// Segments with no legs at the tail end of a crawler.
pub const CRAWLER_TAIL: usize = 2;

/// How far back the foot of the last pair of legs of a crawler rests over how far out, unitless; the
/// first pair rests as far forward, and the pairs between fan from one to the other.
pub const CRAWLER_FAN: f32 = 0.4;

/// Leg length of a hexapod over the body length scale, unitless.
pub const HEXAPOD_LEG: f32 = 0.66;

/// How far forward the foot of a front leg of a hexapod rests and how far back the foot of a hind
/// leg, over how far out, unitless: an insect reaches ahead with its front legs and pushes with its
/// hind ones.
pub const HEXAPOD_FAN: f32 = 0.6;

/// Leg length of a mantid over the body length scale, unitless.
pub const MANTID_LEG: f32 = 0.58;

/// How far forward the foot of a front walking leg of a mantid rests and how far back the foot of a
/// hind one, over how far out, unitless.
pub const MANTID_FAN: f32 = 0.35;

/// Leg length of an arachnid over the body length scale, unitless: a span near three body widths.
pub const ARACHNID_LEG: f32 = 0.72;

/// How far forward the foot of the first leg of an arachnid rests and how far back the foot of its
/// last, over how far out, unitless: the legs of a spider fan round its body.
pub const ARACHNID_FAN: f32 = 0.7;

/// Width, height and length of the abdomen of a hexapod over the body length scale, unitless: the
/// soft hind body behind the thorax that carries the legs.
pub const HEXAPOD_ABDOMEN: [f32; 3] = [0.5, 0.34, 0.62];

/// Width, height and length of the abdomen of an arachnid over the body length scale, unitless:
/// larger than the front body that carries the legs, as a spider's is.
pub const ARACHNID_ABDOMEN: [f32; 3] = [0.46, 0.36, 0.56];

/// Where the abdomen joins the front body: up from its middle over its height, and back from its
/// middle over its length, both unitless.
pub const WAIST: (f32, f32) = (0.1, 0.36);
