//! Tests of what the open screen shows as plain data: the bars of a tool, the load in words and
//! the row the cursor of the pack lights.

use super::bench::{Bench, Pane};
use super::scene::{Ground, Scene, scene, status};
use super::sheet::{Sheet, gauges};
use crate::craft::build::Intent;
use crate::craft::pack::{Burden, Pack};
use crate::craft::stage::{earth, pack};

/// Returns what the screen shows of `carried` on Earth for `bench`.
fn shown(bench: &Bench, carried: &Pack) -> Scene {
    let ground = Ground {
        place: earth(),
        life: None,
        burden: Burden::of(carried.mass(), 9.81),
    };
    scene(bench, carried, &ground)
}

/// The bars of a tool read its reach, mass, depth and swing against their full scale, with the
/// word for what its head does.
#[test]
fn the_bars_read_the_numbers() {
    let numbers = Sheet {
        mass: 1.5,
        reach: 0.8,
        speed: 10.0,
        depth: 1.0,
        life: Some(100.0),
    };
    let bars = gauges(&numbers, Intent::Cut);
    let labels: Vec<&str> = bars.iter().map(|g| g.label).collect();
    assert_eq!(labels, ["Reach", "Mass", "Edge", "Swing"]);
    assert!(
        bars.iter().all(|g| (g.share - 0.5).abs() < 1e-6),
        "{bars:?}"
    );
    assert_eq!(bars[0].value, "0.80 m");
    assert_eq!(bars[2].value, "50%");
    assert_eq!(gauges(&numbers, Intent::Crush)[2].label, "Impact");
}

/// The load of an empty pack reads zero, never a negative zero.
#[test]
fn an_empty_pack_weighs_zero_without_a_sign() {
    let words = status(&Burden::of(Pack::default().mass(), 9.81));
    assert!(words.starts_with("0.0 of "), "{words}");
    assert!(!words.contains('-'), "{words}");
}

/// In the pack pane the cursor row alone is lit; on Craft and on the guide no row is.
#[test]
fn the_pack_pane_lights_its_cursor() {
    let carried = pack();
    let lit = |pane: Pane| {
        let bench = Bench {
            pane,
            cursor: 2,
            ..Bench::default()
        };
        let rows = shown(&bench, &carried).rows;
        let lit = (0..rows.len()).filter(|at| rows[*at].lit);
        lit.collect::<Vec<usize>>()
    };
    assert_eq!(lit(Pane::Pack), [2]);
    assert!(lit(Pane::Craft).is_empty() && lit(Pane::Recipes).is_empty());
}
