//! Tests of the keys of the chest screen: the key Quick Stack shows stores the stacks the chest
//! already holds, and the key Sort shows packs the chest from its first slot.

use abstractions_net::chest::PlaceableKind as NetKind;
use bevy::prelude::*;

use super::ui_keys::{SORT_KEY, STACK_KEY, asked, keys};
use super::{ChestCursor, ChestWorld, OpenChest, ui_ops};
use crate::audio::AudioCue;
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::{BAR_SLOTS, Pack};
use crate::universe::BodyId;

/// Returns an app with an open chest that holds 40 planks in its first slot, a pack that carries
/// 10 more, and the keys of the chest screen.
fn app() -> App {
    let mut world = ChestWorld::default();
    let placed = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, NetKind::Chest);
    let mut open = OpenChest {
        id: Some(placed.expect("a chest").id),
        selected: None,
    };
    let planks = (Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material());
    let mut pack = Pack::default();
    pack.add_stack(planks.0, planks.1, 40);
    let from = ChestCursor::Pack(BAR_SLOTS);
    assert!(ui_ops::click_slot(
        &mut world, &mut pack, &mut open, from, true
    ));
    pack.add_stack(planks.0, planks.1, 10);
    let mut app = App::new();
    app.insert_resource(world)
        .insert_resource(pack)
        .insert_resource(open)
        .init_resource::<ButtonInput<KeyCode>>()
        .add_message::<AudioCue>()
        .add_systems(Update, keys.run_if(asked));
    app
}

/// Runs a frame with `key` just pressed, and nothing else.
fn press(app: &mut App, key: KeyCode) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(key);
    app.update();
}

/// Returns how many items the open chest holds in slot `at`.
fn stored(app: &App, at: usize) -> u16 {
    let id = app.world().resource::<OpenChest>().id.expect("open");
    let prop = app.world().resource::<ChestWorld>().chests.find(id);
    let item = prop.and_then(|prop| prop.slots[at].as_ref());
    item.map_or(0, |item| item.count)
}

/// The Quick Stack key puts the planks of the pack on the planks the chest holds, and a key of
/// no action changes nothing.
#[test]
fn the_quick_stack_key_stores_matching_stacks() {
    let mut app = app();
    let planks = Stuff::Wood(WoodKind::Plank);
    press(&mut app, KeyCode::KeyK);
    assert_eq!(app.world().resource::<Pack>().count_of(&planks), 10);
    press(&mut app, STACK_KEY);
    assert_eq!(stored(&app, 0), 50);
    assert_eq!(app.world().resource::<Pack>().count_of(&planks), 0);
}

/// The Sort key packs the chest from its first slot.
#[test]
fn the_sort_key_sorts_the_chest() {
    let mut app = app();
    let id = app.world().resource::<OpenChest>().id.expect("open");
    let mut world = app.world_mut().resource_mut::<ChestWorld>();
    assert!(ui_ops::swap_chest_slots(&mut world, id, 0, 7));
    assert_eq!((stored(&app, 0), stored(&app, 7)), (0, 40));
    press(&mut app, SORT_KEY);
    assert_eq!((stored(&app, 0), stored(&app, 7)), (40, 0));
}
