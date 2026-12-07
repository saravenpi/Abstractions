//! Tests of the veins: the hint of every mineral says where the rules place it, every vein can turn
//! up, the rarest least, and the vein field is one smooth field a cave and a dig read alike.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::stage::worlds;
use super::veins::class_word;
use super::{Mineral, Vein};
use crate::universe::{PlanetClass, PlanetRecord};
use crate::world::Terrain;
use crate::world::caves::Ores;
use crate::world::mesh::Frame;

/// Most the closeness may change over 5 cm: the Perlin field rises at most 8 per wavelength of 9 m,
/// so by at most 0.045 over 5 cm, which is 0.41 of a vein half 0.11 wide.
const STEP_MOST: f32 = 0.45;

/// Metres under the ground the band tests dig at: below the soil, in rock every solid world has.
const DEEP: f32 = 4.0;

/// Returns the flat view of the home planet of seed 42 and the vein field of that planet.
fn home() -> (Terrain, Vein) {
    let terrain = Terrain::new(42);
    let globe = terrain.globe();
    let vein = Vein::new(globe.record(), globe.seed());
    (terrain, vein)
}

/// A cave reads the vein field of the planet, not one of its own: along a line through the frame of a
/// cave, the cave and a dig read the same closeness at every point, and a second cave framed elsewhere
/// reads it too. Between neighbours 0.5 m apart it changes in steps under [`STEP_MOST`] every 5 cm,
/// and the line crosses a vein and the rock between veins.
#[test]
fn closeness_continuous_across_cave_and_dig() {
    let (terrain, vein) = home();
    let a = Frame::at(&terrain, Vec2::new(40.0, -25.0));
    let b = Frame::at(&terrain, Vec2::new(57.0, -9.0));
    let (cave, other) = (Ores::new(&terrain, &a), Ores::new(&terrain, &b));
    let way = Vec3::new(0.6, -0.3, 0.74).normalize();
    let (mut least, mut most, mut last) = (f32::MAX, 0.0_f32, None);
    for k in 0..1800 {
        let p = Vec3::new(-20.0, -6.0, 3.0) + way * (k as f32 * 0.05);
        let world = a.origin + a.rot * p.as_dvec3();
        let here = cave.closeness(p);
        assert_eq!(here, vein.closeness(world), "cave and dig differ at {p}");
        let there = other.closeness(b.local(world));
        assert!((here - there).abs() < 0.01, "two caves differ at {world}");
        if let Some(before) = last {
            let step: f32 = here - before;
            assert!(step.abs() < STEP_MOST, "a jump of {step} at {p}");
        }
        (least, most, last) = (least.min(here), most.max(here), Some(here));
    }
    assert!(
        least == 0.0 && most > 0.75,
        "no vein crossed: {least}..{most}"
    );
}

/// Returns a point near the middle of a vein, closeness 0.75 or more, found along short lines kept
/// at least 4 m inside the mineral cell whose low corner is `corner`, or nothing.
fn heart(vein: &Vein, corner: DVec3) -> Option<DVec3> {
    let way = DVec3::new(0.62, 0.55, 0.56);
    let lines = (0..4).map(|line| corner + DVec3::new(4.0, 4.0 + f64::from(line), 4.0));
    let mut points =
        lines.flat_map(|start| (0..160).map(move |k| start + way * (f64::from(k) * 0.05)));
    points.find(|p| vein.closeness(*p) >= 0.75)
}

/// A line through the middle of a vein meets one band of one mineral: every point of it out to the
/// edge of the band, within one mineral cell, holds the mineral of the middle, the rock past the edge
/// holds none, and no vein shows in the soil.
#[test]
fn a_mineral_band_is_continuous_along_a_line_through_it() {
    let (_, vein) = home();
    let corner = |c: i32| 18.0 * DVec3::new(f64::from(1000 + c), 355_000.0, f64::from(200 - c));
    let middle = (0..12).find_map(|c| heart(&vein, corner(c)));
    let middle = middle.expect("a vein in twelve cells");
    let mineral = vein
        .mineral(middle, DEEP)
        .expect("a vein carries a mineral");
    let across = DVec3::new(0.3, -0.8, 0.52).normalize();
    for side in [1.0, -1.0] {
        let mut run = 0;
        for k in 1..=60 {
            let p = middle + across * (side * f64::from(k) * 0.05);
            if vein.closeness(p) <= 0.0 {
                assert_eq!(vein.mineral(p, DEEP), None, "a vein past the band at {p}");
                break;
            }
            assert_eq!(
                vein.mineral(p, DEEP),
                Some(mineral),
                "the band changes at {p}"
            );
            assert_eq!(vein.mineral(p, 0.3), None, "a vein in the soil at {p}");
            run = k;
        }
        assert!(run >= 1, "the band ends within 5 cm of its middle");
    }
}

