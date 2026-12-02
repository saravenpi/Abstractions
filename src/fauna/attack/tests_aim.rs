//! Tests of carving by aim: every part of a carcass is a thing to aim at for a cut, and the parts of
//! a living animal are not.

use bevy::prelude::*;

use super::Dead;
use super::raise::aimable;
use super::tune::CUT_RANGE;
use crate::fauna::beast::Beast;
use crate::fauna::rig::app;
use crate::fauna::stage::run;
use crate::player::{Aimable, Verb};

/// The parts of a drawn animal are no things to aim at while it lives, and each is one for a cut
/// once it is dead.
#[test]
fn every_part_of_a_carcass_is_a_thing_to_aim_at() {
    let (mut app, _) = app(true);
    app.add_observer(aimable);
    run(&mut app, 1.0, 0.1);
    let world = app.world_mut();
    let mut beasts = world.query::<(Entity, &Beast)>();
    let (entity, parts) = beasts
        .iter(world)
        .find(|(_, beast)| beast.parts.iter().flatten().count() > 1)
        .map(|(entity, beast)| {
            (
                entity,
                beast.parts.iter().flatten().copied().collect::<Vec<_>>(),
            )
        })
        .expect("a drawn animal with parts");
    assert!(
        parts
            .iter()
            .all(|part| world.get::<Aimable>(*part).is_none())
    );
    world.entity_mut(entity).insert(Dead);
    world.flush();
    for part in parts {
        let aim = world.get::<Aimable>(part).expect("a part to cut");
        assert_eq!((aim.verb, aim.reach), (Verb::Carve, CUT_RANGE));
    }
}
