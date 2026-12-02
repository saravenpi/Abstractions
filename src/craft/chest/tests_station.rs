//! Tests of the stations in the world: the workshop of the home base and a placed workbench are
//! found in reach and nothing is away from them, a workbench is placed from the pack, and it
//! survives a save and a load.

use abstractions_net::chest::{PlaceableKind as NetKind, valid_prop};
use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::place::place_prop;
use super::show::PropEntity;
use super::station::sense;
use super::{ChestWorld, Near, bench_tris};
use crate::craft::build::station::{BENCH_REACH, Station, WORKSHOP_REACH};
use crate::craft::matter::{PlaceableKind, Stuff};
use crate::craft::pack::{Pack, SlotEntry};
use crate::home::Base;
use crate::player::Player;
use crate::saves::WorldSave;
use crate::space::{Anchor, Frame, Placed};
use crate::universe::BodyId;

/// Where the bench of the workshop stands in the frame of [`base`]: 17.6 m west and 8 m south
/// of its centre, in the workshop bay of the habitat.
const WORKSHOP: Vec3 = Vec3::new(-17.6, 0.0, 8.0);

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

/// Returns the station found for a robot standing at `robot` on the planet of the [`base`], with
/// a workbench placed at each of `benches`.
fn found(robot: Vec3, benches: &[Vec3]) -> Option<Station> {
    let mut world = World::new();
    world.insert_resource(Anchor {
        frame: Frame::Surface(BodyId::default()),
        origin: DVec3::ZERO,
        rotation: DQuat::IDENTITY,
        flat: false,
    });
    world.insert_resource(base());
    world.init_resource::<Near>();
    world.spawn((Player, Transform::from_translation(robot)));
    for (at, bench) in benches.iter().enumerate() {
        let prop = PropEntity {
            id: at as u64 + 1,
            kind: NetKind::Workbench,
        };
        let placed = Placed {
            pos: bench.as_dvec3(),
            rot: DQuat::IDENTITY,
        };
        world.spawn((prop, placed));
    }
    world.run_system_once(sense).expect("the sweep ran");
    world.resource::<Near>().station
}

/// Away from the workshop and from every workbench no station is in reach; beside the bench of
/// the home base the workshop is, and a step past its reach it is not.
#[test]
fn the_home_workshop_is_a_station_within_its_reach() {
    let far = Vec3::new(400.0, 0.0, 0.0);
    assert_eq!(found(far, &[]), None);
    assert_eq!(found(Vec3::ZERO, &[]), None);
    assert_eq!(found(WORKSHOP, &[]), Some(Station::Workshop));
    let edge = WORKSHOP_REACH as f32;
    let inside = WORKSHOP + Vec3::X * (edge - 0.5);
    let outside = WORKSHOP + Vec3::X * (edge + 0.5);
    assert_eq!(found(inside, &[]), Some(Station::Workshop));
    assert_eq!(found(outside, &[]), None);
    assert_eq!(found(WORKSHOP + Vec3::Y * 80.0, &[]), None);
}

/// Far from home, a placed workbench is a station within its reach and not past it.
#[test]
fn a_placed_workbench_is_a_station_within_its_reach() {
    let robot = Vec3::new(400.0, 0.0, 0.0);
    let reach = BENCH_REACH as f32;
    let near = robot + Vec3::Z * (reach - 0.5);
    let past = robot + Vec3::Z * (reach + 0.5);
    assert_eq!(found(robot, &[past]), None);
    assert_eq!(found(robot, &[past, near]), Some(Station::Workbench));
}

/// A chest in reach is not a station: only a workbench is.
#[test]
fn a_chest_is_not_a_station() {
    let mut world = World::new();
    world.insert_resource(Anchor {
        frame: Frame::Surface(BodyId::default()),
        origin: DVec3::ZERO,
        rotation: DQuat::IDENTITY,
        flat: false,
    });
    world.insert_resource(Near {
        station: Some(Station::Workbench),
        asked: false,
    });
    world.spawn((Player, Transform::default()));
    let chest = PropEntity {
        id: 1,
        kind: NetKind::Chest,
    };
    let placed = Placed {
        pos: DVec3::X,
        rot: DQuat::IDENTITY,
    };
    world.spawn((chest, placed));
    world.run_system_once(sense).expect("the sweep ran");
    assert_eq!(world.resource::<Near>().station, None);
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
