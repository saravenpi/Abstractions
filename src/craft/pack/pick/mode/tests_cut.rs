//! Tests of what a block or a level cut costs and gives: the blows of the hardest stone it removes,
//! and the stone of each cell it removes, not the stone of the point struck for all.

use bevy::prelude::*;

use super::Target;
use super::survey::{Sample, Survey, heaps, survey};
use super::tests::{flat, region};
use crate::craft::matter::Mineral;

/// Returns a probe of flat basalt at sea level with one sheet of `ore` in it, at `x` 64.
fn veined(ore: Mineral) -> impl Fn(IVec3) -> Sample {
    move |at: IVec3| match at.x {
        64 => flat(ore)(at),
        _ => flat(Mineral::Basalt)(at),
    }
}

/// A cut takes the blows of the hardest stone it removes, as a face of that stone takes them: soil
/// alone two by hand, basalt under it three, one with a copper pick, corundum four with a siderite
/// pick, and open air none. A level cut of basalt with a sheet of corundum in it takes the four of
/// the corundum, where the basalt alone takes one.
#[test]
fn a_cut_takes_the_blows_of_its_hardest_stone() {
    let block = |y: i32, stone: Mineral, tier: u8| {
        let target = Target {
            key: region(),
            at: IVec3::new(64, y, 64),
        };
        let found: Survey = survey(target.block_cells(), flat(stone), tier);
        (found.blows, found.refusal)
    };
    assert_eq!(block(-1, Mineral::Basalt, 0), (2, None));
    assert_eq!(block(-2, Mineral::Basalt, 0), (3, None));
    assert_eq!(block(-2, Mineral::Basalt, 2), (1, None));
    assert_eq!(block(-4, Mineral::Corundum, 3), (4, None));
    assert_eq!(block(-4, Mineral::Copper, 1), (2, None));
    assert_eq!(block(0, Mineral::Corundum, 0), (0, None));
    let level = Target {
        key: region(),
        at: IVec3::new(64, -4, 64),
    };
    let plain = survey(level.level_cells(), flat(Mineral::Basalt), 3);
    let mixed = survey(level.level_cells(), veined(Mineral::Corundum), 3);
    assert_eq!((plain.blows, mixed.blows), (1, 4));
    assert_eq!((plain.removed, mixed.refusal), (128, None));
}

/// A cut gives each cell its own stone: a level cut of basalt with one column of copper in it
/// spills both, the copper by its own cells and not the stone of the point struck for all: each
/// as the cubic metres of it cut, an eighth of a cubic metre a cell.
#[test]
fn a_cut_spills_the_stone_of_each_cell() {
    let level = Target {
        key: region(),
        at: IVec3::new(64, -4, 64),
    };
    let found = survey(level.level_cells(), veined(Mineral::Copper), 1);
    let cells = |mineral: Mineral| {
        found
            .stones
            .iter()
            .find(|(m, _)| *m == mineral)
            .map(|s| s.1)
    };
    let (copper, basalt) = (
        cells(Mineral::Copper).unwrap(),
        cells(Mineral::Basalt).unwrap(),
    );
    assert_eq!((copper + basalt, found.stones.len()), (found.removed, 2));
    assert_eq!((copper, basalt), (24, 104));
    let spilled = heaps(&found.stones);
    assert_eq!(spilled, [(Mineral::Copper, 3.0), (Mineral::Basalt, 13.0)]);
    assert!(heaps(&[]).is_empty());
    assert_eq!(heaps(&[(Mineral::Copper, 8)]), [(Mineral::Copper, 1.0)]);
}
