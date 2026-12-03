//! Breaking a placed chest, torch or workbench with the left mouse button held: the robot strikes
//! it, and when the blow lands the prop comes back as an item on the ground with everything a chest
//! held, so it can be carried and placed again.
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
use crate::craft::pack::{Forage, Foraged, HarvestTarget, Notice, Pack, Stack};
use crate::player::{Interact, PRIMARY, Verb};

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
    (short > 0).then(|| format!("Free {short} pack slots first: armour cannot lie on the ground"))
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

/// What a break reads and writes: the left mouse button, the props, the prompt and the blows asked.
type Hands<'w> = (
    Res<'w, ButtonInput<MouseButton>>,
    Res<'w, ChestWorld>,
    ResMut<'w, Interact>,
    MessageWriter<'w, Forage>,
);

/// Offers to break the placed prop under the crosshair, with whatever the hands hold, and while
/// the left mouse button is held on it asks for a blow every frame: the swing paces them.
pub(super) fn break_prop(
    (camera, player): AimQueries,
    props: Query<&PropEntity>,
    space: SpatialQuery,
    (buttons, world, mut interact, mut blows): Hands,
) {
    let (Ok(eye), Ok(me)) = (camera.single(), player.single()) else {
        return;
    };
    let filter = SpatialQueryFilter::default();
    let (from, ahead) = (eye.translation(), eye.forward());
    let hit = space.cast_ray_predicate(from, ahead, BREAK_REACH, true, &filter, &|e| e != me);
    let Some((prop, hit)) = hit.and_then(|hit| Some((props.get(hit.entity).ok()?, hit))) else {
        return;
    };
    interact.offer(Verb::Stone, codec::from_net_kind(prop.kind).name());
    let standing = world.chests.find(prop.id).is_some();
    if standing && interact.digs() && buttons.pressed(PRIMARY) {
        let at = from + ahead.as_vec3() * hit.distance;
        let target = HarvestTarget::Prop(prop.id);
        blows.write(Forage { target, at });
    }
}

/// Asks to break each prop a blow of the robot reached. A refusal says why on the prompt line.
pub(super) fn smash(
    mut landed: MessageReader<Foraged>,
    (mut world, pack, mut notice): (ResMut<ChestWorld>, Res<Pack>, ResMut<Notice>),
) {
    for blow in landed.read() {
        let HarvestTarget::Prop(id) = blow.target else {
            continue;
        };
        if let Err(line) = break_placed(id, &mut world, &pack) {
            *notice = Notice { line, left: NOTICE };
        }
    }
}

/// Spills the props this player broke on the ground ahead of the robot.
pub(super) fn settle(
    (mut world, mut pack, mut shed): (ResMut<ChestWorld>, ResMut<Pack>, ResMut<Shed>),
) {
    spill(&mut world, &mut pack, &mut shed);
}
