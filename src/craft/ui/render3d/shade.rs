//! The light of the thumbnails: a key light, a fill light and the sky, and the shine of each
//! finish. Colours are linear until the last step.

use bevy::prelude::*;

use crate::craft::model::Finish;

/// The direction to the key light, up and to the right of the viewer.
const KEY: Vec3 = Vec3::new(0.45, 0.72, 0.52);

/// The direction to the fill light, low and to the left.
const FILL: Vec3 = Vec3::new(-0.62, 0.18, 0.5);

/// Returns the white shine of a surface of `finish` whose normal `n` faces the viewer along +Z,
/// and the share of its own colour that shines with it.
fn shine(finish: Finish, n: Vec3) -> (f32, f32) {
    let half = (KEY.normalize() + Vec3::Z).normalize();
    let lobe = n.dot(half).max(0.0);
    let rim = (1.0 - n.z.max(0.0)).powi(3);
    match finish {
        Finish::Matte => (0.04 * lobe.powi(8), 0.0),
        Finish::Metal => (
            0.3 * lobe.powi(48),
            0.85 * lobe.powi(14) + 0.22 * (n.y * 0.5 + 0.5),
        ),
        Finish::Gem => (0.55 * lobe.powi(40) + 0.22 * rim, 0.25 * lobe.powi(6)),
    }
}

/// Returns the linear colour of a surface of `color` and `finish` whose normal is `n`, the viewer
/// along +Z.
pub(super) fn lit(color: [f32; 3], finish: Finish, n: Vec3) -> Vec3 {
    let key = n.dot(KEY.normalize()).max(0.0);
    let fill = n.dot(FILL.normalize()).max(0.0);
    let sky = 0.2 + 0.1 * n.y;
    let dull = if finish == Finish::Metal { 0.7 } else { 1.0 };
    let form = 0.86 + 0.14 * n.z.max(0.0);
    let (white, own) = shine(finish, n);
    let base = Vec3::from_array(color);
    base * ((key * 0.86 + fill * 0.2 + sky) * dull * form + own) + Vec3::splat(white)
}

/// Returns the sRGB byte of the linear value `c`.
pub(super) fn byte(c: f32) -> u8 {
    (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8
}
