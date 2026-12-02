//! Tests of the shapes of the kinds of cave, each built on the same ground.

use bevy::prelude::*;

use super::kind::{CaveKind, Mouth};
use super::plan::{CavePlan, CavePortal, SpineNode, build_plan};
use super::rig::portals;
use crate::world::Terrain;

/// Returns the cave of the highest of the first eight mouths of `terrain` built as a cave of `kind`
/// opening by `mouth`. No tunnel floor goes under the sea, so on low ground every kind is levelled at
/// the same floor within a few rings and their falls no longer differ by shape: high ground leaves
/// each kind its own fall.
fn on_high(terrain: &Terrain, kind: CaveKind, mouth: Mouth) -> CavePlan {
    let found = portals(terrain, 8).into_iter();
    let high = found.max_by(|a, b| a.entry_y.total_cmp(&b.entry_y));
    let portal = high.expect("a cave mouth");
    build_plan(
        terrain,
        CavePortal {
            kind,
            mouth,
            ..portal
        },
    )
}

/// Returns the share of the tunnel nodes of `spine` past the mouth that are taller than wide.
fn tall_share(spine: &[SpineNode]) -> f32 {
    let inner = &spine[1..spine.len().min(8)];
    inner.iter().filter(|n| n.ry > n.rx).count() as f32 / inner.len().max(1) as f32
}

/// Returns the mean fall in metres per metre of run of the first nodes of the tunnel of `spine` past
/// the mouth.
fn fall(spine: &[SpineNode]) -> f32 {
    let (first, last) = (spine[1].pos, spine[(spine.len() - 1).min(6)].pos);
    (first.y - last.y)
        / Vec2::new(last.x - first.x, last.z - first.z)
            .length()
            .max(1.0)
}

/// On the same high ground a crevice is a slot taller than wide, a lava tube is wider than tall and falls
/// more gently than karst, and a sea cave keeps its floor above the sea.
#[test]
fn each_kind_takes_its_own_shape() {
    let terrain = Terrain::new(42);
    let crevice = on_high(&terrain, CaveKind::Crevice, Mouth::Cliff);
    let tube = on_high(&terrain, CaveKind::LavaTube, Mouth::Cliff);
    let karst = on_high(&terrain, CaveKind::Karst, Mouth::Cliff);
    assert!(
        tall_share(&crevice.main_spine) >= 0.5,
        "{:?}",
        crevice.main_spine
    );
    assert!(tall_share(&tube.main_spine) <= 0.2, "{:?}", tube.main_spine);
    let (gentle, steep) = (fall(&tube.main_spine), fall(&karst.main_spine));
    assert!(gentle < steep, "tube {gentle} karst {steep}");
    assert!(crevice.alcoves.is_empty());
    let sea = on_high(&terrain, CaveKind::Sea, Mouth::Cliff);
    for node in &sea.main_spine[1..] {
        assert!(node.pos.y - node.ry * 0.42 >= 0.99, "{node:?}");
    }
}
