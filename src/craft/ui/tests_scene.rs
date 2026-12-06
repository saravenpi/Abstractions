//! Tests of what the open screen shows as plain data: the bars of a tool, the load in words and
//! the count over the grid.

use super::load::carried;
use super::scene::count;
use super::sheet::{Sheet, gauges};
use crate::craft::build::Intent;
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::{BAR_SLOTS, Burden, Pack, SlotEntry};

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
    let (words, _) = carried(&Burden::of(Pack::default().mass(), 9.81));
    assert!(words.starts_with("Carried 0.0 of "), "{words}");
    assert!(!words.contains('-'), "{words}");
}

/// The count over the grid says the slots in use against the room, and says in words why the
/// grid is empty: nothing carried, or all of it on the hotbar.
#[test]
fn the_count_says_why_the_grid_is_empty() {
    let mut carried = Pack::default();
    assert_eq!(count(&carried), "Empty");
    let planks = SlotEntry::Stack {
        stuff: Stuff::Wood(WoodKind::Plank),
        material: WoodKind::Plank.material(),
        count: 4,
    };
    carried.grid[0] = Some(planks);
    assert_eq!(count(&carried), "All on the hotbar");
    carried.grid[BAR_SLOTS] = Some(planks);
    let room = carried.capacity() - BAR_SLOTS;
    assert_eq!(count(&carried), format!("1 / {room}"));
}
