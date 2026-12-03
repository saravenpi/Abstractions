//! Tests of the drop key on foot: alone it lets go of one of the held stack, with Ctrl of the whole
//! stack, and nothing drops while the wings are spread, where the key turns the wingsuit.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{Shed, Thing, drop_held, grounded};
use crate::craft::pack::{Pack, SlotEntry};
use crate::craft::stage::pack;
use crate::gear::{Gear, Mode};
use crate::sim::PlayerId;

/// Returns the pack of the test holding its first stack of two or more, and that stack's count.
fn holding_a_stack() -> (Pack, u16) {
    let mut carried = pack();
    let (at, count) = carried
        .grid
        .iter()
        .enumerate()
        .find_map(|(at, entry)| match entry {
            Some(SlotEntry::Stack { count, .. }) if *count >= 2 => Some((at, *count)),
            _ => None,
        })
        .expect("a stack of two");
    carried.bar.held = at;
    (carried, count)
}

/// Returns the count left in the held slot of `carried`, none when the slot is empty.
fn left(carried: &Pack) -> Option<u16> {
    match carried.held_entry()? {
        SlotEntry::Stack { count, .. } => Some(*count),
        _ => None,
    }
}

/// The drop key alone puts one of the held stack down and keeps the rest in the hand.
#[test]
fn the_drop_key_puts_one_down() {
    let (mut carried, count) = holding_a_stack();
    let mut shed = Shed::default();
    drop_held(&mut carried, &mut shed, false);
    assert_eq!(left(&carried), Some(count - 1));
    let [Thing::Heap(down)] = shed.0.as_slice() else {
        panic!("one heap down");
    };
    assert!((down.mass - down.stuff.unit_mass()).abs() < 1e-6);
}

/// Ctrl with the drop key puts the whole held stack down and empties the slot.
#[test]
fn ctrl_drops_the_whole_stack() {
    let (mut carried, count) = holding_a_stack();
    let mut shed = Shed::default();
    drop_held(&mut carried, &mut shed, true);
    assert_eq!(left(&carried), None);
    let [Thing::Heap(down)] = shed.0.as_slice() else {
        panic!("one heap down");
    };
    let whole = f32::from(count) * down.stuff.unit_mass();
    assert!((down.mass - whole).abs() < 1e-4);
}

/// The drop and pack keys act on foot and while falling, not with the wings spread.
#[test]
fn spread_wings_take_the_keys() {
    for (mode, acts) in [(Mode::Off, true), (Mode::Glide, false), (Mode::Fly, false)] {
        let mut world = World::new();
        let mut gear = Gear::default();
        gear.state.mode = mode;
        world.spawn((PlayerId::LOCAL, gear));
        let ran = world.run_system_once(grounded).expect("the condition ran");
        assert_eq!(ran, acts, "{mode:?}");
    }
}
