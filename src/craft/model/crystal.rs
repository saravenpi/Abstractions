//! How stones grow: crystals out of a bed of rock, lumps and cubes into each other, each placed by
//! a number its place in the stone gives, so a stone is the same every time it is drawn.

use bevy::prelude::*;

use super::lump::hash;
use super::{Fit, Rough, Skin, Tri, Turn, block, lathe, lump, set};

/// The dark rock a crystal grows on.
const BED: Skin = Skin::matte([0.05, 0.048, 0.045]);

/// Returns a unit direction that `n` gives, spread over the upper half when `up`.
fn way(n: u32, up: bool) -> Vec3 {
    let turn = hash(n) * std::f32::consts::TAU;
    let rise = if up {
        0.25 + 0.75 * hash(n + 1)
    } else {
        hash(n + 1) * 2.0 - 1.0
    };
    let flat = (1.0 - rise * rise).max(0.0).sqrt();
    Vec3::new(flat * turn.cos(), rise, flat * turn.sin())
}

/// Appends a bed of rock and `count` crystals growing out of it, each a turned `profile` scaled to
/// its own length and width, with `sides` flat sides.
pub(super) fn grown(
    out: &mut Vec<Tri>,
    skin: Skin,
    (count, sides): (u32, u8),
    profile: &[[f32; 2]],
) {
    lump(
        out,
        [Vec3::new(0.0, -0.1, 0.0), Vec3::new(0.2, 0.09, 0.17)],
        Rough::rock(5),
        BED,
    );
    for i in 0..count {
        let seed = i * 9 + 3;
        let dir = if i == 0 {
            Vec3::new(0.05, 1.0, 0.03)
        } else {
            way(seed, true)
        };
        let (long, wide) = (1.0 - 0.07 * i as f32, 0.75 + 0.5 * hash(seed + 5));
        let scaled: Vec<[f32; 2]> = profile.iter().map(|p| [p[0] * long, p[1] * wide]).collect();
        let foot = Vec3::new(dir.x * 0.1, -0.1, dir.z * 0.08);
        let tone = skin.lit(0.86 + 0.28 * hash(seed + 6));
        lathe(out, [foot, dir], &scaled, Turn::facet(sides), tone);
    }
}

/// Appends `count` lumps of `skin` grown into each other, each cut as `cut` says with its own seed.
pub(super) fn heap(out: &mut Vec<Tri>, skin: Skin, count: u32, cut: Rough) {
    for i in 0..count {
        let seed = i * 13 + 2;
        let off = if i == 0 {
            Vec3::ZERO
        } else {
            way(seed, false) * Vec3::new(0.15, 0.09, 0.13)
        };
        let size = if i == 0 {
            0.19
        } else {
            0.07 + 0.06 * hash(seed + 4)
        };
        let radii = Vec3::new(size, size * (0.7 + 0.25 * hash(seed + 5)), size * 0.9);
        let rough = Rough::cut(cut.seed + i, cut.level, cut.rough, cut.smooth);
        lump(
            out,
            [off, radii],
            rough,
            skin.lit(0.9 + 0.2 * hash(seed + 6)),
        );
    }
}

/// Appends `count` cubes of `skin` grown into each other at odd turns.
pub(super) fn cubes(out: &mut Vec<Tri>, skin: Skin, count: u32) {
    for i in 0..count {
        let seed = i * 17 + 4;
        let half = if i == 0 {
            0.14
        } else {
            0.06 + 0.06 * hash(seed)
        };
        let from = out.len();
        block(
            out,
            [Vec3::splat(-half), Vec3::splat(half)],
            half * 0.06,
            skin.lit(0.88 + 0.24 * hash(seed + 1)),
        );
        let turn = Quat::from_euler(
            EulerRot::YXZ,
            hash(seed + 2) * 1.5,
            hash(seed + 3) * 0.6 - 0.3,
            hash(seed + 4) * 0.5,
        );
        let at = if i == 0 {
            Vec3::ZERO
        } else {
            way(seed + 5, false) * Vec3::new(0.15, 0.1, 0.13)
        };
        set(&mut out[from..], &Fit::turned(turn, at));
    }
}
