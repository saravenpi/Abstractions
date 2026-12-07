//! Tests of the block and level digs: the block lies behind the face struck and blocks tile, the
//! first level blow locks its height, the gate of the pick holds for every cell of a block, and a
//! fill takes basalt from the pack or is refused with the reason.

use std::f64::consts::PI;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::limit::depth_refusal;
use super::fill::{lacking, pay, units};
use super::survey::{Sample, heaps, survey};
use super::{DigMode, Digging, Target, block_target, level_height, level_target};
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};
use crate::world::vox::tune::CELL;
use crate::world::vox::{Op, RegionKey, locate, point};

/// Leaf level of the test planet.
const LEVEL: u8 = 6;

/// Returns the leaf level and the sea level radius of a planet whose lattice cells are half a
/// metre in the middle of a face.
fn scale() -> (u8, f64) {
    (LEVEL, f64::from(1u32 << LEVEL) * 64.0 * 2.0 / PI)
}

/// Returns a region near the middle of a face of the test planet.
pub(super) fn region() -> RegionKey {
    locate(DVec3::new(0.01, 1.0, 0.01) * scale().1, scale()).0
}

/// Returns a probe of flat ground at sea level: air over it, `stone` under it.
pub(super) fn flat(stone: Mineral) -> impl Fn(IVec3) -> Sample {
    move |at: IVec3| Sample {
        depth: -(at.y as f32 + 0.5) * CELL,
        stone: (at.y < 0).then_some(stone),
    }
}

/// A blow on the top of a block, and one on its side, both take that block: the 1 m block behind
/// the face, on even cells. The same side struck from within takes the block next to it.
#[test]
fn block_target_behind_face() {
    let (key, low) = (region(), IVec3::new(64, 20, 62));
    let at = |by: Vec3| point(key, scale(), low.as_vec3() + by);
    let block = Target { key, at: low };
    let top = at(Vec3::new(1.0, 2.0, 1.0));
    assert_eq!(block_target(top, top.normalize(), scale()), block);
    let side = at(Vec3::new(0.0, 1.0, 1.0));
    let out = (at(Vec3::new(-1.0, 1.0, 1.0)) - side).normalize();
    assert_eq!(block_target(side, out, scale()), block);
    let beside = block_target(side, -out, scale());
    assert_eq!(beside.at, low - IVec3::new(2, 0, 0));
    let Op::Box { min, max, .. } = block.block() else {
        panic!("a block dig is a box");
    };
    assert_eq!((min, max), ([64, 20, 62], [66, 22, 64]));
    assert_eq!(block.block_cells().count(), 8);
}

/// The first blow of a level dig locks the height struck, to half a metre, and digs nothing; the
/// next levels a column there wherever it lands. Stepping the mode forgets the height.
#[test]
fn level_locks_height() {
    let (level, radius) = scale();
    let up = DVec3::new(0.01, 1.0, 0.01).normalize();
    let mut digging = Digging {
        mode: DigMode::Level,
        ..default()
    };
    assert_eq!(
        digging.aimed(DigMode::Level, up * radius, (level, radius)),
        None
    );
    let first = digging.struck(DigMode::Level, up * (radius + 1.6), (level, radius));
    assert_eq!((first, digging.level), (None, Some(3)));
    let higher = up * (radius + 4.2);
    let (target, op) = digging
        .struck(DigMode::Level, higher, (level, radius))
        .expect("a locked level dig levels");
    assert_eq!(target, level_target(higher, 3, (level, radius)));
    assert_eq!(
        digging.aimed(DigMode::Level, higher, (level, radius)),
        Some(target)
    );
    assert_eq!((target.at.y, level_height(higher, radius)), (3, 8));
    assert!(matches!(op, Op::Level { centre, radius: 3, .. } if centre[1] == 3));
    digging.cycle();
    assert_eq!(digging, Digging::default());
    assert_eq!(DigMode::Free.next().next(), DigMode::Level);
}

