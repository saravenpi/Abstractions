//! Breaking a placed chest, torch or workbench with the strike key: the prop comes back as an item
//! on the ground with everything a chest held, so it can be carried and placed again.
//!
//! The break is asked first and settled after: alone the game settles it at once, in a session
//! the server does, and only the player it names as the breaker spills the prop. Armor cannot lie
//! on the ground, so it goes to the pack of the breaker, and a chest with more armor than the
//! pack has free slots does not break.

use abstractions_net::chest::{ChestItem, ITEM_ARMOR, PlacedProp};
use abstractions_net::wire::ChestAct;
use avian3d::prelude::*;
use bevy::prelude::*;

use super::place::AimQueries;
use super::show::PropEntity;
use super::{ChestWorld, codec};
use crate::craft::ground::{Shed, Thing};
use crate::craft::matter::Stuff;
use crate::craft::pack::tune::NOTICE;
use crate::craft::pack::{Notice, PICK_KEY, Pack, Stack};
use crate::player::{Interact, Verb};

/// Maximum raycast reach in metres for breaking a placed chest, torch or workbench.
const BREAK_REACH: f32 = 5.0;

/// Returns why `prop` cannot be broken by the carrier of `pack`, or nothing when it can: every
/// armor piece in it needs a free slot of the pack.
fn blocked(prop: &PlacedProp, pack: &Pack) -> Option<String> {
    let armor = prop
        .slots
        .iter()
        .flatten()
        .filter(|item| item.kind == ITEM_ARMOR);
    let free = pack.grid.iter().filter(|slot| slot.is_none()).count();
    let short = armor.count().saturating_sub(free);
    (short > 0).then(|| format!("Free {short} pack slots first: armor cannot lie on the ground"))
}

/// Asks to break the placed prop `id` for the carrier of `pack`, or says why it stays. Alone the
/// prop leaves the world at once and waits in [`ChestWorld::broken`]; in a session the server
/// answers.
pub fn break_placed(id: u64, world: &mut ChestWorld, pack: &Pack) -> Result<(), String> {
    let Some(prop) = world.chests.find(id) else {
        return Err("Already gone".to_string());
    };
    if let Some(why) = blocked(prop, pack) {
        return Err(why);
    }
    world.emit(ChestAct::Break { id });
    Ok(())
}

/// Puts `item`, which cannot lie on the ground, in a free slot of `pack`.
fn keep(item: &ChestItem, pack: &mut Pack) {
    pack.ensure_grid();
    let Some(slot) = pack.grid.iter().position(Option::is_none) else {
        return;
    };
    if let Some(entry) = codec::decode_to_pack(item, pack) {
        pack.grid[slot] = Some(entry);
        pack.sync_views();
    }
}

/// Spills every prop of [`ChestWorld::broken`] into `shed`: what a chest held, then the prop
/// itself as an item. Armor goes to `pack`.
pub fn spill(world: &mut ChestWorld, pack: &mut Pack, shed: &mut Shed) {
    for prop in std::mem::take(&mut world.broken) {
        for item in prop.slots.iter().flatten() {
            match codec::decode_to_thing(item) {
                Some(thing) => shed.0.push(thing),
                None => keep(item, pack),
            }
        }
        let kind = codec::from_net_kind(prop.kind);
        shed.0.push(Thing::Heap(Stack {
            stuff: Stuff::Placeable(kind),
            material: kind.material(),
            mass: kind.unit_mass(),
        }));
    }
}

/// What a break reads and writes: the props, the pack, the prompt and its notice.
type Hands<'w> = (
    ResMut<'w, ChestWorld>,
    Res<'w, Pack>,
    ResMut<'w, Interact>,
    ResMut<'w, Notice>,
);

/// Offers to break the placed prop under the crosshair, and asks for it on the strike key or the
/// middle button. A refusal says why on the prompt line.
pub(super) fn break_prop(
    (keys, buttons): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    (camera, player): AimQueries,
    props: Query<&PropEntity>,
    space: SpatialQuery,
    (mut world, pack, mut interact, mut notice): Hands,
) {
    let (Ok(eye), Ok(me)) = (camera.single(), player.single()) else {
        return;
    };
    let filter = SpatialQueryFilter::default();
    let hit = space.cast_ray_predicate(
        eye.translation(),
        eye.forward(),
        BREAK_REACH,
        true,
        &filter,
        &|e| e != me,
    );
    let Some(prop) = hit.and_then(|hit| props.get(hit.entity).ok()) else {
        return;
    };
    interact.offer(Verb::Stone, codec::from_net_kind(prop.kind).name());
    if !keys.just_pressed(PICK_KEY) && !buttons.just_pressed(MouseButton::Middle) {
        return;
    }
    if let Err(line) = break_placed(prop.id, &mut world, &pack) {
        *notice = Notice { line, left: NOTICE };
    }
}

/// Spills the props this player broke on the ground ahead of the robot.
pub(super) fn settle(
    (mut world, mut pack, mut shed): (ResMut<ChestWorld>, ResMut<Pack>, ResMut<Shed>),
) {
    spill(&mut world, &mut pack, &mut shed);
}
