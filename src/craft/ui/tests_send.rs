//! Tests of the moves that hold nothing on the pointer: a click with Shift sends across between
//! the pack and the hotbar, and a number key sends the slot under the pointer to the hotbar.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::bench::Bench;
use super::click::Press;
use super::deeds::Deed;
use super::drag::{Over, Spot};
use super::rig::{LOGS, PLANKS, app, click, grid, held};
use crate::craft::pack::Pack;

/// A click with Shift sends a stack straight from the pack to the first free hotbar slot and
/// back, holding nothing.
#[test]
fn shift_click_sends_between_pack_and_hotbar() {
    let mut app = app();
    let planks = grid(&app)[PLANKS];
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);
    click(&mut app, PLANKS, false);
    assert_eq!((grid(&app)[0], grid(&app)[PLANKS]), (planks, None));
    assert_eq!(held(&app), None);
    click(&mut app, 0, false);
    assert_eq!((grid(&app)[0], grid(&app)[PLANKS]), (None, planks));
}

/// A number key sends the slot under the pointer to that hotbar slot, and with the pointer over
/// no cell and no slot chosen it only holds that slot.
#[test]
fn a_number_key_sends_the_slot_under_the_pointer() {
    let mut app = app();
    let logs = grid(&app)[LOGS];
    app.world_mut().resource_mut::<Over>().0 = Some(Spot::Pack(LOGS));
    let press = |mut deed: Deed| deed.press(Press::Slot(2));
    app.world_mut()
        .run_system_once(press)
        .expect("the deed ran");
    assert_eq!((grid(&app)[2], grid(&app)[LOGS]), (logs, None));
    app.world_mut().resource_mut::<Over>().0 = None;
    app.world_mut().resource_mut::<Bench>().selected_slot = None;
    let before = grid(&app);
    let press = |mut deed: Deed| deed.press(Press::Slot(4));
    app.world_mut()
        .run_system_once(press)
        .expect("the deed ran");
    let pack = app.world().resource::<Pack>();
    assert_eq!((pack.grid.clone(), pack.bar.held), (before, 4));
}