/// A block whose lower cells lie under the depth limit of the pick is refused for its depth, though
/// its upper cells are above the limit: no dig goes past the gate from the side. The block above
/// is dug, a stone too hard is refused wherever it lies, and air is never judged.
#[test]
fn the_gate_refuses_a_block_under_the_limit() {
    let block = |y: i32| Target {
        key: region(),
        at: IVec3::new(64, y, 64),
    };
    let deep = survey(block(-6).block_cells(), flat(Mineral::Basalt), 1);
    assert_eq!((deep.removed, deep.filled), (8, 0));
    assert_eq!(deep.refusal, Some(depth_refusal(1)));
    assert_eq!(
        survey(block(-4).block_cells(), flat(Mineral::Basalt), 1).refusal,
        None
    );
    assert_eq!(
        survey(block(-6).block_cells(), flat(Mineral::Basalt), 2).refusal,
        None
    );
    let hard = survey(block(-2).block_cells(), flat(Mineral::Corundum), 1);
    assert!(
        hard.refusal
            .is_some_and(|line| line.starts_with("Too hard!"))
    );
    let open = survey(block(0).block_cells(), flat(Mineral::Corundum), 0);
    assert_eq!((open.removed, open.refusal), (0, None));
}

/// A level dig over a hollow fills it and pays for it in basalt alone: a pack with too little is
/// refused with the count, with nothing taken, and no ore or crystal carried is ever spent.
#[test]
fn fill_needs_material() {
    let column = Target {
        key: region(),
        at: IVec3::new(64, 2, 64),
    };
    let found = survey(column.level_cells(), flat(Mineral::Basalt), 1);
    assert_eq!((found.removed, found.filled), (0, 64));
    assert_eq!((units(0), units(1), units(64)), (0, 1_250, 80_000));
    let mut pack = Pack::default();
    assert_eq!(lacking(&pack, 0), None);
    let none = "No basalt to fill with. This fill takes 16.";
    assert_eq!(lacking(&pack, 16).as_deref(), Some(none));
    assert!(!pay(&mut pack, 16));
    let stone = |mineral: Mineral| Stuff::Mineral(mineral);
    for rare in [Mineral::Corundum, Mineral::Quartz, Mineral::Flint] {
        pack.add_stack(stone(rare), rare.material(), 30);
    }
    assert_eq!(lacking(&pack, 16).as_deref(), Some(none));
    pack.add_stack(stone(Mineral::Basalt), Mineral::Basalt.material(), 19);
    let short = "Not enough basalt. This fill takes 20, the pack holds 19.";
    assert_eq!(lacking(&pack, 20).as_deref(), Some(short));
    assert!(!pay(&mut pack, 20));
    assert_eq!(pack.count_of(&stone(Mineral::Basalt)), 19);
    assert!(pay(&mut pack, 16));
    let kept = [
        Mineral::Basalt,
        Mineral::Corundum,
        Mineral::Quartz,
        Mineral::Flint,
    ];
    assert_eq!(kept.map(|m| pack.count_of(&stone(m))), [3, 30, 30, 30]);
}

/// A shaped dig spills the volume it removes, as heavy as that rock: a block of one cubic metre
/// of basalt is three tonnes, of ice under one, and a fill spills none.
#[test]
fn ore_follows_the_volume_removed() {
    assert!(heaps(&[(Mineral::Basalt, 0)]).is_empty());
    let cut = heaps(&[(Mineral::Basalt, 8)]);
    let block = cut[0].1;
    assert_eq!(cut.len(), 1);
    let basalt = crate::craft::pack::ore(Mineral::Basalt, block);
    let ice = crate::craft::pack::ore(Mineral::Ice, block);
    assert!((block - 1.0).abs() < 1e-6);
    assert!((basalt.mass - 3_000.0).abs() < 1e-2 && (ice.mass - 917.0).abs() < 1e-2);
}
