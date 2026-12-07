//! Tests of the mining ladder: each pickaxe recipe mines at the tier of its head, a hammer one tier
//! lower, a head cut from an animal at most at a stone pick's, and on every class of solid world the
//! picks climb from bare hands to a tier that breaks every stone there. A pickaxe comes back whole
//! from a save.

use super::Pack;
use super::pick::dig::reach as dig_reach;
use super::pick::tier::Breaker;
use super::pick::tier::{dig_depth_limit, head_tier, mineral_tier, tool_tier};
use crate::craft::arms::{HEADS, form_of};
use crate::craft::build::Figure;
use crate::craft::build::catalog::{BlueprintOutput, HAND, catalog};
use crate::craft::build::catalog_ore::made_of;
use crate::craft::matter::{Material, Mineral};
use crate::craft::wield::{Held, Hold};
use crate::universe::{PlanetClass, PlanetRecord};
use crate::world::rocks::stage::worlds;

/// Deepest a test digs, in metres: deeper than every seam starts.
const DEEPEST: f32 = 12.0;

/// Returns a hand holding the catalogue weapon of `figure` with a head of `head`.
fn holding(figure: Figure, head: Mineral) -> Held {
    let form = form_of(figure).expect("a catalogue weapon");
    let build = form.build(head).expect("the weapon builds");
    Held(Some(Hold {
        id: 1,
        intent: form.intent,
        build,
    }))
}

/// Returns the head stone and the mining tier of every pickaxe recipe, in catalogue order.
fn picks() -> Vec<(Mineral, u8)> {
    let empty = Pack::default();
    catalog()
        .iter()
        .filter(|bp| bp.output == BlueprintOutput::Melee(Figure::Pickaxe))
        .map(|bp| made_of(bp, &empty, Mineral::Ice))
        .map(|head| (head, tool_tier(&holding(Figure::Pickaxe, head))))
        .collect()
}

/// Returns the stones of `record` a pick of `tier` breaks, on the ground or as deep as it digs.
fn reach(record: &PlanetRecord, tier: u8) -> Vec<Mineral> {
    let deepest = dig_depth_limit(tier).min(DEEPEST);
    let depths = (0..=120)
        .map(|step| step as f32 * 0.1)
        .filter(move |depth| *depth <= deepest);
    let found = |m: &Mineral| m.lies_on(record) || depths.clone().any(|d| m.mined_on(record, d));
    Mineral::ALL
        .into_iter()
        .filter(|m| mineral_tier(*m) <= tier && found(m))
        .collect()
}

/// The pickaxes climb basalt and flint, copper, siderite, corundum, then moissanite and lonsdaleite,
/// and the first two are made by hand. Each head breaks with the pick below it, but lonsdaleite,
/// which no corundum pick breaks: it needs the tier 5 pick that moissanite makes.
#[test]
fn each_pickaxe_recipe_mines_at_its_tier() {
    let want = [
        (Mineral::Basalt, 1),
        (Mineral::Flint, 1),
        (Mineral::Copper, 2),
        (Mineral::Siderite, 3),
        (Mineral::Corundum, 4),
        (Mineral::Moissanite, 5),
        (Mineral::Lonsdaleite, 5),
    ];
    assert_eq!(picks(), want);
    assert!(HAND.contains(&"pickaxe_basalt") && HAND.contains(&"pickaxe_flint"));
    for (head, tier) in want {
        let need = tier - u8::from(head != Mineral::Lonsdaleite);
        assert_eq!(mineral_tier(head), need, "{head:?}");
    }
}

/// A hammer of a stone breaks rock one tier below a pickaxe of the same stone, which mines at the
/// tier of its head, and digs as deep a blow.
#[test]
fn a_hammer_mines_a_tier_below_a_pickaxe() {
    for head in HEADS {
        let pick = tool_tier(&holding(Figure::Pickaxe, head));
        let hammer = tool_tier(&holding(Figure::Hammer, head));
        assert_eq!(pick, head_tier(&head.material()), "{head:?}");
        assert_eq!(hammer, pick.saturating_sub(1), "{head:?}");
    }
    assert!(
        tool_tier(&holding(Figure::Hammer, Mineral::Copper))
            < tool_tier(&holding(Figure::Pickaxe, Mineral::Copper))
    );
    assert_eq!(dig_reach(Breaker::Hammer), dig_reach(Breaker::Pick));
}

/// A head that is no stone of the ground, a part of an animal however hard, makes at most a stone
/// pick.
#[test]
fn a_head_cut_from_an_animal_is_at_most_a_stone_pick() {
    let mut held = holding(Figure::Pickaxe, Mineral::Lonsdaleite);
    if let Some(hold) = held.0.as_mut() {
        hold.build.head.material = Material {
            hardness: 9.9,
            toughness: 9.0,
            strength: 950.0,
            ..Mineral::Lonsdaleite.material()
        };
    }
    assert_eq!(tool_tier(&held), 1);
}

/// On every class of solid world the picks climb from bare hands, each made of what the one before
/// breaks, to a tier that breaks and reaches every stone of that world but lonsdaleite, too hard
/// for the corundum pick and 9 m down, under its reach. The moissanite pick breaks and reaches it: a lava,
/// desert or barren world makes it from its own ground, and an ice world, which has lonsdaleite and
/// no moissanite, needs it brought from another world.
#[test]
fn the_pick_ladder_climbs_from_bare_hands_on_every_world() {
    let picks = picks();
    for world in worlds() {
        let mut tier = 0;
        loop {
            let held = reach(&world, tier);
            let next = picks
                .iter()
                .filter(|(head, _)| held.contains(head))
                .map(|(_, rung)| *rung)
                .max()
                .unwrap_or(0);
            if next <= tier {
                break;
            }
            tier = next;
        }
        assert!(tier >= 4, "{:?} tops out at tier {tier}", world.class);
        let all = reach(&world, 5);
        let short = usize::from(world.class == PlanetClass::Ice);
        let own = reach(&world, tier).len();
        assert_eq!(own + short, all.len(), "{:?} at tier {tier}", world.class);
        let present = Mineral::ALL
            .into_iter()
            .filter(|m| m.lies_on(&world) || m.mined_on(&world, DEEPEST));
        for mineral in present {
            assert!(all.contains(&mineral), "{:?} {mineral:?}", world.class);
        }
    }
}

/// A pickaxe saved and read back is the same pickaxe, of the same head and tier.
#[test]
fn a_pickaxe_comes_back_from_a_save() {
    let mut pack = Pack::default();
    crate::craft::arms::make(&mut pack, Figure::Pickaxe, Mineral::Copper, 1).expect("room");
    let text = toml::to_string(&pack).expect("the pack writes");
    let read: Pack = toml::from_str(&text).expect("the pack reads back");
    assert_eq!(read, pack);
    let item = read.items.last().expect("the pickaxe");
    let build = item.build().expect("it builds");
    assert_eq!(Figure::of(item.intent(), &build), Figure::Pickaxe);
    assert_eq!(build.head.material, Mineral::Copper.material());
    let held = Held(Some(Hold {
        id: item.id,
        intent: item.intent(),
        build,
    }));
    assert_eq!(tool_tier(&held), 2);
}
