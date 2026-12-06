//! Picking the giant fungi of a cave: the use button takes the whole cluster the robot aims at into the
//! pack, a glowcap for each fungus of it, once the pack has the slots and the robot the strength for all.
//! The cluster is noted taken in the quarry ledger, so it is gone for every robot and in the world file,
//! and the prompt line names what the pack gained.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::tune::NOTICE;
use super::{Burden, Notice, Pack};
use crate::craft::matter::{GLOWCAP, Stuff};
use crate::player::{Aimable, Aimed, Interact, Verb};
use crate::screens::in_control;
use crate::space::{Location, on_foot};
use crate::world::caves::CaveFungus;
use crate::world::rocks::{RockTaken, Taken};

/// What the prompt calls a cluster of giant fungi: "Take glowcaps 0.8 kg".
pub const GLOWCAPS: &str = "glowcaps";

/// Makes each cluster of giant fungi put in the world a thing to aim at and take.
pub fn aimable(add: On<Add<CaveFungus>>, mut commands: Commands) {
    commands
        .entity(add.entity)
        .try_insert(Aimable::new(Verb::Take));
}

/// What a pick reads and writes: the use button, the thing aimed at, the clusters, the pack and the
/// strength left, the quarry ledger, the planet, and the prompt line.
#[derive(SystemParam)]
pub struct Picker<'w, 's> {
    interact: ResMut<'w, Interact>,
    aim: Res<'w, Aimed>,
    fungi: Query<'w, 's, &'static CaveFungus>,
    pack: ResMut<'w, Pack>,
    burden: Res<'w, Burden>,
    taken: ResMut<'w, Taken>,
    location: Res<'w, Location>,
    told: MessageWriter<'w, RockTaken>,
    notice: ResMut<'w, Notice>,
}

/// Returns how many glowcaps `pack` takes now, by its slots and by the mass `burden` still leaves.
pub fn room(pack: &Pack, burden: &Burden) -> u32 {
    let stuff = Stuff::Glowcap;
    let carried = (burden.room() / stuff.unit_mass()).floor() as u32;
    pack.room_for(&stuff).min(carried)
}

/// Picks `fungus` whole into `pack` when `room` glowcaps fit and `taken` still has it: a glowcap for each
/// of its fungi, the cluster noted taken. Returns the kilograms picked, or nothing.
pub fn pick(fungus: &CaveFungus, pack: &mut Pack, room: u32, taken: &mut Taken) -> Option<f32> {
    (fungus.caps <= room && taken.left(fungus.id) > 0.0).then_some(())?;
    let count = u16::try_from(fungus.caps).ok()?;
    let put = pack.add_stack(Stuff::Glowcap, GLOWCAP, count);
    (put > 0).then_some(())?;
    let kilograms = f32::from(put) * Stuff::Glowcap.unit_mass();
    taken.quarry(fungus.id, kilograms, kilograms);
    Some(kilograms)
}

/// Offers to take the cluster of fungi the robot aims at, and takes it when the use button goes down
/// while the prompt names it. A pack without room for all of it says so on the prompt line.
pub fn take_fungi(mut p: Picker) {
    let Some(fungus) = p.aim.entity.and_then(|e| p.fungi.get(e).ok()).copied() else {
        return;
    };
    let grams = (fungus.caps as f32 * Stuff::Glowcap.unit_mass() * 1e3).round() as u32;
    p.interact.weighed(Verb::Take, GLOWCAPS, Some(grams));
    let named = p.interact.chosen().is_some_and(|o| o.thing == GLOWCAPS);
    if !named || !p.interact.pressed(Verb::Take) {
        return;
    }
    let room = room(&p.pack, &p.burden);
    let Some(kilograms) = pick(&fungus, &mut p.pack, room, &mut p.taken) else {
        let line = "Pack full: no room for the glowcaps".to_string();
        *p.notice = Notice { line, left: NOTICE };
        return;
    };
    let planet = p.location.body;
    p.told.write(RockTaken {
        planet,
        id: fungus.id,
        kilograms,
    });
    *p.notice = Notice::of(&Stuff::Glowcap, kilograms);
}

/// Registers the aim on each cluster of fungi and the pick, on foot, while a cluster is near.
pub(crate) fn plugin(app: &mut App) {
    app.add_observer(aimable).add_systems(
        Update,
        take_fungi.run_if(
            in_control
                .and_then(on_foot)
                .and_then(any_with_component::<CaveFungus>)
                .and_then(resource_exists::<Taken>)
                .and_then(resource_exists::<Location>),
        ),
    );
}
