//! 3D icon heads of the long and two-handed tool figures, the greatsword, the glaive and the maul,
//! and of the pickaxe.

use bevy::prelude::*;

use crate::craft::build::Figure;
use crate::craft::gun::mesh::{Tri, push_box, push_prism};

/// Appends to `out` the head of a long `figure` on a shaft ending at `b`, in `head` colour: a guard
/// and a broad blade, a slim swept blade, a wide block, or a pick tapering to a point on each side
/// of the shaft. Other figures add nothing.
pub(super) fn long_head(out: &mut Vec<Tri>, figure: Figure, b: Vec3, head: [f32; 3]) {
    match figure {
        Figure::Greatsword => {
            push_box(out, b - Vec3::splat(0.03), b + Vec3::splat(0.03), head);
            push_prism(
                out,
                b,
                b + Vec3::new(0.22, 0.19, 0.0),
                (0.075, 0.01),
                4,
                head,
            );
        }
        Figure::Glaive => {
            push_prism(
                out,
                b,
                b + Vec3::new(0.17, 0.08, 0.0),
                (0.07, 0.006),
                4,
                head,
            );
        }
        Figure::Maul => {
            let half = Vec3::new(0.13, 0.09, 0.09);
            push_box(out, b - half, b + half, head);
        }
        Figure::Pickaxe => pick_head(out, b, head),
        _ => {}
    }
}

/// Appends to `out` the head of a pickaxe on a shaft ending at `b`, in `head` colour: a point
/// tapering out on each side of the shaft.
fn pick_head(out: &mut Vec<Tri>, b: Vec3, head: [f32; 3]) {
    let across = Vec3::new(-0.13, 0.15, 0.0);
    push_prism(out, b, b + across, (0.04, 0.004), 4, head);
    push_prism(out, b, b - across, (0.04, 0.004), 4, head);
}
