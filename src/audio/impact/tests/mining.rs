//! Tests of mining heard on the game side: each class of mineral rings as its own matter, every
//! event takes its own recipe, the creak rises with the stage of the crack, the break is a sound of
//! its own, a refused blow clanks, a piece taken ticks, and a better pick hits harder.

use bevy::prelude::*;

use super::super::kind::{Kind, Matter};
use super::super::mining::{Stroke, class, hew, level, matter, pickup, refused};
use crate::audio::Outer;
use crate::craft::matter::Mineral;
use crate::craft::pack::Hewn;
use crate::craft::pack::crack::outer_of;
use crate::craft::pack::mode::DigMode;

/// A blow of a tier 2 pick, freeform, at the first stage of the crack, on a loose rock.
const PICK: Stroke = Stroke {
    tier: 2,
    hands: false,
    stage: 1,
    dig: DigMode::Free,
    node: false,
};

/// Returns a blow on `mineral` that met `outer`, and broke when `broke`.
fn blow(mineral: Mineral, outer: Outer, broke: bool) -> Hewn {
    Hewn {
        at: Vec3::ZERO,
        mineral,
        outer,
        broke,
    }
}

/// Returns a blow on bare `mineral` that only cracks it.
fn on(mineral: Mineral) -> Hewn {
    blow(mineral, outer_of(mineral), false)
}

/// Stone, soft ore, hard ore and crystal each ring as their own matter, and soil over any stone
/// as soil.
#[test]
fn every_class_rings_as_its_own_matter() {
    let classes = [
        (Mineral::Basalt, Matter::Stone),
        (Mineral::Flint, Matter::Stone),
        (Mineral::Copper, Matter::SoftOre),
        (Mineral::Galena, Matter::SoftOre),
        (Mineral::Ironstone, Matter::HardOre),
        (Mineral::Chromite, Matter::HardOre),
        (Mineral::Quartz, Matter::Crystal),
        (Mineral::Corundum, Matter::Crystal),
    ];
    for (mineral, matter) in classes {
        assert_eq!(class(mineral), matter, "{mineral:?}");
    }
    let soil = blow(Mineral::Ironstone, Outer::Soil, false);
    assert_eq!(matter(&soil), Matter::Soil);
}

/// A pick chips stone and digs soil, bare hands scoop, and a node of a cave sounds bigger than a
/// loose rock of the same ore.
#[test]
fn every_blow_takes_its_recipe() {
    let kind = |hewn: &Hewn, stroke: &Stroke| hew(hewn, stroke)[0].map(|s| s.kind);
    let soil = blow(Mineral::Basalt, Outer::Soil, false);
    assert_eq!(kind(&soil, &PICK), Some(Kind::Dig));
    assert_eq!(kind(&on(Mineral::Basalt), &PICK), Some(Kind::Chip));
    assert_eq!(kind(&on(Mineral::Copper), &PICK), Some(Kind::Chip));
    let hands = Stroke {
        hands: true,
        tier: 0,
        ..PICK
    };
    assert_eq!(kind(&soil, &hands), Some(Kind::Scoop));
    let node = Stroke { node: true, ..PICK };
    let size = |stroke: &Stroke| hew(&on(Mineral::Copper), stroke)[0].map(|s| s.size);
    assert!(size(&node) > size(&PICK));
}

/// A blow that cracks creaks from the first stage, in the voice of the stone, and each later stage
/// creaks higher and louder.
#[test]
fn the_creak_rises_with_the_stage() {
    let creak = |stage: u8| hew(&on(Mineral::Flint), &Stroke { stage, ..PICK })[1];
    assert_eq!(creak(0), None);
    let stages: Vec<_> = (1..=3).map(|s| creak(s).expect("a creak")).collect();
    for stage in &stages {
        assert_eq!((stage.kind, stage.matter), (Kind::Creak, Matter::Stone));
    }
    for pair in stages.windows(2) {
        assert!(
            pair[1].size < pair[0].size && pair[1].level > pair[0].level,
            "{pair:?}"
        );
    }
}

/// The blow that breaks splits louder than a blow that cracks and its debris settles after it,
/// and a block or a level dig breaks lower than a round hole.
#[test]
fn the_break_is_a_sound_of_its_own() {
    let crack = hew(&on(Mineral::Quartz), &PICK)[0].expect("a blow");
    let broke = blow(Mineral::Quartz, Outer::Crystal, true);
    let [split, debris] = hew(&broke, &PICK).map(|s| s.expect("a break"));
    assert_eq!((split.kind, debris.kind), (Kind::Split, Kind::Debris));
    assert_eq!(split.matter, Matter::Crystal);
    assert!(split.level > crack.level);
    let dug = blow(Mineral::Basalt, Outer::Soil, true);
    let size = |dig: DigMode| hew(&dug, &Stroke { dig, ..PICK })[0].map(|s| s.size);
    assert!(size(DigMode::Level) > size(DigMode::Block));
    assert!(size(DigMode::Block) > size(DigMode::Free));
}

/// A refused blow clanks on the stone, and only a piece taken into the pack ticks: not a loss, not
/// a rounding, not the load of a world.
#[test]
fn a_refused_blow_clanks_and_a_piece_ticks() {
    let clank = refused(Matter::Stone, &PICK);
    assert_eq!((clank.kind, clank.matter), (Kind::Clank, Matter::Stone));
    assert_eq!(pickup(0.4).map(|s| s.kind), Some(Kind::Pickup));
    for gained in [-0.4, 0.001, 400.0] {
        assert_eq!(pickup(gained), None, "{gained}");
    }
}

/// Each tier of pick hits louder than the one under it, bare hands softest of all, and never past
/// full level.
#[test]
fn a_better_pick_hits_harder() {
    let levels: Vec<f32> = (0..=5)
        .map(|tier| level(&Stroke { tier, ..PICK }))
        .collect();
    assert!(levels.windows(2).all(|p| p[1] > p[0]), "{levels:?}");
    assert!(levels[5] <= 1.0);
    let hands = Stroke {
        hands: true,
        tier: 0,
        ..PICK
    };
    assert!(level(&hands) < levels[0]);
    let loud = |tier: u8| hew(&on(Mineral::Basalt), &Stroke { tier, ..PICK })[0].map(|s| s.level);
    assert!(loud(5) > loud(1));
}
