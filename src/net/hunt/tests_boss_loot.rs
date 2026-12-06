//! Tests of the loot of the largest animal in a session: two players draw it as it dies, and what
//! it leaves drops once, from the machine whose blow killed it.

use abstractions_net::wire::{AnimalKey, Carcass, Event};
use bevy::ecs::system::RunSystemOnce;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::Hunted;
use super::take::apply;
use crate::craft::ground::{Note, Shed, Thing};
use crate::craft::matter::{Grade, Mineral, Stuff};
use crate::fauna::motion::Motion;
use crate::fauna::rig::{planet, view};
use crate::fauna::senses::Wits;
use crate::fauna::{
    Beast, BossSlain, Dosed, Fade, Herds, Lead, Mood, Spot, Temper, drop_trophy, slay,
};
use crate::space::{Clock, Location, Travel};
use crate::world::Terrain;
use crate::world::dither::Way;

/// The herd of the largest animal both players draw.
const HERD: u64 = 900;

/// Where the largest animal stands, as a unit direction from the centre of the planet.
fn dir() -> DVec3 {
    DVec3::new(0.3, 0.9, 0.2).normalize()
}

/// Returns the largest animal of the living planet of the fauna rig, alive, standing at [`dir`].
fn boss() -> Beast {
    let (_, globe, life) = planet(true);
    let life = life.expect("the rig's planet lives");
    let index = life.species.iter().position(|s| s.boss).expect("a boss");
    let species = &life.species[index];
    Beast {
        lead: Lead::Herd { id: HERD, slot: 0 },
        index: index as u16,
        spot: Spot::at(dir(), globe.radius()),
        motion: Motion::new(&species.body, Vec3::ZERO, Vec3::NEG_Z, 1),
        parts: Vec::new(),
        mood: Mood::default(),
        temper: Temper::of(species),
        wits: Wits::of(species),
        fade: Fade::new(Way::In, 0.0),
        cave: None,
    }
}

/// Returns the app of one player on the living planet of the fauna rig, drawing its largest animal
/// alive, with the hunt of a session and the drop of the loot.
fn player() -> App {
    let (body, globe, _) = planet(true);
    let mut app = App::new();
    app.insert_resource(view(&globe, body, dir()).0)
        .insert_resource(Location {
            body,
            travel: Travel::OnFoot,
        })
        .init_resource::<Clock>()
        .init_resource::<Herds>()
        .init_resource::<Hunted>()
        .init_resource::<Shed>()
        .add_message::<Dosed>()
        .add_message::<Note>()
        .add_message::<BossSlain>()
        .add_systems(Update, (apply, drop_trophy).chain());
    app.world_mut().spawn(boss());
    app
}

/// Kills the largest animal of `app` with a blow of this machine, as the harm of a blow does.
fn strike(
    mut commands: Commands,
    mut beasts: Query<(Entity, &mut Beast)>,
    mut herds: ResMut<Herds>,
    terrain: Res<Terrain>,
) {
    for (entity, mut beast) in &mut beasts {
        let dead = (entity, &mut *beast);
        slay(
            &mut commands,
            dead,
            (&mut *herds, 0.0),
            (&*terrain, Grade::Clean, true),
        );
    }
}

/// Returns the kill the server tells the others of the carcass the killer `app` laid.
fn told(app: &App) -> Carcass {
    let slain = &app.world().resource::<Herds>().slain;
    let carcass = slain.first().expect("the killer laid a carcass");
    Carcass {
        animal: AnimalKey {
            body: app.world().resource::<Location>().body,
            herd: carcass.herd,
            slot: carcass.slot,
        },
        species: carcass.species,
        at: carcass.at.to_array(),
        since: carcass.since,
        grade: 0,
        lasts: 600.0,
        taken: 0,
        broken: 0,
        credited: Vec::new(),
    }
}

/// Returns the units of wolframite ore `app` dropped on the ground.
fn wolframite(app: &App) -> f32 {
    let shed = &app.world().resource::<Shed>().0;
    let ore = shed.iter().filter_map(|thing| match thing {
        Thing::Heap(stack) if stack.stuff == Stuff::Mineral(Mineral::Wolframite) => {
            Some(stack.mass)
        }
        _ => None,
    });
    ore.sum::<f32>() / Mineral::Wolframite.unit_mass()
}

/// Two players draw the largest animal; the first kills it with a blow and the second is told the
/// kill and draws it fall. The loot drops once, three units of each ore from the killer, and the
/// second player drops none: before, each machine that drew the kill dropped its own copy.
#[test]
fn a_boss_killed_with_two_players_drops_its_loot_once() {
    let (mut killer, mut witness) = (player(), player());
    killer
        .world_mut()
        .run_system_once(strike)
        .expect("the blow runs");
    killer.update();
    let carcass = told(&killer);
    let event = Event::Killed(carcass);
    witness
        .world_mut()
        .resource_mut::<Hunted>()
        .inbox
        .push(event);
    witness.update();
    witness.update();
    let mut dead = witness.world_mut().query::<&Beast>();
    let falls = dead
        .iter(witness.world())
        .all(|b| matches!(b.lead, Lead::Carcass { .. }));
    assert!(falls, "the second player draws the kill");
    assert!((wolframite(&killer) - 3.0).abs() < 1e-3);
    assert_eq!(wolframite(&witness), 0.0);
}
