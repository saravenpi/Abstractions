//! Tests of the drop of the pack: Drop, or Q, never deletes a tool, it puts it down on the ground
//! with its wear; it puts one of a stack down, and Drop all, or Ctrl Q, the whole stack.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::Workshop;
use super::bench::Bench;
use super::click::Press;
use super::deeds::Deed;
use crate::craft::ground::{Shed, Thing};
use crate::craft::matter::Stuff;
use crate::craft::pack::{Pack, SlotEntry, Stack};
use crate::craft::stage::{knife, pack};

/// Returns an app with the screen state, `carried` as the pack and Ctrl held when `ctrl`.
fn app(carried: Pack, ctrl: bool) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(carried)
        .init_resource::<Bench>()
        .init_resource::<Shed>()
        .init_resource::<ButtonInput<KeyCode>>();
    if ctrl {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ControlLeft);
    }
    app
}

/// Chooses the slot of the pack that `holds` names and presses Drop on it, as its button or Q does.
fn drop_slot(app: &mut App, holds: impl Fn(&SlotEntry) -> bool + Send + Sync + 'static) {
    let ran = app.world_mut().run_system_once(move |mut deed: Deed| {
        let at = deed
            .pack
            .grid
            .iter()
            .position(|e| e.as_ref().is_some_and(&holds));
        deed.bench.selected_slot = Some(at.expect("in a slot"));
        deed.press(Press::Drop);
    });
    ran.expect("the deed ran");
}

/// Returns a test of a slot that holds a stack of `stuff`.
fn of(stuff: Stuff) -> impl Fn(&SlotEntry) -> bool + Send + Sync + 'static {
    move |entry| matches!(entry, SlotEntry::Stack { stuff: s, .. } if *s == stuff)
}

/// Q on a tool never deletes it: it leaves the pack and its slot and waits to be put down on the
/// ground, the same tool with the same wear.
#[test]
fn a_dropped_tool_goes_to_the_ground() {
    let mut carried = pack();
    let id = knife(&mut carried);
    let tool = carried.item(id).cloned().expect("kept");
    let mut app = app(carried, false);
    drop_slot(&mut app, move |entry| *entry == SlotEntry::Tool(id));
    let left = app.world().resource::<Pack>();
    assert!(left.item(id).is_none() && !left.bar.slots.contains(&Some(id)));
    let shed = &app.world().resource::<Shed>().0;
    assert_eq!(shed.as_slice(), [Thing::Tool(tool)]);
}

/// Returns the mass of `stuff` left in the pack of `app`, and the one heap put down.
fn after(app: &App, stuff: Stuff) -> (f32, Stack) {
    let pack = app.world().resource::<Pack>();
    let kept = pack
        .stacks
        .iter()
        .filter(|s| s.stuff == stuff)
        .map(|s| s.mass)
        .sum();
    let [Thing::Heap(down)] = app.world().resource::<Shed>().0.as_slice() else {
        panic!("one heap down");
    };
    (kept, *down)
}

/// Q puts one of a stack down and keeps the rest in the pack.
#[test]
fn the_drop_key_puts_one_down() {
    let carried = pack();
    let (stuff, mass) = (carried.stacks[0].stuff, carried.stacks[0].mass);
    assert!(carried.count_of(&stuff) >= 2);
    let unit = stuff.unit_mass();
    let mut app = app(carried, false);
    drop_slot(&mut app, of(stuff));
    let (kept, down) = after(&app, stuff);
    assert!((kept - (mass - unit)).abs() < 1e-4, "{kept}");
    assert!((down.mass - unit).abs() < 1e-5);
}

/// Ctrl Q puts the whole stack down.
#[test]
fn ctrl_drops_the_whole_stack() {
    let carried = pack();
    let (stuff, mass) = (carried.stacks[0].stuff, carried.stacks[0].mass);
    let mut app = app(carried, true);
    drop_slot(&mut app, of(stuff));
    let (kept, down) = after(&app, stuff);
    assert!(kept.abs() < 1e-5, "{kept}");
    assert!((down.mass - mass).abs() < 1e-4);
}
