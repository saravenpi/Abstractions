//! The plain near shapes: a round body, a limb with rounded joints, a thorn and a ribbed membrane,
//! each the smooth, finely divided form of one shape of `shape`.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Vec2, Vec3};

use super::Look;
use super::coat::Coat;
use super::fur::grow;
use super::pipe::oval;
use super::rows::{rows, tint};
use super::sheet::Skin;
use crate::life::body::{Part, PartKind, ShapeKind, sail};

/// Points across one face of a membrane.
const FAN: usize = 12;

/// Returns the near skin of `part` in its plain shape, painted with `coat`. A sail takes the rings of
/// `sail`: a long base, a fleshy root and a round rim.
pub fn plain(look: &Look, part: &Part, coat: &Coat) -> Skin {
    let half = part.size * 0.5;
    let rings = match part.shape {
        ShapeKind::Ball => round(half, girth(part), 2.0),
        ShapeKind::Block => round(half, 16, 5.0),
        ShapeKind::Taper => limb(part),
        ShapeKind::Spike => thorn(part),
        ShapeKind::Fan if sail::is(part) => sail::rings(part),
        ShapeKind::Fan => web(part),
    };
    let solid = !matches!(part.shape, ShapeKind::Fan | ShapeKind::Spike);
    let (rings, tones) = rows(rings, coat.cover, part);
    let mut skin = Skin::default();
    let first = skin.tube(&rings, coat.tile(look));
    skin.paint(first, |p, n| coat.tone(p, n));
    tint(&mut skin, &tones);
    if solid && coat.furred() {
        grow(&mut skin, look, part, coat.up);
    }
    skin
}

/// Returns the number of points around the near shape of `part`: most on the largest parts.
fn girth(part: &Part) -> usize {
    match part.kind {
        PartKind::Torso | PartKind::Bell | PartKind::Blob => 24,
        PartKind::Segment | PartKind::Pelvis => 18,
        _ => 16,
    }
}

/// Returns the rings of a closed round shape of half extents `half` centred on the origin, `n` points
/// around: `power` 2 is an ellipsoid, more is a box with round edges.
pub fn round(half: Vec3, n: usize, power: f32) -> Vec<Vec<Vec3>> {
    let rows = (2 * n / 3).max(6);
    let curve = |t: f32| t.signum() * t.abs().powf(2.0 / power);
    (0..=rows)
        .map(|row| FRAC_PI_2 - PI * row as f32 / rows as f32)
        .map(|lat| {
            let wide = curve(lat.cos().max(0.0));
            let axes = [Vec3::X * half.x * wide, Vec3::Z * half.z * wide];
            oval(n, Vec3::Y * half.y * curve(lat.sin()), axes, power)
        })
        .collect()
}

/// Returns `n` point ovals of half extents `half` scaled by each `(height, scale)` of `rows`.
fn stack(rows: &[(f32, f32)], half: Vec2, n: usize) -> Vec<Vec<Vec3>> {
    let ring = |&(y, scale): &(f32, f32)| {
        let axes = [Vec3::X * half.x * scale, Vec3::Z * half.y * scale];
        oval(n, Vec3::Y * y, axes, 2.0)
    };
    rows.iter().map(ring).collect()
}

/// Returns the rings of a limb hanging from the origin: a dome over its socket, a shaft that swells
/// where muscle lies and narrows to its taper, and a round end that fills the joint below. A foot ends
/// flat on its sole.
fn limb(part: &Part) -> Vec<Vec<Vec3>> {
    let half = Vec2::new(part.size.x, part.size.z) * 0.5;
    let (long, taper) = (part.size.y, part.taper.max(0.05));
    let swell = match part.kind {
        PartKind::Thigh | PartKind::Shin | PartKind::Neck => 0.1,
        _ => 0.0,
    };
    let dome = 0.5 * half.min_element();
    let end = match part.kind {
        PartKind::Foot => 0.0,
        _ => dome * taper,
    };
    let wide = |u: f32| (1.0 + (taper - 1.0) * u) * (1.0 + swell * (PI * u).sin());
    let mut rows = vec![(dome, 0.0), (0.87 * dome, 0.5), (0.5 * dome, 0.87)];
    rows.extend(
        (0..=8)
            .map(|i| i as f32 / 8.0)
            .map(|u| (-long * u, wide(u))),
    );
    rows.push((-long - 0.5 * end, 0.87 * taper));
    rows.push((-long - 0.87 * end, 0.5 * taper));
    rows.push((-long - end, 0.0));
    stack(&rows, half, 14)
}

/// Returns the rings of a thorn hanging from the origin: a closed base and a round cone to its tip.
fn thorn(part: &Part) -> Vec<Vec<Vec3>> {
    let half = Vec2::new(part.size.x, part.size.z) * 0.5;
    let mut rows = vec![(0.0, 0.0)];
    let shares = (0..=8).map(|i| i as f32 / 8.0);
    rows.extend(shares.map(|u| (-part.size.y * u, (1.0 - u).powf(0.8))));
    stack(&rows, half, 10)
}

/// Returns the rings of a membrane hanging from the origin in the YZ plane: a wing, a fin, a frill or
/// a sail, thick at its root and along its ribs, thin between them, with a scalloped edge.
fn web(part: &Part) -> Vec<Vec<Vec3>> {
    let size = part.size;
    let thick = (0.5 * size.x).max(0.012 * size.y);
    let rim = |u: f32| {
        let long = size.y * (1.0 - 0.25 * u * u) * (1.0 - 0.06 * (3.0 * PI * u).sin().abs());
        Vec3::new(0.03 * size.y * (1.0 - u * u), -long, 0.5 * size.z * u)
    };
    let point = |s: f32, j: usize| {
        let (u, face) = match j < FAN {
            true => (j as f32 / FAN as f32 * 2.0 - 1.0, 1.0),
            false => (1.0 - (j - FAN) as f32 / FAN as f32 * 2.0, -1.0),
        };
        let rib = 0.55 + 0.45 * (3.0 * PI * u).cos().abs();
        let open = if s < 1.0 { 1.0 - 0.75 * s } else { 0.0 };
        let swell = thick * open * rib * (1.0 - u * u).max(0.0).sqrt();
        rim(u) * s + Vec3::X * face * swell
    };
    [0.0, 0.12, 0.3, 0.5, 0.7, 0.88, 1.0]
        .into_iter()
        .map(|s| (0..2 * FAN).map(|j| point(s, j)).collect())
        .collect()
}
