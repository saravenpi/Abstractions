//! The sail: a membrane that rises from a long base on the midline of the part it grows from, as the
//! sail of a Dimetrodon rises from its back, the casque of a cassowary from its skull or a mane from a
//! neck. It is thick and fleshy where it leaves the body, thins quickly to a rounded rim, and its base
//! is sunk a little so no edge of it stands in the air.
//!
//! A sail is a part of kind `Plate` and shape `Fan` on the midline. In its frame it hangs along -Y from
//! its socket, out of the body, and +Z runs back towards the tail. Its size gives the thickness of its
//! base (x), the height of its crown (y) and the length of its base (z). Its taper gives where along
//! the base, 0 at the front and 1 at the back, the crown stands. A paired frill, a wing and a fin stay
//! plain fans that open from one point.

use bevy::math::{Mat3, Quat, Vec3};

use super::soup::Soup;
use super::{Part, PartKind, ShapeKind};

/// Thickness of a sail near its rim over the thickness of its base, unitless.
const THIN: f32 = 0.05;

/// Depth its base lies under its socket line over the thickness of its base, unitless.
const SKIRT: f32 = 0.35;

/// Power of the slope of the rim behind the crown: 1 is a straight line, more is hollow.
const SLOPE: f32 = 1.15;

/// Spans along a sail drawn from afar.
const SPANS: usize = 6;

/// Points along each face of a sail drawn near.
const ALONG: usize = 12;

/// Shares of the way from the base to the rim at which the rings of a sail drawn near stand.
const ROWS: [f32; 9] = [0.0, 0.08, 0.2, 0.35, 0.5, 0.65, 0.8, 0.92, 1.0];

/// Returns whether `part` is a sail.
pub fn is(part: &Part) -> bool {
    part.kind == PartKind::Plate && part.shape == ShapeKind::Fan && part.side == 0
}

/// Returns the rest rotation that hangs a sail or a ridge out along `up` with its base running along
/// `back`, both unit and square to each other.
pub fn stand(up: Vec3, back: Vec3) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(back.cross(up), -up, back))
}

/// Returns the height of the rim of `part` over its base at the share `u` of its base, over the height
/// of its crown: a quarter of an oval up to the crown, steep at the front, and a long slope down from
/// it to the back, a little hollow, so the outline is no half disc.
pub fn rise(part: &Part, u: f32) -> f32 {
    let peak = part.taper.clamp(0.2, 0.8);
    match u < peak {
        true => (1.0 - (1.0 - (u / peak).clamp(0.0, 1.0)).powi(2)).sqrt(),
        false => ((1.0 - u) / (1.0 - peak)).clamp(0.0, 1.0).powf(SLOPE),
    }
}

/// Returns the point of the surface of `part` at the share `u` of its base and the share `v` of the way
/// from its base to its rim, on the right face when `face` is 1 and on the left when it is -1.
pub fn at(part: &Part, (u, v): (f32, f32), face: f32) -> Vec3 {
    let (size, rise) = (part.size, rise(part, u));
    let flare = (1.0 - THIN) * (1.0 - v).powi(3) + THIN * (1.0 - v).max(0.0).sqrt();
    Vec3::new(
        face * 0.5 * size.x * rise.sqrt() * flare,
        SKIRT * size.x * (1.0 - v) - size.y * rise * v,
        (u - 0.5) * size.z,
    )
}

/// Returns the number of triangles the far mesh of a sail has.
pub fn triangles() -> usize {
    8 * SPANS
}

/// Returns the flat white far geometry of the sail `part` in its own frame: two faces of [`SPANS`]
/// spans, each a thick band from the base and a thin one up to the rim.
pub fn geometry(part: &Part) -> Soup {
    let mut soup = Soup::default();
    let column = |i: usize, face: f32| {
        let u = i as f32 / SPANS as f32;
        [0.0, 0.4, 1.0].map(|v| at(part, (u, v), face))
    };
    for face in [1.0, -1.0] {
        for i in 0..SPANS {
            let (a, b) = (column(i, face), column(i + 1, face));
            soup.quad([a[0], a[1], b[1], b[0]], Vec3::X * face);
            soup.quad([a[1], a[2], b[2], b[1]], Vec3::X * face);
        }
    }
    soup
}

/// Returns the rings of the near skin of the sail `part`, from its base to its rim: each runs along the
/// right face from the front to the back and returns along the left one. The rim closes on one line.
pub fn rings(part: &Part) -> Vec<Vec<Vec3>> {
    let point = |v: f32, j: usize| {
        let (u, face) = match j < ALONG {
            true => (j as f32 / ALONG as f32, 1.0),
            false => (1.0 - (j - ALONG) as f32 / ALONG as f32, -1.0),
        };
        at(part, (u, v), face)
    };
    let ring = |v: f32| (0..2 * ALONG).map(|j| point(v, j)).collect();
    ROWS.into_iter().map(ring).collect()
}
