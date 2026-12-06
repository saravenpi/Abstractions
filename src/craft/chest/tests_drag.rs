//! Tests of the mouse on the chest screen: a drag from a chest slot to a pack slot moves the
//! stack, a drag back stores it, and a right drag carries half of it across.

use abstractions_net::chest::PlaceableKind as NetKind;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::{ChestCursor, ChestWorld, OpenChest, ui_ops, ui_point};
use crate::audio::AudioCue;
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::craft::ui::drag::{Drag, Pointed, Spot, track};
use crate::universe::BodyId;

/// What a test does to the mouse buttons before a frame.
type Change = fn(&mut ButtonInput<MouseButton>);

/// The planks every test stores.
const PLANKS: u16 = 40;

/// Returns an app with an open chest that holds the planks in its first slot, an empty pack, the
/// mouse buttons and the systems of the drag.
fn app() -> App {
    let mut world = ChestWorld::default();
    let placed = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, NetKind::Chest);
    let id = placed.expect("a chest").id;
    let mut pack = Pack::default();
    pack.add_stack(
        Stuff::Wood(WoodKind::Plank),
        WoodKind::Plank.material(),
        PLANKS,
    );
    let mut open = OpenChest {
        id: Some(id),
        selected: None,
    };
    let from = ChestCursor::Pack(0);
    assert!(ui_ops::click_slot(
        &mut world, &mut pack, &mut open, from, true
    ));
    let mut app = App::new();
    app.insert_resource(world)
        .insert_resource(pack)
        .insert_resource(open)
        .init_resource::<Drag>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<Pointed>()
        .add_message::<AudioCue>()
        .add_systems(Update, (track, ui_point::pointed).chain());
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

/// Drags from the spot `from` to the spot `to`, with the right button when `right`.
fn drag(app: &mut App, (from, to): (Spot, Spot), right: bool) {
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
    frame(app, cells, 0, press);
    frame(app, cells, 1, |_| {});
    frame(app, cells, 1, lift);
    for cell in cells {
        app.world_mut().despawn(cell);
    }
}

/// Returns how many items the chest holds in slot `chest` and the pack in slot `pack`.
fn counts(app: &App, chest: usize, pack: usize) -> (u16, u16) {
    let id = app.world().resource::<OpenChest>().id.expect("open");
    let prop = app.world().resource::<ChestWorld>().chests.find(id);
    let stored = prop.and_then(|prop| prop.slots[chest].as_ref());
    let carried = match app.world().resource::<Pack>().grid[pack] {
        Some(SlotEntry::Stack { count, .. }) => count,
        _ => 0,
    };
    (stored.map_or(0, |item| item.count), carried)
}

/// A drag from a chest slot to a pack slot moves the whole stack, and a drag back stores it in
/// the slot it is dropped on.
#[test]
fn a_drag_from_chest_to_pack_moves_the_stack() {
    let mut app = app();
    let to = BAR_SLOTS + 2;
    assert_eq!(counts(&app, 0, to), (PLANKS, 0));
    drag(&mut app, (Spot::Chest(0), Spot::Pack(to)), false);
    assert_eq!(counts(&app, 0, to), (0, PLANKS));
    drag(&mut app, (Spot::Pack(to), Spot::Chest(5)), false);
    assert_eq!(counts(&app, 5, to), (PLANKS, 0));
}

/// A drag with the right button carries half of a stack from the chest to an empty pack slot.
#[test]
fn a_right_drag_carries_half_across() {
    let mut app = app();
    let to = BAR_SLOTS + 2;
    drag(&mut app, (Spot::Chest(0), Spot::Pack(to)), true);
    assert_eq!(counts(&app, 0, to), (PLANKS / 2, PLANKS / 2));
}
