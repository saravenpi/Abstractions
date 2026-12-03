//! Breaking a placed chest, torch or workbench with the left mouse button held: the robot strikes
//! it, and when the blow lands the prop goes into the pack
//! with everything a chest held, in the order a pick-up fills the pack, so it can be carried and
//! placed again.
//!
//! The break is asked first and settled after: alone the game settles it at once, in a session
//! the server does, and only the player it names as the breaker takes the prop. A pack that
//! cannot hold it all, by its slots or by the mass the robot carries, refuses the break before it
//! is asked, says why with the numbers, and the prop stays where it stands. Only when the pack
//! filled up while the server settled the break does the prop go on the ground at the robot's
//! feet, and the notice says so.

use abstractions_net::chest::{ChestItem, PlacedProp};
use abstractions_net::wire::ChestAct;
use avian3d::prelude::*;
use bevy::prelude::*;

use super::gather::gather;
use super::place::AimQueries;
use super::show::PropEntity;
use super::{ChestWorld, codec};
use crate::craft::ground::{Shed, Thing};
use crate::craft::matter::Stuff;
use crate::craft::pack::tune::NOTICE;
use crate::craft::pack::{Burden, Forage, Foraged, HarvestTarget, Notice, Pack, Stack};
use crate::player::{Interact, PRIMARY, Verb};

/// Maximum raycast reach in metres for breaking a placed chest, torch or workbench.
const BREAK_REACH: f32 = 5.0;

/// Asks to break the placed prop `id` into `pack`, whose robot carries `carry` kilograms, or says
/// why it stays: the pack has no slot or no mass left for the prop and what it holds. Alone the
/// prop leaves the world at once and waits in [`ChestWorld::broken`]; in a session the server
/// answers.
pub fn break_placed(
    id: u64,
    world: &mut ChestWorld,
    pack: &Pack,
    carry: f32,
) -> Result<(), String> {
    let Some(prop) = world.chests.find(id) else {
        return Err("Already gone".to_string());
    };
    gather(prop, pack, carry)?;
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

/// Drops `prop` into `shed`: what it held, then the prop itself as an item. Armor cannot lie on
/// the ground, so it goes to `pack`.
fn drop_all(prop: &PlacedProp, pack: &mut Pack, shed: &mut Shed) {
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

/// Puts every prop of [`ChestWorld::broken`] into `pack`, whose robot carries `carry` kilograms,
/// and returns the notice of the last one: the prop and the mass it added, or, when the pack
/// could no longer take it all, why it lies on the ground in `shed` instead.
pub fn spill(
    world: &mut ChestWorld,
    pack: &mut Pack,
    shed: &mut Shed,
    carry: f32,
) -> Option<Notice> {
    let mut told = None;
    for prop in std::mem::take(&mut world.broken) {
        let kind = Stuff::Placeable(codec::from_net_kind(prop.kind));
        told = Some(match gather(&prop, pack, carry) {
            Ok(staged) => {
                let added = staged.mass() - pack.mass();
                *pack = staged;
                Notice::of(&kind, added)
            }
            Err(why) => {
                drop_all(&prop, pack, shed);
                let line = format!("{why}. It lies at your feet");
                Notice { line, left: NOTICE }
            }
        });
    }
    told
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

/// Asks to break each prop a blow of the robot reached, into the pack its robot can still carry. A
/// refusal says why on the prompt line.
pub(super) fn smash(
    mut landed: MessageReader<Foraged>,
    (mut world, pack, burden): (ResMut<ChestWorld>, Res<Pack>, Res<Burden>),
    mut notice: ResMut<Notice>,
) {
    for blow in landed.read() {
        let HarvestTarget::Prop(id) = blow.target else {
            continue;
        };
        if let Err(line) = break_placed(id, &mut world, &pack, burden.capacity) {
            *notice = Notice { line, left: NOTICE };
        }
    }
}

/// Puts the props this player broke in the pack, and tells what it took or why it could not.
pub(super) fn settle(
    (mut world, mut pack, mut shed): (ResMut<ChestWorld>, ResMut<Pack>, ResMut<Shed>),
    (burden, mut notice): (Res<Burden>, ResMut<Notice>),
) {
    if let Some(told) = spill(&mut world, &mut pack, &mut shed, burden.capacity) {
        *notice = told;
    }
}
