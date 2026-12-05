//! What a skull carries besides its teeth: ears on the cranium behind the eyes, and nostrils at the
//! tip of the muzzle.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec2, Vec3};

use super::Look;
use super::face::Mask;
use super::forms::round;
use super::math::shade;
use super::pipe::{Bow, pipe};
use super::sheet::Skin;
use super::skull::Skull;
use super::tune::{
    EAR_AT, EAR_CURL, EAR_LIFT, EAR_ROOT, EAR_TONE, EAR_WIDE, NOSTRIL, NOSTRIL_AT, NOSTRIL_TURN,
};
use crate::life::body::head::Nose;

/// Linear RGB colour of the inside of a nostril.
const HOLE: [f32; 3] = [0.03, 0.02, 0.02];

/// Adds the ears of `skull` to `skin`, whose hide detail repeats every `tile` metres, in the colours
/// of `mask`: a leaf on each side of the cranium behind the eye, turned up and curled back, rooted
/// inside the skull so its open root never shows. A kin without ears gets none.
pub fn ears(skull: &Skull, mask: &Mask, (skin, tile): (&mut Skin, f32)) {
    let shape = skull.face.shape;
    let long = 2.0 * shape.ear * skull.half.y;
    if long <= 0.0 {
        return;
    }
    let t = (skull.face.muzzle + EAR_AT.0).min(EAR_AT.1);
    for turn in [shape.splay, PI - shape.splay] {
        let root = skull.at(t, turn);
        let out = (root - skull.upper(t).0).normalize_or(Vec3::Y);
        let axis = (out + Vec3::Y * EAR_LIFT).normalize_or(Vec3::Y);
        let bow = Bow {
            from: root - axis * EAR_ROOT * long,
            axis,
            bend: Vec3::Z.reject_from(axis).normalize_or(Vec3::Z),
            length: (1.0 + EAR_ROOT) * long,
            curl: EAR_CURL,
        };
        let wide =
            |u: f32| Vec2::new(1.0, EAR_WIDE.1) * EAR_WIDE.0 * long * (1.0 - u).max(0.0).powf(0.6);
        let first = skin.tube(&pipe(&bow.path(3), Vec3::Z, 6, wide), tile);
        skin.paint(first, |p, n| shade(mask.tone(p, n), EAR_TONE));
    }
}

/// Adds the two nostrils of `skull` to `skin`: dark hollows at the sides of a nose pad, or on top of
/// the tip of a bare muzzle.
pub fn nostrils(skull: &Skull, look: &Look, skin: &mut Skin) {
    let face = skull.face;
    let size = Vec3::from_array(NOSTRIL) * face.tip[1] * skull.half.y;
    let turn = match face.shape.nose {
        Nose::Pad => NOSTRIL_TURN.0,
        _ => NOSTRIL_TURN.1,
    };
    let mut hole = Skin::default();
    let first = hole.tube(&round(size, 8, 2.0), look.tile);
    hole.paint(first, |_, _| HOLE);
    hole.mark(first, |_, _| true);
    for turn in [turn, PI - turn] {
        skin.join(&hole, (skull.at(NOSTRIL_AT, turn), Quat::IDENTITY));
    }
}
