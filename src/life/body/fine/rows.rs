//! Rows and folds: the relief of a hide that is large enough to be geometry. Scales lie in rows that
//! overlap toward the end of the part, each standing out at its free edge over a dark gap; a shell has
//! growth ridges of the same build; bare skin folds at the joints and all along a neck.

use bevy::math::Vec3;

use super::coat::Cover;
use super::math::shade;
use super::pipe::heart;
use super::sheet::Skin;
use super::tune::{FOLD_DEEP, FOLD_TONE, FOLD_WIDE, ROW_STEP, ROW_TONES, SCALE_LIP, SHELL_LIP};
use crate::life::body::{Part, PartKind, ShapeKind};

/// Returns `ring` made `scale` times as wide about its middle.
fn swell(ring: &[Vec3], scale: f32) -> Vec<Vec3> {
    let heart = heart(ring);
    ring.iter().map(|p| heart + (*p - heart) * scale).collect()
}

/// Returns the ring the share `t` of the way from `a` to `b`.
fn between(a: &[Vec3], b: &[Vec3], t: f32) -> Vec<Vec3> {
    a.iter().zip(b).map(|(p, q)| p.lerp(*q, t)).collect()
}

/// Returns true when `ring` is an outline and not the single point that closes an end.
fn open(ring: &[Vec3]) -> bool {
    let heart = heart(ring);
    ring.iter().any(|p| p.distance(heart) > 1e-5)
}

/// Returns true when the bare skin of `part` folds at ring `k` of its rings, the last one `last`: at
/// every other ring of a neck, and near both joints of a limb or a tail.
fn folds(part: &Part, k: usize, last: usize) -> bool {
    match (part.shape, part.kind) {
        (ShapeKind::Taper, PartKind::Neck) => k.is_multiple_of(2),
        (ShapeKind::Taper, PartKind::Thigh | PartKind::Shin | PartKind::Tail) => {
            k == 4 || k + 4 == last
        }
        _ => false,
    }
}

/// Returns how far the rows of `cover` stand out, as a share of the radius: nothing for a covering
/// that has no rows.
fn lip(cover: Cover) -> f32 {
    match cover {
        Cover::Scales => SCALE_LIP,
        Cover::Shell => SHELL_LIP,
        _ => 0.0,
    }
}

/// Returns `rings` of `part` with the relief of `cover` built in, and the brightness of each ring: a
/// wide bright ring and a narrow dark one for each row of scales or ridge of a shell, three rings for
/// each fold of bare skin. A membrane, a spike and the closed ends stay as they are.
pub fn rows(rings: Vec<Vec<Vec3>>, cover: Cover, part: &Part) -> (Vec<Vec<Vec3>>, Vec<f32>) {
    let last = rings.len().saturating_sub(1);
    let solid = !matches!(part.shape, ShapeKind::Fan | ShapeKind::Spike);
    let mut out = (Vec::with_capacity(3 * rings.len()), Vec::new());
    let mut push = |ring: Vec<Vec3>, tone: f32| {
        out.0.push(ring);
        out.1.push(tone);
    };
    for (k, ring) in rings.iter().enumerate() {
        let inner =
            solid && k > 0 && k < last && rings[k - 1..=k + 1].iter().all(|r| open(r.as_slice()));
        let (edge, next) = (lip(cover), &rings[(k + 1).min(last)]);
        if inner && edge > 0.0 {
            push(swell(ring, 1.0 + edge), ROW_TONES.0);
            let under = between(ring, next, ROW_STEP);
            push(swell(&under, 1.0 - 0.5 * edge), ROW_TONES.1);
        } else if inner && cover == Cover::Skin && folds(part, k, last) {
            push(between(ring, &rings[k - 1], FOLD_WIDE), 1.0);
            push(swell(ring, 1.0 - FOLD_DEEP), FOLD_TONE);
            push(between(ring, next, FOLD_WIDE), 1.0);
        } else {
            push(ring.clone(), 1.0);
        }
    }
    out
}

/// Makes every ring of `skin`, a single tube, as bright as its number of `tones` says.
pub fn tint(skin: &mut Skin, tones: &[f32]) {
    let columns = (skin.colours.len() / tones.len().max(1)).max(1);
    for (row, tone) in skin.colours.chunks_mut(columns).zip(tones) {
        for colour in row {
            *colour = shade(*colour, *tone);
        }
    }
}
