//! A strand that hangs from the roof of a cave: a tapering root that bows out of its crack and falls
//! plumb, kinking a little, its leaves and tufts of moss along it, or a glow-worm's beaded thread. Its
//! corners swing more the further down they hang, see `caves/flesh.wesl`.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::lathe::{Axis, Part};
use super::skin::{Knot, Paint, Row, Skin};
use super::tune::{KINK, LEAF, LEAF_GAP, STRAND_SIDES, STRAND_STEP, SWING, THREAD_WIDTH};
use crate::universe::hash::Rng;

/// One strand hanging from the roof, in the cave frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strand {
    /// Where it leaves its crack.
    pub top: Vec3,
    /// The level unit way it bows out.
    pub out: Vec3,
    /// Metres it bows out before it falls plumb.
    pub reach: f32,
    /// Metres it falls.
    pub len: f32,
    /// Its radius at the crack, in metres.
    pub width: f32,
    /// The phase of its sway and of its kinks, 0 to 1.
    pub phase: f32,
}

impl Strand {
    /// Returns its point a share `t` of the way down: out along a bow that turns plumb at its tip,
    /// always lower the further down, kinking to the side.
    pub fn at(&self, t: f32) -> Vec3 {
        let side = Vec3::Y.cross(self.out);
        let kink = (TAU * (2.5 * t + self.phase)).sin() * KINK * self.len * t;
        let bow = self.reach * t * (2.0 - t);
        self.top + self.out * bow + side * kink - Vec3::Y * (self.len * t)
    }

    /// Returns the ring of knots round it a share `t` of the way down, tapering, pushed up into the rock
    /// by its width when `buried`.
    pub fn ring(&self, t: f32, buried: bool) -> Vec<Knot> {
        let ahead = self.at((t + 0.02).min(1.0)) - self.at((t - 0.02).max(0.0));
        let axis = Axis::along(self.at(t), ahead.normalize_or(Vec3::NEG_Y), self.out);
        let (r, lift) = (
            self.width * (1.0 - 0.75 * t),
            [0.0, -self.width][usize::from(buried)],
        );
        (0..=STRAND_SIDES)
            .map(|s| {
                let share = s as f32 / STRAND_SIDES as f32;
                Knot {
                    at: axis.at(share, r, lift),
                    uv: Vec2::new(share, t * self.len),
                    swing: self.swing(t),
                }
            })
            .collect()
    }

    /// Returns how far its point a share `t` of the way down swings, in metres.
    pub fn swing(&self, t: f32) -> f32 {
        SWING * self.len * t.powf(1.5)
    }
}

/// Adds the tube of `strand` to `skin` in `paint`, tapering from its crack to a closed tip, a ring every
/// [`STRAND_STEP`] metres and no fewer than `least`, and returns how many rings it took.
pub fn tube(skin: &mut Skin, strand: &Strand, paint: Paint, least: usize) -> usize {
    let (step, _, most) = STRAND_STEP;
    let rings = ((strand.len / step) as usize).clamp(least, most);
    let rows: Vec<Row> = (0..=rings)
        .map(|k| Row {
            knots: strand.ring(k as f32 / rings as f32, k == 0),
            paint,
        })
        .collect();
    skin.sheet(&rows, true);
    let tip = strand.at(1.0) - Vec3::Y * strand.width;
    let hub = Knot {
        at: tip,
        uv: Vec2::new(0.5, strand.len),
        swing: strand.swing(1.0),
    };
    skin.fan(STRAND_SIDES + 1, hub, paint);
    rings
}

/// Adds one drooping leaf to `skin` in `paint` at the point a share `t` down `strand`, `turn` the
/// level way it points in turns and `size` its length in metres.
fn leaf(skin: &mut Skin, strand: &Strand, (t, turn, size): (f32, f32, f32), paint: Paint) {
    let way = Vec2::from_angle(turn * TAU);
    let out = (Vec3::new(way.x, 0.0, way.y) * 0.7 - Vec3::Y * 0.7).normalize();
    let side = out.cross(Vec3::Y).normalize_or(Vec3::X);
    let fold = side.cross(out);
    let (base, swing) = (strand.at(t), strand.swing(t));
    let mid = |x: f32| base + out * (size * x) - Vec3::Y * (size * 0.25 * x * x);
    let rows: Vec<Row> = [0.0, 0.35, 0.7]
        .map(|x: f32| {
            let half = size * LEAF.2 * 0.5 * (0.3 + 0.7 * (x * 2.6).sin());
            let knots = [-1.0, 0.0, 1.0].map(|s: f32| Knot {
                at: mid(x) + side * (half * s) - fold * (half * 0.3 * s.abs()),
                uv: Vec2::new(0.5 + 0.5 * s, size * x),
                swing: swing * (1.0 + x),
            });
            Row {
                knots: knots.to_vec(),
                paint,
            }
        })
        .into();
    skin.sheet(&rows, false);
    let uv = Vec2::new(0.5, size);
    let tip = Knot {
        at: mid(1.0),
        uv,
        swing: swing * 2.0,
    };
    skin.fan(3, tip, paint);
}

/// Adds the leaves and tufts of moss along `strand` to `skin`, drawn from `rng`, each in one of
/// `tones`: a leaf, or a tuft of two to four small ones, every [`LEAF_GAP`] metres or so.
pub fn leaves(skin: &mut Skin, strand: &Strand, rng: &mut Rng, tones: [[f32; 3]; 2]) {
    let mut unit = || rng.unit() as f32;
    let mut down = LEAF_GAP.0 * unit();
    while down < strand.len * 0.95 {
        let tone = tones[usize::from(unit() < 0.5)];
        let paint = Paint {
            tone,
            part: Part::Leaf,
            phase: strand.phase,
        };
        let tuft = unit() < 0.4;
        let count = if tuft { 2 + (unit() * 3.0) as usize } else { 1 };
        let turn = unit();
        for k in 0..count {
            let size = (LEAF.0 + (LEAF.1 - LEAF.0) * unit()) * if tuft { 0.5 } else { 1.0 };
            let spot = (down / strand.len, turn + k as f32 / count as f32, size);
            leaf(skin, strand, spot, paint);
        }
        down += LEAF_GAP.0 + (LEAF_GAP.1 - LEAF_GAP.0) * unit();
    }
}

/// Adds a glow-worm thread to `skin` hanging plumb from `top` for `len` metres, swaying in `phase`:
/// a slim tube the shader beads with droplets, its larva glowing where it meets the roof.
pub fn thread(skin: &mut Skin, top: Vec3, len: f32, phase: f32) {
    let strand = Strand {
        top,
        out: Vec3::X,
        reach: 0.0,
        len,
        width: THREAD_WIDTH,
        phase,
    };
    let paint = Paint {
        tone: [0.75, 0.8, 0.78],
        part: Part::Thread,
        phase,
    };
    tube(skin, &strand, paint, 3);
}
