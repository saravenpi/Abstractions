//! Tests of the looks of the minerals: every mineral has its own row, read from how the real one looks,
//! so none falls back to a default, and its finish follows its lustre and its refractive index.

use super::look::{Grain, Habit};
use super::{Look, Mineral};

/// Returns the look of `mineral` with the mineral left out, so two rows can be compared.
fn kind(look: Look) -> Look {
    Look {
        mineral: Mineral::Basalt,
        ..look
    }
}

/// Every mineral reads its own row of the table, and no two minerals share one look.
#[test]
fn every_mineral_has_its_own_look() {
    for (i, mineral) in Mineral::ALL.into_iter().enumerate() {
        assert_eq!(mineral as usize, i, "{mineral:?} out of order");
        assert_eq!(
            mineral.look().mineral,
            mineral,
            "{mineral:?} reads another row"
        );
        for other in &Mineral::ALL[..i] {
            assert_ne!(
                kind(mineral.look()),
                kind(other.look()),
                "{mineral:?} looks as {other:?}"
            );
        }
    }
}

/// The finish of every mineral is a real one: metallic and roughness from 0 to 1, a dielectric with a
/// refractive index over 1, and a crust colour and share in range.
#[test]
fn every_finish_is_in_range() {
    for mineral in Mineral::ALL {
        let look = mineral.look();
        assert!((0.0..=1.0).contains(&look.metallic), "{mineral:?}");
        assert!((0.02..=1.0).contains(&look.roughness), "{mineral:?}");
        assert!((0.0..=1.0).contains(&look.weather), "{mineral:?}");
        assert!(
            look.crust.iter().all(|c| (0.0..=1.0).contains(c)),
            "{mineral:?}"
        );
        if look.metallic < 0.5 {
            assert!(
                look.index > 1.0,
                "{mineral:?} is a dielectric with no index"
            );
        }
        assert!((0.0..=1.0).contains(&look.reflectance()), "{mineral:?}");
    }
}

/// The metal ores are metallic, and the clear crystals are smooth dielectrics, as their lustres are.
#[test]
fn lustre_sets_the_finish() {
    use Mineral::*;
    for metal in [
        Copper, Galena, Pyrite, Cobaltite, Siderite, Osmium, Ironstone,
    ] {
        assert!(metal.look().metallic >= 0.7, "{metal:?}");
    }
    for clear in [
        Quartz,
        Amethyst,
        Ice,
        Corundum,
        Moissanite,
        Lonsdaleite,
        Obsidian,
    ] {
        let look = clear.look();
        assert_eq!(look.metallic, 0.0, "{clear:?}");
        assert!(look.roughness <= 0.1, "{clear:?}");
        assert_eq!(look.grain, Grain::Clear, "{clear:?}");
    }
}

/// The habits follow the real crystals: quartz in prisms, galena and pyrite in cubes, copper in twigs,
/// malachite and kidney hematite in grapes, sulfur in double pyramids, wolframite in blades.
#[test]
fn habits_follow_the_real_crystals() {
    use Mineral::*;
    let wanted = [
        (Quartz, Habit::Prism),
        (Galena, Habit::Cube),
        (Pyrite, Habit::Cube),
        (Copper, Habit::Dendrite),
        (Malachite, Habit::Botryoid),
        (Ironstone, Habit::Botryoid),
        (Brimstone, Habit::Octahedron),
        (Wolframite, Habit::Blade),
        (Siderite, Habit::Massive),
    ];
    for (mineral, habit) in wanted {
        assert_eq!(mineral.look().habit, habit, "{mineral:?}");
    }
    assert_eq!(Malachite.look().grain, Grain::Bands);
}

/// The reflectance follows the refractive index: quartz at 1.544 reflects 4.6 percent head on, a
/// reflectance of about 0.53; moissanite at 2.65 is past the top of the scale and holds at 1; a metal keeps
/// the middle value its colour overrides.
#[test]
fn reflectance_follows_the_index() {
    let quartz = Mineral::Quartz.look().reflectance();
    assert!(
        (quartz - (0.0457_f32 / 0.16).sqrt()).abs() < 0.01,
        "{quartz}"
    );
    assert_eq!(Mineral::Moissanite.look().reflectance(), 1.0);
    assert_eq!(Mineral::Copper.look().reflectance(), 0.5);
}
