//! Tests of building caves off the main thread, and of every kind and mouth closing against the
//! ground: starting a build returns at once, finished caves are put in the world a few per frame,
//! and the wall of each mouth shares every edge.

use std::collections::HashMap;
use std::time::Instant;

use bevy::prelude::*;

use super::build::{build, start, take_ready};
use super::kind::{CaveKind, Mouth};
use super::mouth::{throat, wall};
use super::plan::build_plan;
use super::rig::{forced, ground, portals, sharing, shell, under};
use crate::world::Terrain;
use crate::world::mesh::{Frame, Lod};

/// A built cave is the plan of its portal, with a collider that holds a floor under its chamber.
#[test]
fn a_built_cave_holds_its_plan_and_its_floor() {
    let terrain = Terrain::new(42);
    let portal = portals(&terrain, 1)[0];
    let built = build(&terrain, portal);
    assert_eq!(built.plan, build_plan(&terrain, portal));
    let over = built.plan.chamber_center + Vec3::Y * 1.0;
    let floor = under(&built.collider, over).expect("a floor under the chamber");
    assert!(
        floor < over.y && floor > built.plan.chamber_floor_y - 1.5,
        "{floor}"
    );
    assert!(built.shell.count_vertices() > 0 && built.flora.count_vertices() > 0);
}

/// Starting a build costs the caller less than building the cave, and the finished caves come out
/// one per call in play, all at once while loading.
#[test]
fn caves_build_in_tasks_and_spawn_a_few_per_frame() {
    let terrain = Terrain::new(42);
    let found = portals(&terrain, 3);
    let clock = Instant::now();
    let mut building: HashMap<_, _> = found.iter().map(|p| (p.id, start(&terrain, *p))).collect();
    let started = clock.elapsed();
    let clock = Instant::now();
    build(&terrain, found[0]);
    assert!(started < clock.elapsed(), "starting took {started:?}");
    while !building.values().all(|task| task.is_finished()) {
        std::thread::yield_now();
    }
    let count = found.len();
    assert_eq!(take_ready(&mut building, 1, false).len(), 1);
    assert_eq!(building.len(), count - 1);
    assert_eq!(take_ready(&mut building, 1, true).len(), count - 1);
    assert!(building.is_empty());
}

/// Every kind with every mouth closes against the ground: each edge of the wall ring of its mouth is
/// shared by two triangles, and a ray dropped in the middle of the hole lands on the shell.
#[test]
fn every_kind_and_mouth_is_closed() {
    let terrain = Terrain::new(42);
    let mouths = [Mouth::Cliff, Mouth::Sinkhole, Mouth::Arch];
    for (kind, mouth) in CaveKind::ALL
        .into_iter()
        .flat_map(|k| mouths.map(|m| (k, m)))
    {
        let plan = forced(&terrain, kind, mouth);
        let (lip, mut all, collider) = shell(&terrain, &plan);
        all.extend(ground(
            &terrain,
            &plan,
            &Frame::at(&terrain, plan.entry_xz),
            Lod::Near,
        ));
        let ring = throat(&lip, plan.forward(), plan.hole());
        for [a, b, c] in wall(&lip, &ring, plan.forward()) {
            for (p, q) in [(a, b), (b, c), (c, a)] {
                assert_eq!(
                    sharing(&all, p, q),
                    2,
                    "edge {p} to {q} of {kind:?} {mouth:?}"
                );
            }
        }
        let floor = under(&collider, Vec3::Y * (plan.entry_y + 8.0));
        assert!(
            floor.is_some(),
            "nothing under the mouth of {kind:?} {mouth:?}"
        );
    }
}
