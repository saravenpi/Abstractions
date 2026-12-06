//! Tests of what the largest animal of a planet leaves: enough of each rare mineral for one tool,
//! and a line the toast of a kill reads as good news.

use super::boss_loot::{TROPHY_UNITS, append_cache, said};
use crate::craft::ground::Thing;
use crate::craft::matter::Stuff;

/// The animal leaves five minerals, three units of each: the head of one pickaxe.
#[test]
fn the_cache_holds_a_pickaxe_head_of_each_mineral() {
    let mut shed = Vec::new();
    append_cache(&mut shed, 0);
    let ores = shed.iter().filter_map(|thing| match thing {
        Thing::Heap(stack) if matches!(stack.stuff, Stuff::Mineral(_)) => {
            Some(stack.mass / stack.stuff.unit_mass())
        }
        _ => None,
    });
    let units: Vec<f32> = ores.collect();
    assert_eq!(units.len(), 5);
    assert!((TROPHY_UNITS - 3.0).abs() < 1e-6);
    assert!(units.iter().all(|n| (n - 3.0).abs() < 1e-4), "{units:?}");
}

/// The line starts with "Slain" and parts who died from what to do with the dash the toast splits
/// on, so the toast is the rare one and not a refusal.
#[test]
fn the_line_of_a_kill_reads_as_good_news() {
    let line = said("Rex");
    assert!(line.starts_with("Slain: Rex"));
    assert_eq!(
        line.split_once(" — ").map(|(who, _)| who),
        Some("Slain: Rex")
    );
}
