//! Tests of the kinds of cave: each appears on the ground that makes it, opens by a mouth its slope
//! holds and glows with the life its planet has.

use super::kind::{CaveKind, Ground, Mouth, biome_for, mouth_for, pick};
use super::plan::CaveBiome;
use super::tune::{CLIFF, VARIETY};
use crate::universe::PlanetClass;
use crate::world::biome::Tract;
use crate::world::globe::Crust;

/// Dice over [`VARIETY`]: the ground, not the dice, decides.
const PLAIN_ROLL: f64 = 0.9;

/// Returns a mild, dry, gentle inland place of a continent, `slope` steep.
fn place(slope: f32) -> Ground {
    Ground {
        temperature: 290.0,
        moisture: 0.2,
        inland: 0.6,
        height: 120.0,
        slope,
        sea: true,
        tract: Some(Tract::Grassland),
        cone: 0.0,
        crust: Some(Crust::Continental),
    }
}

/// Returns `place(slope)` changed by `edit`.
fn with(slope: f32, edit: fn(&mut Ground)) -> Ground {
    let mut ground = place(slope);
    edit(&mut ground);
    ground
}

/// Ice caves where it freezes, on an ice world or in cold air, whatever the slope.
#[test]
fn cold_grounds_make_ice_caves() {
    let chilled = with(0.3, |g| g.temperature = 255.0);
    assert_eq!(
        pick(PlanetClass::Island, &chilled, PLAIN_ROLL),
        CaveKind::Ice
    );
    assert_eq!(
        pick(PlanetClass::Ice, &place(0.3), PLAIN_ROLL),
        CaveKind::Ice
    );
    let glacier = with(0.05, |g| g.tract = Some(Tract::Glacier));
    assert_eq!(
        pick(PlanetClass::Island, &glacier, PLAIN_ROLL),
        CaveKind::Ice
    );
}

/// Lava tubes on a volcano, on the cone the plates raise, on a molten world and in the lava of an
/// airless basin.
#[test]
fn fiery_grounds_make_lava_tubes() {
    let cases = [
        (
            PlanetClass::Island,
            with(0.3, |g| g.tract = Some(Tract::Volcano)),
        ),
        (PlanetClass::Island, with(0.3, |g| g.cone = 0.3)),
        (PlanetClass::Lava, place(0.3)),
        (
            PlanetClass::Barren,
            with(0.1, |g| g.tract = Some(Tract::DarkPlain)),
        ),
    ];
    for (class, ground) in cases {
        let kind = pick(class, &ground, PLAIN_ROLL);
        assert_eq!(kind, CaveKind::LavaTube, "{class:?} {ground:?}");
    }
}

/// Sea caves in coastal cliffs, crevices in steep or bare rock, karst in wet ground, grottos in what
/// is left and wherever the dice say.
#[test]
fn coasts_rock_and_wet_ground_make_their_caves() {
    let cases = [
        (
            PlanetClass::Island,
            with(0.8, |g| (g.inland, g.height) = (0.05, 20.0)),
            CaveKind::Sea,
        ),
        (PlanetClass::Desert, place(0.9), CaveKind::Crevice),
        (
            PlanetClass::Desert,
            with(0.3, |g| g.tract = Some(Tract::Badlands)),
            CaveKind::Crevice,
        ),
        (
            PlanetClass::Island,
            with(0.3, |g| g.moisture = 1.0),
            CaveKind::Karst,
        ),
        (PlanetClass::Desert, place(0.3), CaveKind::Grotto),
    ];
    for (class, ground, kind) in cases {
        assert_eq!(
            pick(class, &ground, PLAIN_ROLL),
            kind,
            "{class:?} {ground:?}"
        );
    }
    assert_eq!(
        pick(PlanetClass::Ice, &place(0.3), VARIETY * 0.5),
        CaveKind::Grotto
    );
}

/// A sea cave needs a cliff by the sea, and wet ground on an ocean plate makes no karst.
#[test]
fn sea_caves_need_a_cliff_and_karst_a_shelf() {
    let low = Ground {
        inland: 0.05,
        height: 20.0,
        ..place(0.3)
    };
    assert_ne!(pick(PlanetClass::Island, &low, PLAIN_ROLL), CaveKind::Sea);
    let ocean = Ground {
        moisture: 1.0,
        crust: Some(Crust::Oceanic),
        ..place(0.3)
    };
    assert_ne!(
        pick(PlanetClass::Island, &ocean, PLAIN_ROLL),
        CaveKind::Karst
    );
}

/// Steep ground opens every kind under a cliff; flat ground opens only the kinds that collapse into
/// a sinkhole, karst, lava tubes and ice; middling ground arches the others.
#[test]
fn mouths_follow_the_slope() {
    for kind in CaveKind::ALL {
        assert_eq!(mouth_for(kind, CLIFF + 0.1), Some(Mouth::Cliff), "{kind:?}");
        let collapses = matches!(kind, CaveKind::Karst | CaveKind::LavaTube | CaveKind::Ice);
        assert_eq!(mouth_for(kind, 0.05).is_some(), collapses, "{kind:?}");
        assert!(!mouth_for(kind, 0.05).is_some_and(|m| m != Mouth::Sinkhole));
    }
    assert_eq!(mouth_for(CaveKind::Karst, 0.35), Some(Mouth::Arch));
    assert_eq!(mouth_for(CaveKind::LavaTube, 0.35), Some(Mouth::Cliff));
}

/// Ice and grottos glow with crystals, a dead world has nothing else, sea caves glow with life.
#[test]
fn the_glow_follows_kind_and_life() {
    for kind in CaveKind::ALL {
        assert_eq!(
            biome_for(kind, false, 0.1),
            CaveBiome::CrystalSpire,
            "{kind:?}"
        );
    }
    assert_eq!(biome_for(CaveKind::Ice, true, 0.1), CaveBiome::CrystalSpire);
    assert_eq!(
        biome_for(CaveKind::Sea, true, 0.9),
        CaveBiome::BioluminescentGrotto
    );
    assert_eq!(
        biome_for(CaveKind::LavaTube, true, 0.1),
        CaveBiome::MycelialDepths
    );
}
