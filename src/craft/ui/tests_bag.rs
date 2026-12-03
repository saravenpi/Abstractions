//! Tests of the backpack slot of the pack screen: a backpack dropped on it or sent with a Shift
//! click from the grid is worn, the worn backpack put down in the pack comes off, and a backpack
//! whose rows hold items stays on and the note line says why.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::Workshop;
use super::bag::back_face;
use super::bench::Bench;
use super::deeds::Deed;
use super::drag::{Pointed, Spot};
use super::point::pointed;
use crate::audio::AudioCue;
use crate::craft::ground::Shed;
use crate::craft::matter::{Bag, Mineral, Stuff};
use crate::craft::pack::{BAR_SLOTS, COLUMNS, Kept, Pack, TOTAL_SLOTS};
use crate::craft::stage::in_grid;

/// Returns an app whose pack carries a hide satchel in its first grid slot and flint in its
/// second, with what the deeds of the pack screen read.
fn app() -> App {
    let mut pack = Pack::default();
    let satchel = Bag::Satchel;
    pack.add_stack(Stuff::Backpack(satchel), satchel.material(), 1);
    let flint = Mineral::Flint;
    pack.add_stack(Stuff::Mineral(flint), flint.material(), 3);
    in_grid(&mut pack);
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(pack)
        .init_resource::<Bench>()
        .init_resource::<Shed>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_message::<Pointed>()
        .add_message::<AudioCue>()
        .add_systems(Update, pointed);
    app
}

/// Runs `act` as a deed of the pack screen and returns the backpack worn after, the slots of the
/// pack and what the note line says.
fn after(app: &mut App, act: fn(&mut Deed)) -> (Option<Bag>, usize, String) {
    let ran = app.world_mut().run_system_once(move |mut deed: Deed| {
        act(&mut deed);
        deed.bench.note.clone()
    });
    let pack = app.world().resource::<Pack>();
    (pack.backpack, pack.capacity(), ran.expect("the deed ran"))
}

/// A backpack dropped on the backpack slot is worn: the pack gains its row and the slot shows
/// it. Anything else dropped there stays in the pack.
#[test]
fn a_backpack_dropped_on_its_slot_is_worn() {
    let mut app = app();
    assert!(back_face(app.world().resource::<Pack>()).preview.is_none());
    let flint = |deed: &mut Deed| deed.drop_on(Spot::Pack(BAR_SLOTS + 1), Spot::Back, false);
    let (worn, slots, said) = after(&mut app, flint);
    assert_eq!((worn, slots), (None, TOTAL_SLOTS));
    assert_eq!(said, "That is not a backpack.");
    let satchel = |deed: &mut Deed| deed.drop_on(Spot::Pack(BAR_SLOTS), Spot::Back, false);
    let (worn, slots, said) = after(&mut app, satchel);
    assert_eq!((worn, slots), (Some(Bag::Satchel), TOTAL_SLOTS + COLUMNS));
    assert_eq!(said, Kept::note(Ok(Bag::Satchel)));
    let pack = app.world().resource::<Pack>();
    assert!(back_face(pack).preview.is_some() && pack.grid[BAR_SLOTS].is_none());
}

/// A click with Shift on a backpack that lies in the grid wears it. A plain click only takes it
/// onto the pointer, and the pack keeps it where it lay.
#[test]
fn a_shift_click_on_a_backpack_in_the_grid_wears_it() {
    let mut app = app();
    let click = Pointed::Click {
        at: Spot::Pack(BAR_SLOTS),
        right: false,
    };
    app.world_mut().write_message(click);
    app.update();
    let pack = app.world().resource::<Pack>();
    assert_eq!((pack.backpack, pack.capacity()), (None, TOTAL_SLOTS));
    assert!(app.world().resource::<Bench>().held.is_some());
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::ShiftLeft);
    app.world_mut().write_message(click);
    app.update();
    let pack = app.world().resource::<Pack>();
    assert_eq!(pack.backpack, Some(Bag::Satchel));
    assert_eq!(pack.capacity(), TOTAL_SLOTS + COLUMNS);
    assert_eq!(app.world().resource::<Bench>().held, None);
}

/// The worn backpack taken onto the pointer and put down on a slot of the pack comes off, the
/// row it added goes, and a slot chosen in that row is forgotten.
#[test]
fn the_worn_backpack_put_down_in_the_pack_comes_off() {
    let mut app = app();
    after(&mut app, |deed| deed.wear_backpack(BAR_SLOTS));
    app.world_mut().resource_mut::<Bench>().selected_slot = Some(TOTAL_SLOTS + 2);
    for at in [Spot::Back, Spot::Pack(BAR_SLOTS)] {
        app.world_mut()
            .write_message(Pointed::Click { at, right: false });
        app.update();
    }
    let pack = app.world().resource::<Pack>();
    assert_eq!((pack.backpack, pack.capacity()), (None, TOTAL_SLOTS));
    assert_eq!(pack.count_of(&Stuff::Backpack(Bag::Satchel)), 1);
    let bench = app.world().resource::<Bench>();
    assert_eq!((bench.selected_slot, bench.held), (None, None));
    assert_eq!(bench.note, "Took off the hide satchel.");
}

/// A backpack whose row holds an item stays on, by a click and by a drag out of its slot, and
/// the note line says to empty the row first.
#[test]
fn a_loaded_backpack_stays_on_and_says_why() {
    let mut app = app();
    after(&mut app, |deed| deed.wear_backpack(BAR_SLOTS));
    let mut pack = app.world_mut().resource_mut::<Pack>();
    assert!(pack.swap_slots(BAR_SLOTS + 1, TOTAL_SLOTS));
    let (worn, slots, said) = after(&mut app, |deed| deed.take_off_backpack());
    assert_eq!((worn, slots), (Some(Bag::Satchel), TOTAL_SLOTS + COLUMNS));
    assert_eq!(said, Kept::Loaded.why());
    let out = |deed: &mut Deed| deed.drop_on(Spot::Back, Spot::Pack(BAR_SLOTS), false);
    let (worn, _, said) = after(&mut app, out);
    assert_eq!(
        (worn, said.as_str()),
        (Some(Bag::Satchel), Kept::Loaded.why())
    );
}
