//! Tests of breaking stones: a rock under the crosshair gives a piece of the stone it looks like, at
//! most a handful, and keeps the rest. Nothing under the crosshair gives nothing.

use bevy::prelude::*;

use super::pick::{piece, quarry, stone_of};
use super::tune::HANDFUL;
use crate::craft::matter::{Mineral, Stuff};
use crate::world::rocks::{Plant, Rock, RockId, Taken};

/// Returns a rock with the id `id` drawn at `scale`.
pub(super) fn rock(id: u64, scale: f32) -> Rock {
    Rock {
        id: RockId(id),
        plant: Plant::Rock,
        scale,
        at: Vec3::ZERO,
        mid: Vec3::Y * 0.45,
        left: 1.0,
        stone: None,
    }
}

/// With no rock under the ray, nothing breaks and nothing is taken.
#[test]
fn no_rock_under_the_ray_breaks_nothing() {
    let mut taken = Taken::default();
    assert_eq!(quarry(None, 1.0, &mut taken), None);
    assert_eq!(taken, Taken::default());
}

/// A rock gives the stone it looks like, whatever its id: basalt columns and the basalt block of the
/// deep floor give basalt, a flint nodule flint, obsidian shards obsidian, an ice block ice, and the
/// piece that breaks off is that stone. Sandstone crumbles and gives nothing.
#[test]
fn a_rock_gives_the_stone_it_looks_like() {
    let looks = [
        (Plant::Rock, Some(Mineral::Basalt)),
        (Plant::Boulder, Some(Mineral::Basalt)),
        (Plant::Flint, Some(Mineral::Flint)),
        (Plant::Obsidian, Some(Mineral::Obsidian)),
        (Plant::IceRock, Some(Mineral::Ice)),
        (Plant::Quartz, Some(Mineral::Quartz)),
        (Plant::Jade, Some(Mineral::Jade)),
        (Plant::Ironstone, Some(Mineral::Ironstone)),
        (Plant::Malachite, Some(Mineral::Malachite)),
        (Plant::Brimstone, Some(Mineral::Brimstone)),
        (Plant::Siderite, Some(Mineral::Siderite)),
        (Plant::Sandstone, None),
    ];
    for (plant, want) in looks {
        for n in 0..4 {
            let rock = Rock {
                plant,
                ..rock(n, 1.0)
            };
            assert_eq!(stone_of(&rock), want, "{plant:?}");
            let hit = quarry(Some(rock), 1.0, &mut Taken::default());
            let got = hit.map(|(_, stack)| stack.stuff);
            assert_eq!(got, want.map(Stuff::Mineral), "{plant:?}");
        }
    }
}

/// A mineral node of a cave gives the ore it carries, not the basalt its plain look would give, and
/// is quarried in the same ledger as a rock of the surface.
#[test]
fn a_cave_node_gives_its_ore() {
    for ore in [Mineral::Cobaltite, Mineral::Lonsdaleite, Mineral::Quartz] {
        let node = Rock {
            plant: ore.plant(),
            stone: Some(ore),
            ..rock(40 + ore as u64, 1.0)
        };
        assert_eq!(stone_of(&node), Some(ore));
        let mut taken = Taken::default();
        let (id, stack) = quarry(Some(node), 1.0, &mut taken).expect("a piece");
        assert_eq!((id, stack.stuff), (node.id, Stuff::Mineral(ore)));
        assert!(taken.left(node.id) < 1.0);
    }
}

/// A crystal or a cave node gives 5 kg and is gone, where a rock of the surface as big gives 20 kg:
/// the ledger keeps the cap as the whole of the rock, which is what goes on the wire.
#[test]
fn a_node_gives_a_quarter_of_what_a_rock_gives() {
    use crate::world::rocks::tune::{NODE_MAX, QUARRY_MAX};

    let surface = rock(60, 1.0);
    let node = Rock {
        stone: Some(Mineral::Copper),
        ..rock(61, 1.0)
    };
    for (rock, most) in [(surface, QUARRY_MAX), (node, NODE_MAX)] {
        let mut taken = Taken::default();
        let mut mass = 0.0;
        while let Some((_, stack)) = quarry(Some(rock), 1.0, &mut taken) {
            mass += stack.mass;
        }
        assert_eq!(taken.whole(rock.id), Some(most));
        assert!((mass - most).abs() < 1.0e-3, "{mass} of {most}");
        assert_eq!(taken.left(rock.id), 0.0);
    }
    assert_eq!((NODE_MAX, QUARRY_MAX), (5.0, 20.0));
}

/// A break takes at most a handful, and the rock keeps the rest: its taken mass grows by the piece.
#[test]
fn a_break_takes_at_most_a_handful_and_the_rock_keeps_the_rest() {
    let mut taken = Taken::default();
    let big = rock(4, 1.0);
    let (id, stack) = quarry(Some(big), 1.0, &mut taken).expect("a piece");
    assert_eq!(id, RockId(4));
    assert!((stack.mass - HANDFUL).abs() < 1.0e-4);
    assert!((taken.kilograms(RockId(4)) - HANDFUL).abs() < 1.0e-4);
    assert!(taken.left(RockId(4)) < 1.0 && taken.left(RockId(4)) > 0.5);
    quarry(Some(big), 1.0, &mut taken);
    assert!((taken.kilograms(RockId(4)) - 2.0 * HANDFUL).abs() < 1.0e-4);
}

/// A rock whose mass is used up breaks nothing more, and its ledger stays as it was.
#[test]
fn a_used_up_rock_gives_nothing() {
    let mut taken = Taken::default();
    let small = rock(4, 0.08);
    quarry(Some(small), 1.0, &mut taken).expect("the whole rock");
    let before = taken.clone();
    assert_eq!(quarry(Some(small), 1.0, &mut taken), None);
    assert_eq!(taken, before);
}

/// A rock small enough to carry goes whole, and is gone: it weighs its volume times its density.
#[test]
fn a_small_rock_goes_whole_and_is_gone() {
    let mut taken = Taken::default();
    let small = rock(4, 0.08);
    let (id, stack) = quarry(Some(small), 1.0, &mut taken).expect("a piece");
    let volume = 2.0 / 3.0 * std::f32::consts::PI * 0.056 * 0.056 * 0.072;
    assert!((stack.mass - volume * stack.material.density).abs() < 1.0e-3);
    assert!(stack.mass < HANDFUL);
    assert_eq!(taken.left(id), 0.0);
}
