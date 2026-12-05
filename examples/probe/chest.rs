//! The chest screen on a staged pack: a chest placed under the robot by the rules of the game, the
//! chest and the pack side by side, empty, then filled, then full with a slot chosen.

use abstractions::craft::Pack;
use abstractions::craft::chest::codec::encode_slot;
use abstractions::craft::chest::{ChestCursor, ChestScreen, ChestWorld, OpenChest};
use abstractions::craft::matter::{Mineral, Stuff};
use abstractions::craft::pack::{SlotEntry, Stack};
use abstractions::space::Location;
use abstractions_net::chest::PlaceableKind;

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "chest";

/// The minerals put in the pack, a stack of each.
const STONES: [Mineral; 6] = [
    Mineral::Basalt,
    Mineral::Obsidian,
    Mineral::Flint,
    Mineral::Ironstone,
    Mineral::Brimstone,
    Mineral::Quartz,
];

/// Puts a stack of every one of [`STONES`] in the pack.
fn stow(world: &mut World) {
    let mut pack = world.resource_mut::<Pack>();
    for mineral in STONES {
        let stack = Stack {
            stuff: Stuff::Mineral(mineral),
            material: mineral.material(),
            mass: 4.0,
        };
        pack.stow(stack, f32::INFINITY);
    }
}

/// Takes back out of the pack every stack of [`STONES`], so the stages after this one find the
/// hotbar as they would have.
fn unstow(world: &mut World) {
    let mut pack = world.resource_mut::<Pack>();
    for entry in &mut pack.grid {
        if matches!(entry, Some(SlotEntry::Stack { stuff: Stuff::Mineral(m), .. }) if STONES.contains(m))
        {
            *entry = None;
        }
    }
    pack.sync_views();
}

/// Places an empty chest on the ground under the robot and returns its id.
fn place(world: &mut World) -> Option<u64> {
    let body = world.resource::<Location>().body;
    let dir = robot(world).normalize().as_vec3().to_array();
    let mut chests = world.resource_mut::<ChestWorld>();
    let placed = chests.chests.place(body, dir, 0.0, PlaceableKind::Chest)?;
    Some(placed.id)
}

/// Fills the chest `id` with what the pack holds, slot after slot from `from`, `rounds` times.
fn fill(world: &mut World, id: u64, (from, rounds): (usize, usize)) {
    let pack = world.resource::<Pack>().clone();
    let items: Vec<_> = pack
        .grid
        .iter()
        .flatten()
        .filter_map(|entry| encode_slot(entry, &pack))
        .collect();
    let mut chests = world.resource_mut::<ChestWorld>();
    let Some(prop) = chests.chests.find_mut(id) else {
        return;
    };
    let wanted = items.iter().cycle().take(items.len() * rounds);
    for (slot, item) in prop.slots.iter_mut().skip(from).zip(wanted) {
        *slot = Some(item.clone());
    }
}

/// Opens the chest screen on chest `id`.
fn open(world: &mut World, id: u64) {
    let mut open = world.resource_mut::<OpenChest>();
    (open.id, open.selected) = (Some(id), None);
    world
        .resource_mut::<NextState<ChestScreen>>()
        .set(ChestScreen::Open);
}

/// Opens a chest under the robot on a pack with six stones: shots `chest-0-empty` with the
/// chest empty, `chest-1-some` with a few stacks, `chest-2-full` with every slot taken and
/// `chest-3-chosen` with its first slot chosen; the chest is taken away when the screen closes.
/// Look for the two grids side by side with their headings over them, the Quick stack and Sort
/// pills under the chest, the legend in the footer on one line, nothing cut at the edges, and the
/// same gaps between cells on both sides.
pub fn chest_screen(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    if frame == 1 {
        tidy(world);
        stow(world);
    }
    let id = world.resource::<OpenChest>().id;
    match (frame, id) {
        (5, _) => match place(world) {
            Some(id) => open(world, id),
            None => {
                unstow(world);
                return Act::Fail("the chest could not be placed".into());
            }
        },
        (30, Some(_)) => shot(world, "chest-0-empty"),
        (32, Some(id)) => fill(world, id, (0, 1)),
        (50, Some(_)) => shot(world, "chest-1-some"),
        (52, Some(id)) => fill(world, id, (0, 8)),
        (70, Some(_)) => shot(world, "chest-2-full"),
        (72, Some(_)) => world.resource_mut::<OpenChest>().selected = Some(ChestCursor::Chest(0)),
        (90, Some(_)) => shot(world, "chest-3-chosen"),
        (92, id) => {
            world
                .resource_mut::<NextState<ChestScreen>>()
                .set(ChestScreen::Closed);
            if let Some(id) = id {
                world.resource_mut::<ChestWorld>().chests.forget(id);
            }
        }
        (100, _) => {
            unstow(world);
            return Act::Next;
        }
        (f, None) if (6..92).contains(&f) => {
            say(STAGE, "the chest screen did not stay open");
            unstow(world);
            return Act::Fail("no open chest".into());
        }
        _ => {}
    }
    Act::Wait
}
