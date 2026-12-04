//! Model tests of the weapon catalogue: every hand weapon of every tier reads as its figure, stays
//! within its triangle budget and ends its drawn tip at its reach.

use super::drawn::{figure, model};
use crate::craft::arms::tune::{HAND_TRIANGLES, REACH_TOLERANCE};
use crate::craft::arms::{FORMS, Tier};
use crate::craft::build::{Build, Figure};

/// Returns every catalogue hand weapon with a head of each tier.
fn builds() -> Vec<(Build, Figure)> {
    let mut out = Vec::new();
    for form in &FORMS {
        for tier in Tier::ALL {
            let build = form.build(tier.sample()).expect("the form builds");
            out.push((build, form.figure));
        }
    }
    out
}

/// Every hand weapon reads as its figure and its drawn tip ends at its reach. The head of a pickaxe
/// lies across the shaft, so its top stays a little under the reach.
#[test]
fn weapons_read_as_their_figure_and_reach_their_tip() {
    for (build, expected) in builds() {
        assert_eq!(figure(&build), expected);
        let drawn = model(&build, 0.0);
        let top = drawn.iter().flat_map(|tri| tri.v).map(|v| v.y);
        let top = top.fold(f32::MIN, f32::max);
        let reach = build.reach();
        let fits = match expected {
            Figure::Pickaxe => top > 0.9 * reach && top < reach + REACH_TOLERANCE,
            _ => (top - reach).abs() < REACH_TOLERANCE,
        };
        assert!(fits, "{expected:?}: tip {top} against reach {reach}");
    }
}

/// Every hand weapon stays within its triangle budget.
#[test]
fn weapons_stay_within_budget() {
    for (build, expected) in builds() {
        let total = model(&build, 0.0).len();
        assert!(
            total > 12 && total <= HAND_TRIANGLES,
            "{expected:?}: {total} triangles"
        );
    }
}
