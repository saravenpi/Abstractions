//! The rounded corners of the minimap cut no mark: a mark pinned in a corner, the farthest any
//! mark goes, lies whole inside the rounded square at the smallest and the largest size.

use std::f32::consts::TAU;

use bevy::math::Vec2;

use crate::menus::hud::minimap::view::pin;
use crate::menus::hud::minimap::widget::{LIMITS, MARK};
use crate::ui::{inside_rounded, theme};

/// Every point of the round of a mark pinned toward each corner lies inside the rounded square,
/// the round being as wide as the widest mark.
#[test]
fn a_mark_in_a_corner_stays_inside_the_rounded_square() {
    for side in [LIMITS.0, LIMITS.1] {
        let size = Vec2::splat(side);
        for far in [
            Vec2::new(5.0, 5.0),
            Vec2::new(-5.0, 5.0),
            Vec2::new(5.0, -5.0),
            Vec2::new(-5.0, -5.0),
        ] {
            let (at, pinned) = pin(far);
            assert!(pinned);
            let centre = (Vec2::new(at.x, -at.y) * 0.5 + 0.5) * side;
            for k in 0..16 {
                let edge = centre + Vec2::from_angle(TAU * k as f32 / 16.0) * MARK * 0.5;
                let inside = inside_rounded(edge, size, theme::RADIUS_M);
                assert_eq!(inside, 1.0, "side {side}: a mark at {at} is cut at {edge}");
            }
        }
    }
}
