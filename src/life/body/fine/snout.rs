//! What a muzzle shows: lips that run from one cheek under the nose to the other, the upper teeth of
//! a hunter, and nostrils.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec2, Vec3};

use super::Look;
use super::coat::Coat;
use super::forms::round;
use super::math::shade;
use super::pipe::pipe;
use super::sheet::Skin;
use super::skull::Skull;
use super::teeth::Row;

/// Linear RGB colour of the inside of a nostril.
const NOSTRIL: [f32; 3] = [0.03, 0.02, 0.02];

/// Radians under the side of a muzzle at which the lips run.
const MOUTH: f32 = 0.5;

/// Shares of the length of a skull along which the lips run back from the muzzle.
const CHEEK: [f32; 5] = [0.08, 0.15, 0.24, 0.33, 0.42];

/// Adds the lips of `skull` to `skin`: a dark fold from the right cheek, under the nose and back to
/// the left cheek, thin at both ends.
pub fn lips(skull: &Skull, look: &Look, coat: &Coat, skin: &mut Skin) {
    let right = CHEEK.iter().rev().map(|&t| skull.at(t, -MOUTH));
    let front = (0..=6).map(|k| skull.at(0.05, -MOUTH - k as f32 * (PI - 2.0 * MOUTH) / 6.0));
    let left = CHEEK.iter().map(|&t| skull.at(t, MOUTH - PI));
    let path: Vec<Vec3> = right.chain(front).chain(left).collect();
    let thick = 0.06 * skull.half.y;
    let wide = |u: f32| Vec2::splat(thick * (PI * u).sin().max(0.0).sqrt());
    let first = skin.tube(&pipe(&path, Vec3::Y, 6, wide), look.tile);
    skin.paint(first, |p, n| shade(coat.tone(p, n), 0.3));
}

/// Adds the upper teeth of `skull` to `skin`: five on each side of the snout, the second a long fang,
/// pointing down and hooked back, each rooted inside the skull so its open root never shows.
pub fn fangs(skull: &Skull, look: &Look, skin: &mut Skin) {
    let row = Row {
        axis: Vec3::NEG_Y,
        hook: Vec3::Z,
        thick: 0.07 * skull.half.x,
        tile: look.tile,
    };
    let spots = [-1.0, 1.0 - PI].into_iter().flat_map(|turn: f32| {
        (0..5).map(move |i| {
            let root = skull.at(0.07 + 0.075 * i as f32, turn) + Vec3::Y * 0.12 * skull.half.y;
            (root, skull.half.y * if i == 1 { 0.72 } else { 0.32 })
        })
    });
    row.set(skin, spots);
}

/// Adds the two nostrils of `skull` to `skin`: dark hollows on top of the tip of the muzzle.
pub fn nostrils(skull: &Skull, look: &Look, skin: &mut Skin) {
    let size = Vec3::new(0.07, 0.05, 0.09) * skull.half.y;
    let mut hole = Skin::default();
    let first = hole.tube(&round(size, 8, 2.0), look.tile);
    hole.paint(first, |_, _| NOSTRIL);
    for turn in [0.9, PI - 0.9] {
        skin.join(&hole, (skull.at(0.05, turn), Quat::IDENTITY));
    }
}
