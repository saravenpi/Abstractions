//! Tests of the mouse on the cells of the pack screen: a drag from one slot to another swaps
//! them, a right drag carries half a stack, and armor dragged on its slot is worn.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::Workshop;
use super::bench::Bench;
use super::drag::{Drag, Pointed, Spot, track};
use super::point::pointed;
use crate::audio::AudioCue;
use crate::craft::armor::ArmorSlot;
use crate::craft::ground::Shed;
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::craft::stage::in_grid;

/// What a test does to the mouse buttons before a frame.
type Change = fn(&mut ButtonInput<MouseButton>);

/// Returns an app with `carried` as the pack, the mouse buttons and the systems of the drag.
fn app(carried: Pack) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(carried)
        .init_resource::<Bench>()
        .init_resource::<Shed>()
        .init_resource::<Drag>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<Pointed>()
        .add_message::<AudioCue>()
        .add_systems(Update, (track, pointed).chain());
    app
}

/// Puts the pointer over the cell `over` alone, then runs a frame with the mouse buttons as
/// `change` leaves them.
fn frame(app: &mut App, cells: [Entity; 2], over: usize, change: Change) {
    for (at, cell) in cells.into_iter().enumerate() {
        app.world_mut().entity_mut(cell).insert(Hovered(at == over));
    }
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.clear();
    change(&mut buttons);
    app.update();
}

/// Drags from the spot `from` to the spot `to`, with the right button when `right`, and returns
/// the pack after.
fn dragged(carried: Pack, (from, to): (Spot, Spot), right: bool) -> Pack {
    let mut app = app(carried);
    let cells = [from, to].map(|spot| app.world_mut().spawn((spot, Hovered(false))).id());
    let (press, lift): (Change, Change) = match right {
        true => (
            |buttons| buttons.press(MouseButton::Right),
            |buttons| buttons.release(MouseButton::Right),
        ),
        false => (
            |buttons| buttons.press(MouseButton::Left),
            |buttons| buttons.release(MouseButton::Left),
        ),
    };
    frame(&mut app, cells, 0, press);
    frame(&mut app, cells, 1, |_| {});
    frame(&mut app, cells, 1, lift);
    assert_eq!(*app.world().resource::<Drag>(), Drag::default());
    app.world_mut().remove_resource::<Pack>().expect("a pack")
}

/// Returns a pack with 40 planks in its first grid slot and 10 logs in its second.
fn wood() -> Pack {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 40);
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 10);
    in_grid(&mut pack);
    pack
}

/// Returns how many items the stack in slot `at` of `pack` holds, or 0.
fn count(pack: &Pack, at: usize) -> u16 {
    match pack.grid[at] {
        Some(SlotEntry::Stack { count, .. }) => count,
        _ => 0,
    }
}

/// A drag from one slot to another swaps what the two hold, and a drag to an empty slot of the
/// hotbar moves the stack there.
#[test]
fn a_drag_from_one_slot_to_another_swaps_them() {
    let before = wood();
    let (first, second) = (before.grid[BAR_SLOTS], before.grid[BAR_SLOTS + 1]);
    assert!(first.is_some() && second.is_some() && first != second);
    let spots = (Spot::Pack(BAR_SLOTS), Spot::Pack(BAR_SLOTS + 1));
    let after = dragged(before, spots, false);
    assert_eq!(after.grid[BAR_SLOTS], second);
    assert_eq!(after.grid[BAR_SLOTS + 1], first);
    let after = dragged(wood(), (Spot::Pack(BAR_SLOTS), Spot::Pack(0)), false);
    assert_eq!((count(&after, 0), count(&after, BAR_SLOTS)), (40, 0));
}

/// A drag with the right button carries half of the stack to an empty slot, and nothing onto a
/// slot that is taken.
#[test]
fn a_right_drag_carries_half_a_stack() {
    let free = BAR_SLOTS + 5;
    let after = dragged(wood(), (Spot::Pack(BAR_SLOTS), Spot::Pack(free)), true);
    assert_eq!((count(&after, BAR_SLOTS), count(&after, free)), (20, 20));
    let taken = (Spot::Pack(BAR_SLOTS), Spot::Pack(BAR_SLOTS + 1));
    let after = dragged(wood(), taken, true);
    let kept = (count(&after, BAR_SLOTS), count(&after, BAR_SLOTS + 1));
    assert_eq!(kept, (40, 10));
}

/// Armor dragged on the slot of its body part is worn, armor dragged on another slot stays in the
/// pack, and worn armor dragged to an empty slot lands in that slot.
#[test]
fn armor_is_worn_and_taken_off_by_dragging() {
    let mut pack = Pack::default();
    let id = pack.add_armor(ArmorSlot::Head, Mineral::Flint, false);
    let id = id.expect("room for armor");
    let entry = Some(SlotEntry::Armor(id));
    let at = pack.grid.iter().position(|slot| *slot == entry);
    let at = at.expect("armor in the grid");
    let legs = (Spot::Pack(at), Spot::Armor(ArmorSlot::Legs));
    let wrong = dragged(pack.clone(), legs, false);
    assert!(wrong.equipped_armor(ArmorSlot::Legs).is_none() && wrong.grid[at] == entry);
    let head = (Spot::Pack(at), Spot::Armor(ArmorSlot::Head));
    let worn = dragged(pack, head, false);
    let on = worn.equipped_armor(ArmorSlot::Head).map(|armor| armor.id);
    assert_eq!((on, worn.grid[at]), (Some(id), None));
    let to = BAR_SLOTS + 9;
    let back = (Spot::Armor(ArmorSlot::Head), Spot::Pack(to));
    let off = dragged(worn, back, false);
    assert!(off.equipped_armor(ArmorSlot::Head).is_none());
    assert_eq!(off.grid[to], entry);
}
