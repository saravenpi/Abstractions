//! The stem of a fungus: a smooth tube along its bow, swelling to a bulb at its foot, slim under the
//! cap and flaring a little where it meets it, with a torn ring hanging from it; and the mesh of a whole
//! cluster, stems and caps.

use bevy::prelude::*;

use super::cap::cap;
use super::lathe::{Axis, Part};
use super::shroom::Shroom;
use super::skin::{Knot, Paint, Row, Skin};
use super::tune::{BONE, BULB, SIDES, SKIRT, STEM, STEM_PALE, STEM_RINGS, UNDER};

/// Returns the radius of a stem a share `t` of the way up from its foot, as a share of the radius of
/// its cap: the larger of its bulb and its shaft.
pub fn girth(t: f32) -> f32 {
    let swell = 1.0 - ((t - BULB.0) / BULB.1).powi(2);
    let bulb = STEM.0 * swell.max(0.0).sqrt();
    let flare = 1.0 + 0.15 * ((t - 0.85) / 0.15).clamp(0.0, 1.0).powi(2);
    let shaft = STEM.1 * (1.0 + 0.25 * (1.0 - t)) * flare;
    bulb.max(shaft)
}

/// Returns the frame of the stem of `shroom` a share `t` of the way up, square to its bow.
fn frame(shroom: &Shroom, t: f32) -> Axis {
    let ahead = shroom.stem_at((t + 0.05).min(1.0)) - shroom.stem_at((t - 0.05).max(0.0));
    Axis::along(shroom.stem_at(t), ahead.normalize_or(Vec3::Y), Vec3::X)
}

/// Returns the ring of [`SIDES`] stem knots of `shroom` around `axis`, `r` metres out and `h` along,
/// at `along` metres up the pattern, each pushed out by `torn` at its turn.
fn ring(axis: &Axis, (r, h): (f32, f32), along: f32, torn: &dyn Fn(f32) -> f32) -> Vec<Knot> {
    (0..=SIDES.1)
        .map(|s| {
            let share = s as f32 / SIDES.1 as f32;
            Knot {
                at: axis.at(share, r, h + torn(share)),
                uv: Vec2::new(share, along),
                swing: 0.0,
            }
        })
        .collect()
}

/// How far a ring of the skirt tears down at a share of its turn, in metres.
type Tear<'a> = &'a dyn Fn(f32) -> f32;

/// Adds the ring of `shroom` to `skin` in `paint`: a skirt from its torn edge up and in to the stem.
fn skirt(skin: &mut Skin, shroom: &Shroom, paint: Paint) {
    let axis = frame(shroom, SKIRT.0);
    let (r, cap) = (girth(SKIRT.0), shroom.cap);
    let edge = (r + SKIRT.1).min(STEM.0 * 0.95);
    let seed = (shroom.seed % 1000) as f32;
    let torn = move |share: f32| -0.012 * cap * (1.0 + (share * 37.0 + seed).sin());
    let flat = |_: f32| 0.0_f32;
    let shape: [(f32, f32, Tear); 3] = [
        (edge, -0.07, &torn),
        ((edge + r) * 0.5, -0.025, &flat),
        (r * 0.98, 0.0, &flat),
    ];
    let rows = shape.map(|(out, down, tear)| Row {
        knots: ring(&axis, (out * cap, down * cap), 0.0, tear),
        paint,
    });
    skin.sheet(&rows, true);
}

/// Adds the stem of `shroom` to `skin` in colour `tone`: rings from just under its foot, so it sits in
/// the rock, to the top under its cap, and its ring.
pub fn stem(skin: &mut Skin, shroom: &Shroom, tone: [f32; 3]) {
    let paint = Paint {
        tone,
        part: Part::Stem,
        phase: 0.0,
    };
    let height = shroom.base.distance(shroom.top);
    let flat = |_: f32| 0.0_f32;
    let rows: Vec<Row> = (0..=STEM_RINGS)
        .map(|k| {
            let t = (k as f32 / STEM_RINGS as f32).powf(1.4);
            let sink = if k == 0 { -0.04 * shroom.cap } else { 0.0 };
            let knots = ring(
                &frame(shroom, t),
                (girth(t) * shroom.cap, sink),
                t * height,
                &flat,
            );
            Row { knots, paint }
        })
        .collect();
    skin.sheet(&rows, true);
    skirt(skin, shroom, paint);
}

/// Returns the mesh of the cluster `shrooms`, laid around the foot of the first, in the linear colour
/// `tone` of its kind: the caps in it, shifted by the tint of each, the gills darker and the stems paler.
pub fn cluster_mesh(shrooms: &[Shroom], tone: [f32; 4]) -> Mesh {
    let mut skin = Skin::around(shrooms.first().map_or(Vec3::ZERO, |s| s.base));
    for shroom in shrooms {
        let col = [tone[0], tone[1], tone[2]].map(|c| c * shroom.tint);
        let pale = [0, 1, 2].map(|i| col[i] + (BONE[i] - col[i]) * STEM_PALE);
        let under = [0, 1, 2].map(|i| col[i] * UNDER + (BONE[i] - col[i] * UNDER) * 0.3);
        stem(&mut skin, shroom, pale);
        cap(&mut skin, shroom, (col, under));
    }
    skin.mesh()
}
