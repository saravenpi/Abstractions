//! Tests of the block and level digs: the block lies behind the face struck and blocks tile, the
//! first level blow locks its height, the gate of the pick holds for every cell of a block, and a
//! fill takes its mass of basalt from the pack or is refused with the reason.

use std::f64::consts::PI;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::limit::{FILL_FROM, depth_refusal};
use super::fill::{lacking, mass, pay};
use super::survey::{Sample, survey};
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

/// A level dig over a hollow fills it and pays for it in basalt by its mass: three tonnes a cubic
/// metre. An empty pack is refused with the mass, the volume and where more comes from.
#[test]
fn fill_takes_its_mass() {
    let column = Target {
        key: region(),
        at: IVec3::new(64, 2, 64),
    };
    let found = survey(column.level_cells(), flat(Mineral::Basalt), 1);
    assert_eq!((found.removed, found.filled), (0, 64));
    assert_eq!(
        (mass(0), mass(1), mass(found.filled)),
        (0.0, 375.0, 24_000.0)
    );
    let mut pack = Pack::default();
    assert_eq!(lacking(&pack, 0.0), None);
    let none = lacking(&pack, 375.0).expect("an empty pack cannot fill");
    assert!(none.starts_with("No basalt to fill with. This fill takes 375 kg of basalt for 0.1"));
    assert!(
        none.contains("cubic metres") && none.ends_with(FILL_FROM),
        "{none}"
    );
    assert!(!pay(&mut pack, 4.0));
}

/// A fill takes basalt alone: a pack of other stones is refused, one with too little basalt is told
/// what it holds and keeps it all, and one with enough pays and keeps every other stone.
#[test]
fn fill_needs_basalt() {
    let mut pack = Pack::default();
    let stone = |mineral: Mineral| Stuff::Mineral(mineral);
    for rare in [Mineral::Corundum, Mineral::Quartz, Mineral::Flint] {
        pack.add_stack(stone(rare), rare.material(), 30);
    }
    assert!(lacking(&pack, 4.0).is_some_and(|line| line.starts_with("No basalt")));
    pack.add_stack(stone(Mineral::Basalt), Mineral::Basalt.material(), 19);
    let short = lacking(&pack, 5.0).expect("19 units of basalt weigh under 5 kg");
    assert!(
        short.starts_with("Not enough basalt. This fill takes 5 kg"),
        "{short}"
    );
    assert!(short.contains("the pack holds 4.75 kg"), "{short}");
    assert!(!pay(&mut pack, 5.0));
    assert_eq!(pack.count_of(&stone(Mineral::Basalt)), 19);
    assert!(pay(&mut pack, 4.0));
    let kept = [
        Mineral::Basalt,
        Mineral::Corundum,
        Mineral::Quartz,
        Mineral::Flint,
    ];
    assert_eq!(kept.map(|m| pack.count_of(&stone(m))), [3, 30, 30, 30]);
}
