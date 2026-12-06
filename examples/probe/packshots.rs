//! The Pack tab on a staged pack, for the redesign: the kit of the wake in the hotbar, and in the
//! pack stones, planks, bullets and a backpack, so every group of the list has a row. Shots
//! `pack-0-robot` with nothing chosen (the details show the robot), `pack-1-tool` with the first
//! row chosen by the Down arrow (its row and its cell lit together, its buttons under its
//! details), `pack-2-arms` with the Arms tab, `pack-3-stack` with a stack chosen, and
//! `pack-4-held` with an item held on the pointer.

use abstractions::craft::Pack;
use abstractions::craft::matter::{Mineral, Stuff, WoodKind};
use abstractions::craft::pack::SlotEntry;
use abstractions::craft::ui::{Bench, Pane, Workshop};

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "pack";

/// Puts stones, planks, bullets and a hide backpack in the pack.
fn stow(world: &mut World) {
    let mut pack = world.resource_mut::<Pack>();
    let basalt = Mineral::Basalt.material();
    pack.add_stack(Stuff::Mineral(Mineral::Basalt), basalt, 6);
    pack.add_stack(Stuff::Mineral(Mineral::Flint), Mineral::Flint.material(), 3);
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 12);
    pack.add_stack(Stuff::Bullet(Mineral::Basalt), basalt, 20);
}

/// Takes every stack back out of the pack, those of [`stow`] among them, so the stages after
/// this one find no stone in the hotbar.
fn unstow(world: &mut World) {
    let mut pack = world.resource_mut::<Pack>();
    for entry in &mut pack.grid {
        if matches!(entry, Some(SlotEntry::Stack { .. })) {
            *entry = None;
        }
    }
}

/// Returns the first slot of the pack that holds a stack.
fn first_stack(world: &World) -> Option<usize> {
    let pack = world.resource::<Pack>();
    let stack = |entry: &Option<SlotEntry>| matches!(entry, Some(SlotEntry::Stack { .. }));
    pack.grid.iter().position(stack)
}

/// Says what the screen shows and shoots it as `name`.
fn shoot(world: &mut World, name: &str) {
    say(STAGE, &format!("{name}: {}", pack_words(world)));
    shot(world, name);
}

/// The Pack tab step by step, see the module.
pub fn pack_screen(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    if frame == 1 {
        tidy(world);
        view(world, ViewMode::First, ViewMode::First);
        stow(world);
    }
    let pack_key = bound(world, |s| s.controls.keys.pack);
    let open = *world.resource::<State<Workshop>>().get() == Workshop::Open;
    match frame {
        10 | 11 => tap(world, pack_key, frame, 10),
        30 => {
            let mut bench = world.resource_mut::<Bench>();
            (bench.pane, bench.selected_slot, bench.group) = (Pane::Pack, None, None);
        }
        50 if !open => {
            unstow(world);
            return gave_up(world, STAGE, "the pack key did not open the pack");
        }
        50 => shoot(world, "pack-0-robot"),
        51 | 52 => tap(world, KeyCode::ArrowDown, frame, 51),
        70 => shoot(world, "pack-1-tool"),
        71..76 => [71, 74]
            .into_iter()
            .for_each(|at| tap(world, KeyCode::ArrowRight, frame, at)),
        90 => shoot(world, "pack-2-arms"),
        91 => {
            let at = first_stack(world);
            let mut bench = world.resource_mut::<Bench>();
            (bench.group, bench.selected_slot) = (None, at);
        }
        110 => shoot(world, "pack-3-stack"),
        111 | 112 => tap(world, pack_key, frame, 111),
        130 => {
            unstow(world);
            return Act::Next;
        }
        _ => {}
    }
    Act::Wait
}
