//! Tests of the stations in the world: the workshop of the home base and a placed workbench are
//! found when aimed at, the workshop only from inside the habitat, a workbench is placed from the
//! pack, and it survives a save and a load.

use abstractions_net::chest::{PlaceableKind as NetKind, valid_prop};
use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::place::place_prop;
use super::show::PropEntity;
use super::station::{aimable, sense};
use super::{ChestWorld, Near, bench_tris};
use crate::craft::build::station::Station;
use crate::craft::matter::{PlaceableKind, Stuff};
use crate::craft::pack::{Pack, SlotEntry};
use crate::craft::ui::Workshop;
use crate::home::{Base, Fixture};
use crate::player::{Aimable, Aimed, Player, Verb};
use crate::saves::WorldSave;
use crate::space::{Anchor, Frame};
use crate::universe::BodyId;

/// Returns a base at the centre of the test frame, on the default planet, +x east and +z south.
fn base() -> Base {
    Base {
        body: BodyId::default(),
        centre: DVec3::ZERO,
        up: DVec3::Y,
        east: DVec3::X,
        north: DVec3::NEG_Z,
        wake: DVec3::new(3.0, 0.0, 0.0),
        pad: DVec3::ZERO,
        heading: DVec3::X,
        door: DVec3::ZERO,
    }
}

/// Returns a point under the roof of the habitat of [`base`], at the height of a body, and one
/// ten metres out of its front wall at the same height.
fn inside_and_out() -> (Vec3, Vec3) {
    let base = base();
    let inside = base.home() - base.up * 2.5;
    let out = inside + base.turn() * DVec3::Z * 10.0;
    (inside.as_vec3(), out.as_vec3())
}

/// Returns the station found for a robot standing at `robot` that aims at a thing made of `thing`,
/// with the workshop screen `open` or not.
fn found(robot: Vec3, thing: impl Bundle, open: bool) -> Option<Station> {
    let mut world = World::new();
    world.insert_resource(Anchor {
        frame: Frame::Surface(BodyId::default()),
        origin: DVec3::ZERO,
        rotation: DQuat::IDENTITY,
        flat: false,
    });
    world.insert_resource(base());
    world.insert_resource(State::new(match open {
        true => Workshop::Open,
        false => Workshop::Closed,
    }));
    world.insert_resource(Near {
        station: open.then_some(Station::Workbench),
        asked: false,
    });
    world.spawn((Player, Transform::from_translation(robot)));
    let aimed = world.spawn(thing).id();
    world.insert_resource(Aimed {
        entity: Some(aimed),
    });
    world.run_system_once(sense).expect("the sweep ran");
    world.resource::<Near>().station
}

/// The workshop of the home base is a station when the robot aims at its bench from inside the
/// habitat, and not from outside it, even through a window within reach.
#[test]
fn the_home_workshop_opens_only_from_inside() {
    let (inside, out) = inside_and_out();
    assert_eq!(
        found(inside, Fixture::Workshop, false),
        Some(Station::Workshop)
    );
    assert_eq!(found(out, Fixture::Workshop, false), None);
    assert_eq!(found(inside, Fixture::Door, false), None);
}

/// A placed workbench aimed at is a station wherever it stands; a chest or a torch aimed at is not.
/// A placed chest and workbench are things to aim at, which open them, and a torch is not.
#[test]
fn an_aimed_workbench_is_a_station_and_a_chest_is_not() {
    let prop = |kind| PropEntity { id: 1, kind };
    let far = Vec3::new(400.0, 0.0, 0.0);
    let bench = found(far, prop(NetKind::Workbench), false);
    assert_eq!(bench, Some(Station::Workbench));
    assert_eq!(found(far, prop(NetKind::Chest), false), None);
    assert_eq!(found(far, prop(NetKind::Torch), false), None);
    let mut world = World::new();
    world.add_observer(aimable);
    let kinds = [NetKind::Chest, NetKind::Workbench, NetKind::Torch];
    let props = kinds.map(|kind| world.spawn(prop(kind)).id());
    world.flush();
    let verbs = props.map(|prop| world.get::<Aimable>(prop).map(|aim| aim.verb));
    assert_eq!(verbs, [Some(Verb::Open), Some(Verb::Open), None]);
}

/// Aiming at nothing is no station, and while the workshop screen is open the station it was
/// opened at stays, whatever the aim.
#[test]
fn the_station_holds_while_the_screen_is_open() {
    let far = Vec3::new(400.0, 0.0, 0.0);
    assert_eq!(found(far, Transform::IDENTITY, false), None);
    let held = found(far, Transform::IDENTITY, true);
    assert_eq!(held, Some(Station::Workbench));
}

/// A held workbench is placed from the pack like a chest, with no storage, and has a mesh.
#[test]
fn a_workbench_is_placed_from_the_pack() {
    let mut pack = Pack::default();
    pack.grid[0] = Some(SlotEntry::Stack {
        stuff: Stuff::Placeable(PlaceableKind::Workbench),
        material: PlaceableKind::Workbench.material(),
        count: 1,
    });
    pack.sync_views();
    let mut world = ChestWorld::default();
    let put = place_prop(
        &mut pack,
        &mut world,
        BodyId::default(),
        [0.0, 1.0, 0.0],
        0.5,
    );
    assert_eq!(put, Some(PlaceableKind::Workbench));
    assert_eq!(
        pack.count_of(&Stuff::Placeable(PlaceableKind::Workbench)),
        0
    );
    let prop = &world.chests.props[0];
    assert_eq!((prop.kind, prop.slots.len()), (NetKind::Workbench, 0));
    assert!(bench_tris().len() >= 12 * 8);
}

/// A placed workbench survives a save and a load: the world file gives back the same prop, and a
/// save with only chests and torches, as 0.13 wrote them, still reads.
#[test]
fn a_placed_workbench_survives_a_save_and_load() {
    let mut save = WorldSave::default();
    let body = BodyId::default();
    let old = save
        .chests
        .place(body, [0.0, 1.0, 0.0], 0.75, NetKind::Chest);
    let _ = save
        .chests
        .place(body, [1.0, 0.0, 0.0], 1.5, NetKind::Torch);
    assert!(old.is_some());
    let before = toml::to_string(&save).expect("a 0.13 save");
    let read: WorldSave = toml::from_str(&before).expect("it still reads");
    assert_eq!(read.chests, save.chests);
    let bench = save
        .chests
        .place(body, [0.0, 0.0, 1.0], 0.25, NetKind::Workbench);
    let bench = bench.expect("a workbench");
    let text = toml::to_string(&save).expect("serialize");
    let back: WorldSave = toml::from_str(&text).expect("deserialize");
    assert_eq!(back.chests, save.chests);
    let kept = back.chests.find(bench.id).expect("the workbench");
    assert_eq!((kept.kind, kept.yaw), (NetKind::Workbench, 0.25));
    assert!(valid_prop(kept) && back.chests.next_id > bench.id);
}
