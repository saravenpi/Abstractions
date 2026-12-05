//! Tests of breaking stones: a rock under the crosshair gives a piece of the stone it looks like, at
//! most a handful, and keeps the rest. Nothing under the crosshair gives nothing.

use bevy::prelude::*;

use super::Pack;
use super::pick::tier::Breaker;
use super::pick::{Knocked, chips, piece, quarry, stone_of};
use super::tune::HANDFUL;
use crate::craft::matter::{Mineral, Stuff};
use crate::world::rocks::{Plant, Rock, RockId, Taken};

/// Returns a rock with the id `id` drawn at `scale`.
fn rock(id: u64, scale: f32) -> Rock {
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

/// A rock is gone only when its mass is used up: a break at a time, the pieces add up to the whole
/// rock and not a gram more.
#[test]
fn picks_add_up_to_the_whole_rock() {
    let mut taken = Taken::default();
    let small = rock(4, 0.3);
    let (mut picks, mut mass) = (0, 0.0);
    while let Some((_, stack)) = quarry(Some(small), 1.0, &mut taken) {
        mass += stack.mass;
        picks += 1;
        assert!(picks < 1000);
    }
    let whole = taken.whole(RockId(4)).expect("a quarry");
    assert!(picks > 1);
    assert!((mass - whole).abs() < 1.0e-2);
    assert_eq!(taken.left(RockId(4)), 0.0);
}

/// Breaking a piece off a stone throws five smaller angular chips fanned outward around the normal.
#[test]
fn breaking_a_rock_sprays_five_outward_chips() {
    let knocked = Knocked {
        rock: rock(8, 1.0),
        at: Vec3::new(0.0, 0.5, -1.5),
    };
    let main = piece(Mineral::Quartz, &knocked, (HANDFUL, Vec3::Y));
    let spray = chips(Mineral::Quartz, &knocked, (HANDFUL, Vec3::Y));
    assert_eq!(spray.len(), 5);
    for chip in spray {
        assert!(chip.radius >= main.radius * 0.34 && chip.radius <= main.radius * 0.55);
        assert!(chip.velocity.y > 0.0 && chip.velocity.xz().length() > 0.5);
    }
}

/// Hatchets (`Intent::Cut`) fell trees in two hits with double wood logs, and a pickaxe or a hammer
/// digs deeper and yields more ore than bare hands.
#[test]
fn cut_and_crush_tools_boost_chopping_and_mining() {
    use super::pick::chop::{apply_chop, chop_power};
    use super::pick::dig::{dig_power, dug_mineral};
    use crate::craft::build::Intent;
    use crate::craft::matter::WoodKind;
    use crate::universe::Universe;
    use crate::world::trees::{Felled, TreeId};
    use bevy::math::DVec3;

    let mut felled = Felled::default();
    let mut pack = Pack::default();
    let bare = chop_power(None);
    let axe = chop_power(Some(Intent::Cut));
    assert_eq!(bare, (1, 1));
    assert_eq!(axe, (2, 2));
    assert!(!apply_chop(TreeId(5), axe, &mut felled, &mut pack).0);
    assert!(apply_chop(TreeId(5), axe, &mut felled, &mut pack).0);
    assert!(pack.count_of(&Stuff::Wood(WoodKind::Log)) >= 6);

    let (bare_d, bare_c) = dig_power(Breaker::Hands);
    let (pick_d, pick_c) = dig_power(Breaker::Pick);
    assert!(pick_d > bare_d && pick_c > bare_c);
    let u = Universe::new(33);
    let rec = u.planet(u.home()).record;
    let m = dug_mineral(&rec, 33, DVec3::new(0.0, 6_400_000.0, 0.0), 1.6);
    assert!(m.mined_on(&rec, 1.6) || m.lies_on(&rec));

    let (_, bare) = quarry(Some(rock(12, 1.0)), 1.0, &mut Taken::default()).unwrap();
    let (_, pick) = quarry(Some(rock(12, 1.0)), 2.5, &mut Taken::default()).unwrap();
    assert!(pick.mass > bare.mass * 2.0);
}

/// The ladder gates the stones by the tier of the pick their own head makes, one lower, and deeper
/// strata by tier: every stone of the ground but copper, siderite, corundum, moissanite and
/// lonsdaleite breaks by hand, and each of those needs the pick made of the one before it, but
/// lonsdaleite, the hardest, which needs the top tier as moissanite makes it.
#[test]
fn six_tier_mining_progression_and_depth_limits() {
    use super::pick::tier::{dig_depth_limit, mineral_tier, quarry_scale, tool_tier};
    use crate::craft::wield::Held;

    let rungs = [
        (Mineral::Copper, 1),
        (Mineral::Siderite, 2),
        (Mineral::Corundum, 3),
        (Mineral::Moissanite, 4),
        (Mineral::Lonsdaleite, 5),
    ];
    for mineral in Mineral::ALL {
        let want = rungs
            .iter()
            .find(|(rung, _)| *rung == mineral)
            .map_or(0, |(_, tier)| *tier);
        assert_eq!(mineral_tier(mineral), want, "{mineral:?}");
    }
    assert_eq!(tool_tier(&Held::default()), 0);
    assert!((quarry_scale(&Held::default(), Mineral::Basalt) - 0.45).abs() < 1e-6);
    assert_eq!(dig_depth_limit(0), 1.2);
    assert_eq!(dig_depth_limit(1), 2.5);
    assert_eq!(dig_depth_limit(2), 4.5);
    assert_eq!(dig_depth_limit(3), 6.5);
    assert_eq!(dig_depth_limit(4), 8.5);
    assert!(dig_depth_limit(5).is_infinite());
}