/// Checks that the dig part of the hint of `mineral` names the depth its seam starts at and exactly
/// the worlds it lies under, and that the seam is struck there.
fn check_seam(mineral: Mineral, hint: &str, (start, on): (f32, &[PlanetClass])) {
    let dig = hint.split("Dig >= ").nth(1).unwrap_or("");
    assert!(
        dig.starts_with(&format!("{start:.1}m on ")),
        "{mineral:?}: {hint}"
    );
    for world in worlds() {
        let lies = on.contains(&world.class);
        let named = dig.contains("any solid world") || dig.contains(class_word(world.class));
        assert_eq!(named, lies, "{mineral:?} {:?}: {hint}", world.class);
        let struck = mineral.mined_on(&world, start);
        assert_eq!(
            struck,
            lies || mineral.lies_on(&world),
            "{mineral:?} {:?}",
            world.class
        );
    }
}

/// The hint of a seam names its depth and its worlds; a stone found only where it crops out is told
/// to be broken there, and crops out on some world; a mineral of space is told to be mined from
/// asteroids and lies on no world; no hint speaks of a temperate world, which no rule knows.
#[test]
fn every_hint_matches_the_rules_that_place_the_mineral() {
    for mineral in Mineral::ALL {
        let hint = mineral.where_found();
        assert!(
            !hint.is_empty() && !hint.contains("temperate"),
            "{mineral:?}: {hint}"
        );
        if mineral.from_space() {
            assert!(
                hint.starts_with("Mine it from ") && hint.ends_with(" asteroids."),
                "{hint}"
            );
            assert!(mineral.seam().is_none() && !worlds().iter().any(|w| mineral.lies_on(w)));
            continue;
        }
        match mineral.seam() {
            Some(seam) => check_seam(mineral, &hint, seam),
            None => {
                assert!(
                    hint.starts_with("Break it on ") && !hint.contains("Dig"),
                    "{hint}"
                );
                assert!(
                    worlds().iter().any(|world| mineral.lies_on(world)),
                    "{mineral:?}"
                );
            }
        }
    }
}

/// Every mineral of the ground can turn up in a vein, the deep crystals rarer than common rock, and
/// no mineral of space does. Copper, the first rung of the pickaxe ladder, is as common as basalt
/// and no more.
#[test]
fn every_vein_can_turn_up_and_the_deepest_are_rarest() {
    for mineral in Mineral::ALL {
        assert_eq!(mineral.rarity() > 0.0, !mineral.from_space(), "{mineral:?}");
    }
    assert!(Mineral::Lonsdaleite.rarity() < Mineral::Corundum.rarity());
    assert!(Mineral::Corundum.rarity() < Mineral::Copper.rarity());
    assert!(Mineral::Copper.rarity() <= Mineral::Basalt.rarity());
}

/// On the home world each ore of the pickaxe ladder is a fair share of the veins open at the depth
/// its seam starts at: copper one in three at least, and still one in six at 2 m where the veins of
/// five more stones are open, siderite one in twenty, corundum one in thirty.
#[test]
fn the_ladder_ores_turn_up_on_the_home_world() {
    let home = PlanetRecord::TEMPERATE;
    let share = |ore: Mineral, depth: f32| {
        let open = Mineral::ALL
            .into_iter()
            .filter(|m| m.mined_on(&home, depth));
        ore.rarity() / open.map(Mineral::rarity).sum::<f32>()
    };
    assert!(share(Mineral::Copper, 0.7) >= 1.0 / 3.0);
    assert!(share(Mineral::Copper, 2.0) >= 1.0 / 6.0);
    assert!(share(Mineral::Siderite, 2.0) >= 1.0 / 20.0);
    assert!(share(Mineral::Corundum, 3.5) >= 1.0 / 30.0);
}
