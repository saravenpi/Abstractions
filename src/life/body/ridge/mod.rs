//! The dorsal ridge: one rigid part that draws a row of spines or plates along the back of the part it
//! grows from, as the crest of an iguana or the plates of a stegosaur, so a row of many blades costs one
//! part per carrying segment and not one per blade.
//!
//! A ridge is a part of kind `Horn` and shape `Fan`. In its frame it hangs along -Y from its socket, out
//! of the back, and +Z runs back towards the tail. Its size gives the thickness of its tallest blade
//! across the back (x), the height of its tallest blade (y) and the length of its row (z). Its taper
//! gives where along the row, 0 at the front and 1 at the back, the tallest blade stands. The blades
//! are graded away from it, swept back, and drawn as plates when they are thin.

pub mod tune;

use std::f32::consts::TAU;

use bevy::math::{Vec2, Vec3};

use self::tune::{ARCH, FALL, FILL, FLAT, LAP, PITCH, ROW, SHOULDER, SIDES, SWEEP, WIDEST};
use super::soup::Soup;
use super::{Part, PartKind, ShapeKind};

/// One blade of a ridge, in the frame of its part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blade {
    /// Middle of its base, metres. It lies a little inside the back at the ends of a row.
    pub base: Vec3,
    /// Its tip, metres.
    pub tip: Vec3,
    /// Half thickness across the back (x) and half length along the row (y) of its base, metres.
    pub half: Vec2,
    /// Whether it is a flat plate and not a spine.
    pub plate: bool,
}

impl Blade {
    /// Returns its width at the share `u` of the way from its base to its tip, over its base width: a
    /// spine narrows to its point, a plate widens to a shoulder and runs straight to its point from
    /// there, a pentagon as a stegosaur plate is.
    pub fn wide(&self, u: f32) -> f32 {
        let u = u.clamp(0.0, 1.0);
        match self.plate {
            true if u < SHOULDER => 1.0 + (WIDEST - 1.0) * u / SHOULDER,
            true => WIDEST * (1.0 - u) / (1.0 - SHOULDER),
            false => (1.0 - u).powf(0.8),
        }
    }
}

/// Returns whether `part` is a dorsal ridge.
pub fn is(part: &Part) -> bool {
    part.kind == PartKind::Horn && part.shape == ShapeKind::Fan
}

/// Returns how many blades a ridge of extent `size` carries: one every [`PITCH`] heights of its
/// tallest blade along its row, from 1 to [`ROW`].
pub fn count(size: Vec3) -> usize {
    let slots = size.z / (PITCH * size.y).max(1e-4);
    slots.round().clamp(1.0, ROW as f32) as usize
}

/// Returns the blades of the ridge `part`, front first.
pub fn blades(part: &Part) -> Vec<Blade> {
    let size = part.size;
    let n = count(size);
    let pitch = size.z / n as f32;
    let plate = size.x < FLAT * size.y;
    let fill = if plate { LAP } else { FILL };
    let blade = |i: usize| {
        let u = (i as f32 + 0.5) / n as f32;
        let share = 1.0 - FALL * (u - part.taper.clamp(0.0, 1.0)).abs();
        let height = size.y * share;
        let grade = 0.4 + 0.6 * share;
        let z = (u - 0.5) * size.z;
        let sink = ARCH * size.z * (2.0 * u - 1.0).powi(2);
        Blade {
            base: Vec3::new(0.0, sink, z),
            tip: Vec3::new(0.0, -height, z + SWEEP * height),
            half: Vec2::new(0.5 * size.x, 0.5 * fill * pitch) * grade,
            plate,
        }
    };
    (0..n).map(blade).collect()
}

/// Returns the number of triangles the far mesh of the ridge `part` has, without building it.
pub fn triangles(part: &Part) -> usize {
    count(part.size) * (4 * SIDES - 2)
}

/// Returns the flat white far geometry of the ridge `part` in its own frame: each blade a cone of
/// [`SIDES`] sides through its base, its middle and its tip.
pub fn geometry(part: &Part) -> Soup {
    let mut soup = Soup::default();
    for blade in blades(part) {
        cone(&mut soup, &blade);
    }
    soup
}

/// Returns the outline of `blade` the share `u` of the way from its base to its tip, level with the back.
fn outline(blade: &Blade, u: f32) -> Vec<Vec3> {
    let centre = blade.base.lerp(blade.tip, u);
    let half = blade.half * blade.wide(u);
    (0..SIDES)
        .map(|i| (i as f32 + 0.5) / SIDES as f32 * TAU)
        .map(|a| centre + Vec3::new(half.x * a.cos(), 0.0, half.y * a.sin()))
        .collect()
}

/// Adds `blade` to `soup` as a closed cone: `4 * SIDES - 2` triangles.
fn cone(soup: &mut Soup, blade: &Blade) {
    let rings = [outline(blade, 0.0), outline(blade, 0.5)];
    let middle = blade.base.lerp(blade.tip, 0.5);
    let out = |p: Vec3, c: Vec3| Vec3::new(p.x - c.x, 0.0, p.z - c.z);
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        let band = [rings[0][i], rings[0][j], rings[1][j], rings[1][i]];
        soup.quad(band, out(0.5 * (band[0] + band[1]), blade.base));
        let edge = [rings[1][i], rings[1][j]];
        soup.tri(
            [blade.tip, edge[0], edge[1]],
            out(0.5 * (edge[0] + edge[1]), middle),
        );
    }
    for i in 1..SIDES - 1 {
        soup.tri([rings[0][0], rings[0][i], rings[0][i + 1]], Vec3::Y);
    }
}
