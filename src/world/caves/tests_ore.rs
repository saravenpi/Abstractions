//! Tests of what a cave holds: rooms and chambers in every kind, mineral nodes on the veins of every
//! kind from the planet's own minerals, and rarer minerals deeper.

use bevy::prelude::*;

use super::kind::{CaveKind, Mouth};
use super::mesh::body;
use super::mouth::rim;
use super::ore::Ores;
use super::plan::{CavePlan, CavePortal, build_plan};
use super::rig::portals;
use crate::world::Terrain;
use crate::world::mesh::Frame;
use crate::world::rocks::Mineral;

/// Returns the cave of the highest of the first eight mouths of `terrain` built as a cave of `kind`:
/// high ground leaves room for its rooms and chamber under it.
fn on_high(terrain: &Terrain, kind: CaveKind) -> CavePlan {
    let found = portals(terrain, 8).into_iter();
    let high = found.max_by(|a, b| a.entry_y.total_cmp(&b.entry_y));
    let portal = high.expect("a cave mouth");
    let mouth = Mouth::Cliff;
    build_plan(
        terrain,
        CavePortal {
            kind,
            mouth,
            ..portal
        },
    )
}

/// Every kind of cave opens into a room or a chamber wider or taller than its passage: some node past
/// the third holds at least 1.25 times the cross-section of the narrowest of the first three.
#[test]
fn every_kind_has_a_chamber() {
    let terrain = Terrain::new(42);
    for kind in CaveKind::ALL {
        let plan = on_high(&terrain, kind);
        let area = |n: &super::plan::SpineNode| n.rx * n.ry;
        let spine = &plan.main_spine;
        let passage = spine[1..4.min(spine.len())]
            .iter()
            .map(area)
            .fold(f32::INFINITY, f32::min);
        let room = spine.iter().skip(4).map(area).fold(0.0, f32::max);
        assert!(
            room >= passage * 1.25,
            "{kind:?} room {room} passage {passage}"
        );
    }
}

/// Every kind of cave grows mineral nodes on its veins: at least eight, each yielding the mineral of
/// the vein it grows on, one the planet's deep veins hold at that depth, at least 3.5 m apart.
#[test]
fn minerals_grow_in_every_kind() {
    let terrain = Terrain::new(42);
    let record = terrain.globe().record();
    for kind in CaveKind::ALL {
        let plan = on_high(&terrain, kind);
        let frame = Frame::at(&terrain, plan.entry_xz);
        let ores = Ores::new(terrain.globe(), &frame, &plan);
        let built = body(&plan, &rim(&terrain, &plan, &frame), &ores);
        assert!(
            built.sites.len() >= 8,
            "{kind:?}: {} nodes",
            built.sites.len()
        );
        for (k, site) in built.sites.iter().enumerate() {
            assert_eq!(site.mineral, ores.mineral(site.pos));
            let found = site.mineral.mined_on(record, site.depth);
            assert!(
                found || site.mineral == Mineral::Quartz,
                "{:?}",
                site.mineral
            );
            let near = built.sites[k + 1..]
                .iter()
                .any(|o| o.pos.distance(site.pos) < 3.49);
            assert!(!near, "{kind:?} nodes crowd at {}", site.pos);
        }
    }
}

/// Deeper rock counts deeper for the veins, and a deeper vein can hold every mineral a shallower one
/// can, and more: the rare ones.
#[test]
fn rarer_minerals_lie_deeper() {
    let terrain = Terrain::new(42);
    let plan = on_high(&terrain, CaveKind::Karst);
    let frame = Frame::at(&terrain, plan.entry_xz);
    let ores = Ores::new(terrain.globe(), &frame, &plan);
    let (high, low) = (Vec3::Y * plan.entry_y, Vec3::Y * (plan.entry_y - 12.0));
    assert!(ores.depth(low) > ores.depth(high));
    let record = terrain.globe().record();
    let pool = |depth: f32| {
        Mineral::ALL
            .into_iter()
            .filter(|m| m.mined_on(record, depth))
            .count()
    };
    assert!(pool(ores.depth(low)) >= pool(ores.depth(high)));
    assert!(pool(9.0) > pool(1.0));
}
