//! Moveset tests: each hand weapon plays the melee family of `crate::avatar::strike::moves` its
//! figure fights like, whose tables time and power every move: 1 knife, 2 sword, 3 greatsword,
//! 4 spear, 5 axe, 6 hammer.

use super::{Family, moveset_of};
use crate::craft::build::Figure;

/// Every figure names the family it fights like: a glaive swings as a greatsword, a javelin stabs
/// as a spear, a maul, a club and a pickaxe smash as a hammer.
#[test]
fn every_figure_plays_its_family() {
    let table = [
        (Figure::Knife, 1),
        (Figure::Blade, 2),
        (Figure::Greatsword, 3),
        (Figure::Glaive, 3),
        (Figure::Spear, 4),
        (Figure::Javelin, 4),
        (Figure::Axe, 5),
        (Figure::Hammer, 6),
        (Figure::Maul, 6),
        (Figure::Club, 6),
        (Figure::Pickaxe, 6),
    ];
    assert_eq!(table.len(), Figure::ALL.len());
    for (figure, moveset) in table {
        assert_eq!(moveset_of(Family::Hand(figure)), moveset, "{figure:?}");
    }
}
