//! Tests of holding an item on the pointer on the pack screen: a single click only picks up and
//! never swaps two slots, the next click puts down, merges or swaps, the right button takes half
//! and puts one, and letting go returns the item with nothing lost.

use bevy::prelude::*;

use super::bench::{Bench, Held};
use super::drag::{Over, Spot};
use super::hold::HOLDING;
use super::rig::{FREE, LOGS, PLANKS, app, click, grid, held, units};
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::{Carried, Pack};

/// One click on any slot, full or empty, of the grid or the hotbar, moves nothing: it only puts
/// the item on the pointer. A second click on the same slot puts it back.
#[test]
fn a_single_click_never_swaps_two_slots() {
    for at in [PLANKS, LOGS, FREE, 0] {
        let mut app = app();
        let before = grid(&app);
        click(&mut app, at, false);
        assert_eq!(grid(&app), before, "slot {at}");
        let lifted = (units(&app, at) > 0).then_some(Held {
            from: Spot::Pack(at),
            count: units(&app, at),
        });
        assert_eq!(held(&app), lifted, "slot {at}");
        click(&mut app, at, false);
        assert_eq!((grid(&app), held(&app)), (before, None), "slot {at}");
    }
}

/// A stack picked up and put down on an empty slot moves there, and the note line says how to
/// put down only while something is held.
#[test]
fn a_picked_stack_is_put_down_on_an_empty_slot() {
    let mut app = app();
    click(&mut app, PLANKS, false);
    assert_eq!(app.world().resource::<Bench>().note, HOLDING);
    click(&mut app, FREE, false);
    assert_eq!((units(&app, PLANKS), units(&app, FREE)), (0, 40));
    assert_eq!(held(&app), None);
    assert!(app.world().resource::<Bench>().note.is_empty());
}

/// Put down on a different item, the held stack swaps with it and the pointer now holds the
/// other one, which a click puts down where the first one was.
#[test]
fn put_down_on_another_item_swaps_and_holds_it() {
    let mut app = app();
    let (planks, logs) = (grid(&app)[PLANKS], grid(&app)[LOGS]);
    click(&mut app, PLANKS, false);
    click(&mut app, LOGS, false);
    assert_eq!((grid(&app)[PLANKS], grid(&app)[LOGS]), (logs, planks));
    let holds = Held {
        from: Spot::Pack(PLANKS),
        count: 10,
    };
    assert_eq!(held(&app), Some(holds));
    click(&mut app, PLANKS, false);
    assert_eq!(held(&app), None);
    assert_eq!((grid(&app)[PLANKS], grid(&app)[LOGS]), (logs, planks));
}

/// A stack put down on one of its kind merges up to the stack limit; on a full stack of its kind
/// nothing moves and the pointer keeps it.
#[test]
fn a_stack_merges_and_keeps_the_rest() {
    let mut app = app();
    let moved = app
        .world_mut()
        .resource_mut::<Pack>()
        .carry(PLANKS, FREE, 30);
    assert_eq!(moved, Carried::Moved(30));
    click(&mut app, PLANKS, false);
    click(&mut app, FREE, false);
    assert_eq!((units(&app, PLANKS), units(&app, FREE)), (0, 40));
    let mut app = super::rig::app();
    let full = {
        let mut pack = app.world_mut().resource_mut::<Pack>();
        pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 40);
        pack.grid.iter().rposition(|slot| slot.is_some())
    };
    let extra = full.expect("the planks that did not fit the first stack");
    assert_eq!((units(&app, PLANKS), units(&app, extra)), (64, 16));
    click(&mut app, extra, false);
    click(&mut app, PLANKS, false);
    assert_eq!((units(&app, PLANKS), units(&app, extra)), (64, 16));
    assert!(held(&app).is_some());
}

/// The right button picks up half a stack, rounded up, and puts down one at a time; a left
/// click then puts down the rest.
#[test]
fn the_right_button_takes_half_and_puts_one() {
    let mut app = app();
    click(&mut app, PLANKS, true);
    let half = Held {
        from: Spot::Pack(PLANKS),
        count: 20,
    };
    assert_eq!((held(&app), units(&app, PLANKS)), (Some(half), 40));
    click(&mut app, FREE, true);
    click(&mut app, FREE, true);
    assert_eq!((units(&app, PLANKS), units(&app, FREE)), (38, 2));
    click(&mut app, FREE + 1, false);
    assert_eq!(units(&app, FREE + 1), 18);
    assert_eq!((units(&app, PLANKS), held(&app)), (20, None));
}

/// Escape and a click away from every cell let go of the held item: the pack is as it was.
#[test]
fn letting_go_returns_the_item() {
    for away in [false, true] {
        let mut app = app();
        let before = grid(&app);
        click(&mut app, PLANKS, true);
        click(&mut app, FREE, true);
        assert!(held(&app).is_some());
        app.world_mut().resource_mut::<Over>().0 = None;
        match away {
            true => app
                .world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left),
            false => app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Escape),
        }
        app.update();
        assert_eq!(held(&app), None);
        let total: u16 = [PLANKS, FREE].iter().map(|at| units(&app, *at)).sum();
        assert_eq!(total, 40);
        assert_eq!(grid(&app)[LOGS], before[LOGS]);
    }
}
