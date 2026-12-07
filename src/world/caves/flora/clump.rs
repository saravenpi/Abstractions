//! The roots that hang from the roof of a cave: from each crack a clump of a few strands of every
//! length, bowing out and falling, leaves and moss along them, a knot of bark where they leave the rock;
//! and in the bioluminescent grotto the beaded threads of the glow-worms around them.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::grow::Growth;
use super::lathe::{Axis, Part};
use super::skin::{Knot, Paint, Row, Skin};
use super::strand::{Strand, leaves, thread, tube};
use super::tune::{BARK, REACH, STRAND_STEP, STRAND_WIDTH, STRANDS, THREADS};
use crate::universe::hash::Rng;

/// Metres around its crack the glow-worms of a clump hang their threads within.
const WORM_SPREAD: f32 = 0.3;

/// Returns the strands of a clump hanging from `top` for at most `len` metres, drawn from `rng`: a few,
/// spread round the crack, each of its own length, bow and width.
pub fn strands(top: Vec3, len: f32, rng: &mut Rng) -> Vec<Strand> {
    let (least, most, short) = STRANDS;
    let count = least + rng.below(most - least + 1);
    let mut unit = || rng.unit() as f32;
    (0..count)
        .map(|k| {
            let way = Vec2::from_angle(TAU * (k as f32 + 0.6 * unit()) / count as f32);
            let long = len * (short + (1.0 - short) * unit());
            Strand {
                top,
                out: Vec3::new(way.x, 0.0, way.y),
                reach: long * (REACH.0 + (REACH.1 - REACH.0) * unit()),
                len: long,
                width: STRAND_WIDTH.0 + (STRAND_WIDTH.1 - STRAND_WIDTH.0) * unit(),
                phase: unit(),
            }
        })
        .collect()
}

/// Adds the knot of bark at the crack `top` to `skin` in `paint`, `size` metres wide: a bulb that
/// starts in the rock and rounds off under it.
fn knot(skin: &mut Skin, top: Vec3, size: f32, paint: Paint) {
    let axis = Axis::along(top, Vec3::NEG_Y, Vec3::X);
    let rows: Vec<Row> = (0..5)
        .map(|k| {
            let t = k as f32 / 5.0;
            let r = size * (1.0 - t * t).sqrt();
            let knots = (0..=8).map(|s| {
                let share = s as f32 / 8.0;
                let at = axis.at(share, r, size * (1.1 * t - 0.3));
                Knot {
                    at,
                    uv: Vec2::new(share, t * size),
                    swing: 0.0,
                }
            });
            Row {
                knots: knots.collect(),
                paint,
            }
        })
        .collect();
    skin.sheet(&rows, true);
    let hub = Knot {
        at: axis.at(0.0, 0.0, size * 0.8),
        uv: Vec2::new(0.5, size),
        swing: 0.0,
    };
    skin.fan(9, hub, paint);
}

/// Adds the threads of the glow-worms around the crack `top` to `skin`, drawn from `rng`, each from the
/// roof a little over the crack so that it starts in the rock.
fn worms(skin: &mut Skin, top: Vec3, rng: &mut Rng) {
    let (least, most, short, long) = THREADS;
    let count = least + rng.below(most - least + 1);
    for _ in 0..count {
        let spot = Vec2::from_angle(TAU * rng.unit() as f32) * (WORM_SPREAD * rng.unit() as f32);
        let from = top + Vec3::new(spot.x, 0.05, spot.y);
        let len = short + (long - short) * rng.unit() as f32;
        thread(skin, from, len, rng.unit() as f32);
    }
}

/// Adds the clump of roots hanging from `top` for `len` metres to `skin`, drawn from `seed`, its leaves in
/// `tones`, with glow-worm threads around it when `glowing`.
pub fn clump(
    skin: &mut Skin,
    (top, len, seed): (Vec3, f32, u64),
    tones: [[f32; 3]; 2],
    glowing: bool,
) {
    let mut rng = Rng::new(seed);
    let bark = [0, 1, 2].map(|i| BARK[i] * (0.85 + 0.6 * tones[0][i]));
    let grown = strands(top, len, &mut rng);
    let widest = grown.iter().map(|s| s.width).fold(STRAND_WIDTH.0, f32::max);
    for strand in &grown {
        let paint = Paint {
            tone: bark,
            part: Part::Bark,
            phase: strand.phase,
        };
        tube(skin, strand, paint, STRAND_STEP.1);
        leaves(skin, strand, &mut rng, tones);
    }
    knot(
        skin,
        top,
        widest * 2.5,
        Paint {
            tone: bark,
            part: Part::Bark,
            phase: 0.0,
        },
    );
    if glowing {
        worms(skin, top, &mut rng);
    }
}

/// Returns the mesh of every clump of roots of `grown`, their leaves in the two linear `tones`, the
/// second for a vine that takes it, with glow-worms when `glowing`.
pub fn hanging_mesh(grown: &[Growth], tones: [[f32; 3]; 2], glowing: bool) -> Mesh {
    let mut skin = Skin::around(Vec3::ZERO);
    for growth in grown {
        if let Growth::Vine {
            top,
            len,
            seed,
            second,
        } = *growth
        {
            let pair = if second { [tones[1], tones[0]] } else { tones };
            clump(&mut skin, (top, len, seed), pair, glowing);
        }
    }
    skin.mesh()
}
