//! The recurve bow, standing along Y: a carved riser with a leather grip and a brass rest, two
//! flat limbs that bend back toward the archer and curl forward at their tips, accent nocks and a
//! string with its serving behind the grip. The limbs, the string and the arrow are built for a
//! draw: the limbs bend, the string comes back to a point and the arrow comes back with it.

use bevy::prelude::*;

use super::super::{Bore, Cut, Fit, Ink, Part, Skin, Tri, Turn, block, lathe, lay, tube};
use super::{ACCENT, ASH, BRASS, IRON, PLATE, WOOD, side};

/// The leather of the grip.
const LEATHER: Ink = Ink::Fixed(Skin::matte([0.07, 0.04, 0.025]));

/// The riser seen from the side, its back toward the target.
const RISER: &[[f32; 2]] = &[
    [-0.03, -0.11],
    [-0.038, -0.05],
    [-0.03, -0.02],
    [-0.03, 0.02],
    [-0.04, 0.03],
    [-0.038, 0.06],
    [-0.028, 0.11],
    [-0.005, 0.115],
    [0.008, 0.06],
    [0.016, 0.02],
    [0.012, -0.03],
    [0.004, -0.07],
    [-0.008, -0.115],
];

/// The wrap of the grip seen from the side.
const WRAP: &[[f32; 2]] = &[
    [-0.031, -0.024],
    [-0.031, 0.02],
    [0.017, 0.02],
    [0.013, -0.03],
];

/// One limb at rest, from the riser to its tip: height, then how far back.
const LIMB: [[f32; 2]; 7] = [
    [0.10, -0.012],
    [0.19, 0.03],
    [0.28, 0.085],
    [0.36, 0.125],
    [0.42, 0.13],
    [0.46, 0.11],
    [0.475, 0.09],
];

/// The widths of a limb, from the riser to its tip.
const WIDE: &[f32] = &[0.024, 0.013];

/// The section of a limb: a flat strap as wide as the bow is thick.
const STRAP: Bore = Bore::round(8).strap(0.3, [1.0, 0.0, 0.0]);

/// How far back the string comes at a full draw, in metres.
const PULL: f32 = 0.4;

/// How high over the middle of the grip the arrow lies, on the rest.
const REST: f32 = 0.042;

/// How long an arrow is, in metres.
const ARROW: f32 = 0.74;

/// The feathers of an arrow.
const FEATHER: Skin = Skin::matte([0.78, 0.12, 0.08]);

/// The riser, its grip, its rest and the two pins of its limbs.
#[rustfmt::skip]
pub(super) const BOW: &[Part] = &[
    Part::Slab(side(0.0), RISER, Cut::plate(0.04, 0.012), WOOD),
    Part::Slab(side(0.0), WRAP, Cut::plate(0.044, 0.012), LEATHER),
    Part::Block([-0.026, 0.03, -0.039], [0.0, 0.038, -0.016], 0.001, BRASS),
    Part::Lathe([[0.0, 0.085, -0.03], [0.0, 0.0, -1.0]], &[[0.0, 0.007], [0.004, 0.006]], Turn::round(8), BRASS),
    Part::Lathe([[0.0, -0.085, -0.03], [0.0, 0.0, -1.0]], &[[0.0, 0.007], [0.004, 0.006]], Turn::round(8), BRASS),
];

/// Returns the line of the limb on the side `sign` of the grip, bent by `draw` of a full draw: its
/// tip comes back and in.
fn limb(sign: f32, draw: f32) -> Vec<Vec3> {
    let bent = |(at, [high, back]): (usize, &[f32; 2])| {
        let far = (at as f32 / 6.0).powi(2) * draw;
        Vec3::new(0.0, sign * high * (1.0 - 0.1 * far), back + 0.07 * far)
    };
    LIMB.iter().enumerate().map(bent).collect()
}

/// Appends an arrow whose nock is at `nock`, flying along -Z: a shaft, a flint head and three
/// feathers.
fn arrow(out: &mut Vec<Tri>, nock: Vec3) {
    let tip = nock - Vec3::Z * ARROW;
    tube(out, &[nock, tip], &[0.0042], Bore::round(6), ASH.skin(&[]));
    let head = [[0.0, 0.0045], [0.012, 0.011], [0.055, 0.0]];
    lathe(
        out,
        [tip, Vec3::NEG_Z],
        &head,
        Turn::facet(4),
        IRON.skin(&[]),
    );
    for turn in [0.0, 2.094, 4.189] {
        let from = out.len();
        let vane = [
            Vec3::new(-0.0007, 0.004, -0.1),
            Vec3::new(0.0007, 0.02, -0.025),
        ];
        block(out, vane, 0.0, FEATHER);
        super::super::set(
            &mut out[from..],
            &Fit::turned(Quat::from_rotation_z(turn), nock),
        );
    }
}

/// Appends the limb along `line`, the cap of its tip and the half of the string from that tip to
/// `nock`.
fn strung(out: &mut Vec<Tri>, line: &[Vec3], nock: Vec3) {
    tube(out, line, WIDE, STRAP, ASH.skin(&[]));
    let tip = line[line.len() - 1];
    let cap = [
        tip - Vec3::new(0.01, 0.012, 0.004),
        tip + Vec3::new(0.01, 0.012, 0.012),
    ];
    block(out, cap, 0.003, ACCENT.skin(&[]));
    tube(
        out,
        &[tip + Vec3::Z * 0.012, nock],
        &[0.0024],
        Bore::round(5),
        PLATE.skin(&[]),
    );
}

/// Returns the triangles of the bow drawn `draw` of a full draw, 0 at rest to 1, with an arrow on
/// its string when `nocked`.
pub fn bow(draw: f32, nocked: bool) -> Vec<Tri> {
    let draw = draw.clamp(0.0, 1.0);
    let mut out = Vec::with_capacity(700);
    lay(&mut out, BOW, &[], &Fit::SAME);
    let lines = [limb(1.0, draw), limb(-1.0, draw)];
    let nock = Vec3::new(0.0, REST, lines[0][6].z + 0.012 + PULL * draw);
    for line in &lines {
        strung(&mut out, line, nock);
    }
    let serving = [nock + Vec3::Y * 0.03, nock - Vec3::Y * 0.03];
    tube(
        &mut out,
        &serving,
        &[0.0034],
        Bore::round(6),
        LEATHER.skin(&[]),
    );
    if nocked {
        arrow(&mut out, nock);
    }
    out
}
