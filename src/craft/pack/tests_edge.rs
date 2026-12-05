//! Tests of the edge of a made tool: it is dull once it has taken the blows of its life, dressing
//! it takes one unit of the mineral of its head, and a blunt head never dulls.

use crate::craft::build::{Figure, Joint};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::Pack;
use crate::craft::stage::{armed, earth};

/// Returns a pack that holds the catalogue weapon of `figure` with a head of `head` whose edge
/// took `blows` blows, and `ore` units of that mineral, with the id of the weapon.
fn carrying(figure: Figure, head: Mineral, (blows, ore): (u16, u16)) -> (Pack, u32) {
    let mut pack = Pack::default();
    let id = armed(&mut pack, figure, head);
    assert_eq!(
        pack.add_stack(Stuff::Mineral(head), head.material(), ore),
        ore
    );
    pack.items[0].recipe.wear.0[Joint::Edge as usize] = blows;
    (pack, id)
}

/// A basalt sword is sharp at 63 blows and dull at 64. Dressed, it is fresh again and one unit of
/// basalt is gone; a fresh edge takes no dressing and no stone.
#[test]
fn a_basalt_sword_dulls_at_its_life_and_a_dressed_one_is_fresh() {
    let (sharp, id) = carrying(Figure::Blade, Mineral::Basalt, (63, 0));
    assert!(sharp.item(id).is_some_and(|item| !item.dull(&earth())));
    let (mut pack, id) = carrying(Figure::Blade, Mineral::Basalt, (64, 2));
    let item = pack.item(id).expect("the sword is kept");
    assert!(item.dull(&earth()) && item.worn(&earth()) == Some(1.0));
    assert!(pack.dress(id, &earth()).is_ok());
    let item = pack.item(id).expect("the sword is kept");
    assert!(!item.dull(&earth()) && item.worn(&earth()) == Some(0.0));
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Basalt)), 1);
    assert!(pack.dress(id, &earth()).is_err());
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Basalt)), 1);
}

/// Without a unit of the mineral of its head a dull edge stays dull, and the refusal names the
/// mineral.
#[test]
fn dressing_takes_the_mineral_of_the_head() {
    let (mut pack, id) = carrying(Figure::Blade, Mineral::Basalt, (64, 0));
    let why = pack
        .dress(id, &earth())
        .expect_err("no basalt to dress with");
    assert!(why.contains("1 basalt"), "{why}");
    assert!(pack.item(id).is_some_and(|item| item.dull(&earth())));
}

/// A maul has no edge: it never dulls, shows no condition and takes no dressing.
#[test]
fn a_maul_never_dulls() {
    let (mut pack, id) = carrying(Figure::Maul, Mineral::Basalt, (u16::MAX, 1));
    let item = pack.item(id).expect("the maul is kept");
    assert!(!item.dull(&earth()) && item.worn(&earth()).is_none());
    assert!(pack.dress(id, &earth()).is_err());
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Basalt)), 1);
}

/// The most brittle edge is no blade that is dull before its first cut: an obsidian knife cuts
/// seven times and is dull at the eighth blow.
#[test]
fn an_obsidian_edge_lasts_the_floor() {
    let (sharp, id) = carrying(Figure::Knife, Mineral::Obsidian, (7, 0));
    assert!(sharp.item(id).is_some_and(|item| !item.dull(&earth())));
    let (dull, id) = carrying(Figure::Knife, Mineral::Obsidian, (8, 0));
    assert!(dull.item(id).is_some_and(|item| item.dull(&earth())));
}

/// A pack saved by 0.17 loads with fresh edges; one saved by 0.18 keeps its count.
#[test]
fn a_pack_from_before_edges_loads_sharp() {
    for (version, kept) in [("0.17.0", 0), ("", 0), ("0.18.0", 64), ("1.2.0", 64)] {
        let (mut pack, _) = carrying(Figure::Blade, Mineral::Basalt, (64, 0));
        pack.sharpen_older(version);
        assert_eq!(
            pack.items[0].recipe.wear.0[Joint::Edge as usize],
            kept,
            "{version}"
        );
    }
}
