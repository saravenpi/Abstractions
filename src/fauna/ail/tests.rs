//! Tests of ailments on animals: a poison round ails a living part and drains the animal until its
//! time ends, a dose told by another machine ails it the same, and nothing ails a robot.

use bevy::prelude::*;

use super::take::dose;
use super::{Dosed, take, tick};
use crate::avatar::strike::{Hit, Outcome, Tip};
use crate::combat::Ailing;
use crate::craft::build::{Blow, Intent, Mode};
use crate::craft::gun::Load;
use crate::craft::gun::load::tune::POISON_SECONDS;
use crate::fauna::beast::Beast;
use crate::fauna::rig::app;
use crate::fauna::stage::run;
use crate::fauna::want::Lead;
use crate::player::Player;
use crate::world::Terrain;

/// One frame of the rig, in seconds.
const FRAME: f32 = 1.0 / 30.0;

/// Returns a poison round of 1 joule on `part` of `victim`.
pub(super) fn venom(victim: Entity, part: Entity) -> Hit {
    Hit {
        attacker: Entity::PLACEHOLDER,
        item: u32::MAX,
        victim,
        part,
        at: Vec3::ZERO,
        along: Vec3::X,
        blow: Blow {
            energy: 1.0,
            mode: Mode::Stab,
            width: 0.012,
            area: 1.2e-4,
            hardness: 5.0,
            dull: false,
        },
        intent: Intent::Pierce,
        tip: Tip {
            stiffness: 30.0,
            mass: 0.04,
        },
        outcome: Outcome::Clean,
        load: Load::Poison,
    }
}

/// Returns an animal of a herd of `app`, the index of a part of it that poison takes and the entity
/// of that part.
fn target(app: &mut App) -> (Entity, u8, Entity) {
    let globe = app.world().resource::<Terrain>().globe().clone();
    let life = globe.life().expect("a living planet");
    let world = app.world_mut();
    let mut beasts = world.query::<(Entity, &Beast)>();
    let mut found = beasts
        .iter(world)
        .filter(|(_, b)| matches!(b.lead, Lead::Herd { .. }));
    found
        .find_map(|(victim, beast)| {
            let species = life.species.get(usize::from(beast.index))?;
            let takes = |i: &usize| {
                beast.parts[*i].is_some() && dose(species, *i, Load::Poison).poison > 0.0
            };
            let index = (0..beast.parts.len()).find(takes)?;
            Some((victim, index as u8, beast.parts[index]?))
        })
        .expect("an animal with a part poison takes")
}

/// Returns an app with a herd drawn and the ailments running, and its target.
pub(super) fn ailing() -> (App, (Entity, u8, Entity)) {
    let (mut app, _) = app(true);
    app.add_message::<Hit>()
        .add_message::<Dosed>()
        .add_systems(Update, (take::take, tick::tick).chain());
    run(&mut app, 3.0, FRAME);
    let target = target(&mut app);
    (app, target)
}

/// Returns the health left of `victim`, in joules.
fn health(app: &App, victim: Entity) -> f32 {
    app.world()
        .get::<Beast>(victim)
        .expect("kept")
        .wits
        .health
        .now
}

/// A poison round ails the animal, drains its health while it lasts, and the ailment goes once its
/// time has run out.
#[test]
fn a_poison_round_drains_until_its_time_ends() {
    let (mut app, (victim, _, part)) = ailing();
    app.world_mut().write_message(venom(victim, part));
    run(&mut app, FRAME, FRAME);
    let ail = *app.world().get::<Ailing>(victim).expect("poisoned");
    assert!(ail.poison > 0.0 && ail.poison <= POISON_SECONDS);
    let before = health(&app, victim);
    run(&mut app, 2.0, FRAME);
    assert!(health(&app, victim) < before, "poison drains");
    run(&mut app, POISON_SECONDS * 1.5 + 1.0, FRAME);
    assert!(
        app.world().get::<Ailing>(victim).is_none(),
        "the ailment ends"
    );
}

/// A dose another machine tells ails the animal as a round of this machine does.
#[test]
fn a_dose_told_by_another_machine_ails_the_same() {
    let (mut app, (victim, index, _)) = ailing();
    let told = Dosed {
        victim,
        part: index,
        load: Load::Poison,
    };
    app.world_mut().write_message(told);
    run(&mut app, FRAME, FRAME);
    assert!(
        app.world()
            .get::<Ailing>(victim)
            .is_some_and(|a| a.poison > 0.0)
    );
}

/// No round ails a robot: neither a round of this machine nor a dose told.
#[test]
fn nothing_ails_a_robot() {
    let (mut app, (_, index, part)) = ailing();
    let world = app.world_mut();
    let robot = world
        .query_filtered::<Entity, With<Player>>()
        .single(world)
        .expect("the robot");
    world.write_message(venom(robot, part));
    world.write_message(Dosed {
        victim: robot,
        part: index,
        load: Load::Poison,
    });
    run(&mut app, FRAME, FRAME);
    assert!(app.world().get::<Ailing>(robot).is_none());
}
