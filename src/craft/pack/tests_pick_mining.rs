//! Tests of mining and chopping with the tools: a rock gives its pieces until its mass is used up,
//! a piece throws chips, a hatchet fells a tree in two hits, and the picks gate the stones by tier.

use bevy::prelude::*;

use super::Pack;
use super::pick::tier::Breaker;
use super::pick::{Knocked, chips, piece, quarry};
use super::tests_pick::rock;
use super::tune::HANDFUL;
use crate::craft::matter::{Mineral, Stuff};
use crate::world::rocks::{RockId, Taken};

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
/// reads the stone further into the ground than bare hands.
#[test]
fn cut_and_crush_tools_boost_chopping_and_mining() {
    use super::pick::chop::{apply_chop, chop_power};
    use super::pick::dig::{dug_mineral, reach};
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

    assert!(reach(Breaker::Pick) > reach(Breaker::Hands));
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
