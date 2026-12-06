//! Tests of what a cut takes: the energy every cell a block or a level cut removes takes to break,
//! each by its own stone, so a cut through soil takes little, a cut through stone much more, and a
//! cut with a sheet of hard stone in it more than the same cut of one soft stone; and the solid share
//! of the half metre a freeform pit opens.

use bevy::prelude::*;

use super::super::bite::fracture;
use super::Target;
use super::pit::solid_share;
use super::survey::{Sample, Survey, survey};
use super::tests::{flat, region};
use crate::audio::Outer;
use crate::craft::matter::Mineral;
use crate::world::vox::tune::CELL;

/// Returns a probe of flat basalt at sea level with one sheet of `ore` in it, at `x` 64.
fn veined(ore: Mineral) -> impl Fn(IVec3) -> Sample {
    move |at: IVec3| match at.x {
        64 => flat(ore)(at),
        _ => flat(Mineral::Basalt)(at),
    }
}

/// Returns the joules one cell takes where a blow meets `outer` over `stone`.
fn cell(outer: Outer, stone: Mineral) -> f32 {
    CELL.powi(3) * fracture(outer, stone)
}

/// Returns how near `a` is to `b`: within a ten-thousandth of it.
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= b.abs() * 1e-4
}

/// A block takes the work of each cell it removes: its top layer of soil as soil, the stone under
/// it as stone, open air nothing.
#[test]
fn a_block_takes_the_work_of_every_cell() {
    let block = |y: i32, stone: Mineral, tier: u8| {
        let target = Target {
            key: region(),
            at: IVec3::new(64, y, 64),
        };
        let found: Survey = survey(target.block_cells(), flat(stone), tier);
        (found.work, found.refusal)
    };
    let soil = block(-1, Mineral::Basalt, 0);
    assert!(
        near(soil.0, 4.0 * cell(Outer::Soil, Mineral::Basalt)),
        "{soil:?}"
    );
    let stone = block(-4, Mineral::Basalt, 1);
    assert!(
        near(stone.0, 8.0 * cell(Outer::Stone, Mineral::Basalt)),
        "{stone:?}"
    );
    assert!(stone.0 > 10.0 * soil.0);
    assert_eq!(block(0, Mineral::Corundum, 0), (0.0, None));
}

/// A level cut of basalt with a sheet of corundum takes the work of each corundum cell under the
/// soil, 18 of them, over what the same cut of basalt alone takes.
#[test]
fn a_level_cut_takes_the_work_of_each_stone() {
    let level = Target {
        key: region(),
        at: IVec3::new(64, -4, 64),
    };
    let plain = survey(level.level_cells(), flat(Mineral::Basalt), 3);
    let mixed = survey(level.level_cells(), veined(Mineral::Corundum), 3);
    assert_eq!(
        (plain.removed, mixed.removed, mixed.refusal),
        (128, 128, None)
    );
    let harder = cell(Outer::Crystal, Mineral::Corundum) - cell(Outer::Stone, Mineral::Basalt);
    assert!(
        near(mixed.work - plain.work, 18.0 * harder),
        "{} {}",
        mixed.work,
        plain.work
    );
}

/// A pit counts the solid share of the half metre around its point: half at the ground or above,
/// all of it from a quarter of a metre down.
#[test]
fn a_pit_counts_its_solid_share() {
    assert_eq!(solid_share(-1.0), 0.5);
    assert_eq!(solid_share(0.0), 0.5);
    assert_eq!(solid_share(0.125), 0.75);
    assert_eq!(solid_share(0.25), 1.0);
    assert_eq!(solid_share(4.0), 1.0);
}
