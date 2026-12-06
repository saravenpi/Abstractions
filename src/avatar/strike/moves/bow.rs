//! The bow drawn as an archer draws it: at the aim the chest turns side-on, the left shoulder toward
//! the target, while the bow arm and the arrow stay along the look. As the draw grows the left hand
//! pushes the bow out and the right hand pulls the string from the bow back to the anchor under the
//! cheek; when the string is loosed the right hand flicks back and out past the anchor and settles.
//!
//! The keys are in the frame of the look, +X right, +Y up, -Z toward the target, and the side-on
//! turn brings them into the frame of the turned torso.

use bevy::prelude::*;

use super::beats::smooth;
use super::ranged::Ranged;
use super::tune::{LOOSE, SIDE_ON};

/// The right hand on the string then the left hand on the bow, at the hip then at the aim, with
/// the string at rest: the right hand a brace height behind the bow, on the line of the arrow.
const REST: [[Vec3; 2]; 2] = [
    [Vec3::new(0.0, 0.1, -0.34), Vec3::new(-0.08, 0.14, -0.4)],
    [Vec3::new(0.06, 0.4, -0.26), Vec3::new(0.06, 0.4, -0.36)],
];

/// The right hand then the left hand at the full draw, at the hip then at the aim: at the aim the
/// right hand is at the anchor under the cheek and the bow arm is pushed out along the look.
const DRAWN: [[Vec3; 2]; 2] = [
    [Vec3::new(0.14, 0.16, -0.1), Vec3::new(-0.08, 0.14, -0.4)],
    [Vec3::new(0.06, 0.4, -0.06), Vec3::new(0.06, 0.4, -0.52)],
];

/// Where the right hand flicks to from the anchor when the string is loosed: back and out, in
/// metres, in the frame of the look.
const SNAP: Vec3 = Vec3::new(0.08, 0.02, 0.1);

/// Returns how far the chest turns right to stand side-on to the target with the bow raised `aim`
/// of the way from the hip, in radians: square at the hip, [`SIDE_ON`] at the full aim.
pub fn side_on(aim: f32) -> f32 {
    SIDE_ON * smooth(aim)
}

/// Returns where the right hand on the string and the left hand on the bow are for `ranged`, before
/// the look turns them, in the frame of the torso turned side-on: between the hip and the aim,
/// between the string at rest and the full draw, and flicked out past the anchor while the kick of
/// a loosed arrow lasts.
pub fn strung(ranged: &Ranged) -> [Vec3; 2] {
    let (k, drawn) = (smooth(ranged.aim), smooth(ranged.draw));
    let pair = |at: usize| {
        [
            REST[at][0].lerp(DRAWN[at][0], drawn),
            REST[at][1].lerp(DRAWN[at][1], drawn),
        ]
    };
    let [hip, aimed] = [pair(0), pair(1)];
    let anchor = DRAWN[0][0].lerp(DRAWN[1][0], k) + SNAP;
    let right = hip[0]
        .lerp(aimed[0], k)
        .lerp(anchor, smooth(ranged.recoil / LOOSE));
    let turn = Quat::from_rotation_y(side_on(ranged.aim));
    [turn * right, turn * hip[1].lerp(aimed[1], k)]
}
