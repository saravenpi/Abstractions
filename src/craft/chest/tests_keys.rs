//! Tests of the keys and buttons of the chest screen: the key of Quick stack stores the stacks the
//! chest already holds, the key of Sort packs the chest from its first slot, the line of keys
//! names three gestures of the mouse at most, and Split and Send act on the chosen slot.

use abstractions_net::chest::PlaceableKind as NetKind;
use bevy::prelude::*;

use super::ui::{ChestPress, MOUSE};
use super::ui_detail::across;
use super::ui_keys::{SORT_KEY, STACK_KEY, asked, keys, run};
use super::{ChestCursor, ChestWorld, OpenChest, ui_ops};
use crate::audio::AudioCue;
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::Pack;
use crate::craft::stage::in_grid;
use crate::universe::BodyId;

/// Returns an app with an open chest that holds 40 planks in its first slot, a pack that carries
/// 10 more in its grid, behind the hotbar quick stack leaves alone, and the keys of the chest screen.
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
    let from = ChestCursor::Pack(0);
    assert!(ui_ops::click_slot(
        &mut world, &mut pack, &mut open, from, true
    ));
    pack.add_stack(planks.0, planks.1, 10);
    in_grid(&mut pack);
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

/// The line of keys of the chest screen names at most three gestures of the mouse, each with a
/// word: a drag, a drag of the right button and a click with Shift. Splitting, the right click,
/// is the Split button of the details, as sending across is To pack or To chest. Quick stack and
/// Sort keep their keys, and Sort is on S as in the pack.
#[test]
fn the_legend_names_three_gestures_at_most() {
    assert_eq!(SORT_KEY, KeyCode::KeyS);
    assert!(MOUSE.len() <= crate::craft::ui::legend::MOST);
    assert_eq!(across(ChestCursor::Chest(0)), "To pack");
    assert_eq!(across(ChestCursor::Pack(0)), "To chest");
    for gesture in ["Drag", "Right drag", "Shift click"] {
        let hint = MOUSE.iter().find(|(_, named)| *named == gesture);
        assert!(
            hint.is_some_and(|(words, _)| !words.is_empty()),
            "{gesture}"
        );
    }
    assert_ne!(STACK_KEY, SORT_KEY);
}

/// Runs the button `press` of the chest screen on slot `at`, chosen first.
fn act(app: &mut App, press: ChestPress, at: ChestCursor) {
    app.world_mut().resource_mut::<OpenChest>().selected = Some(at);
    app.world_mut()
        .resource_scope(|world, mut chests: Mut<ChestWorld>| {
            world.resource_scope(|world, mut pack: Mut<Pack>| {
                let mut open = world.resource_mut::<OpenChest>();
                run(press, &mut chests, &mut pack, &mut open);
            });
        });
}

/// Split halves the chosen stack of the chest into its next free slot, and Send moves the chosen
/// stack to the pack, as a right click and a Shift click do.
#[test]
fn split_and_send_act_on_the_chosen_slot() {
    let mut app = app();
    act(&mut app, ChestPress::Split, ChestCursor::Chest(0));
    assert_eq!((stored(&app, 0), stored(&app, 1)), (20, 20));
    act(&mut app, ChestPress::Send, ChestCursor::Chest(0));
    assert_eq!(stored(&app, 0), 0);
    assert_eq!(app.world().resource::<OpenChest>().selected, None);
}
