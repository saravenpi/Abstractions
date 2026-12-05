//! Tests of the recipe tracker on the HUD: nothing while no recipe is tracked, then one line per
//! ingredient, and where to get the first missing one on the planet underfoot.

use super::recipe::rows;
use crate::craft::Pack;
use crate::craft::matter::{Stuff, WoodKind};
use crate::universe::PlanetClass;
use crate::world::rocks::stage::worlds;

/// A pack holding three sticks, tracking the copper pickaxe or nothing.
fn pack(tracked: bool) -> Pack {
    let mut pack = Pack::default();
    let stick = Stuff::Wood(WoodKind::Stick);
    pack.add_stack(stick, WoodKind::Stick.material(), 3);
    if tracked {
        pack.book.track("pickaxe_copper");
    }
    pack
}

/// With no recipe tracked the tracker is empty; with the copper pickaxe tracked on a desert, the
/// sticks are met and the copper says from how deep its veins run.
#[test]
fn the_tracker_says_where_the_missing_ore_lies() {
    let desert = worlds()
        .into_iter()
        .find(|w| w.class == PlanetClass::Desert);
    let desert = desert.expect("a desert world");
    assert!(rows(&pack(false), Some(&desert)).is_none());
    let (name, lines) = rows(&pack(true), Some(&desert)).expect("a tracked recipe");
    assert_eq!(name, "Copper pickaxe");
    assert_eq!(lines.len(), 2);
    assert!(
        lines[0].1 && lines[0].0.ends_with("3 / 3"),
        "{:?}",
        lines[0]
    );
    let (words, met) = &lines[1];
    assert!(
        !met && words.ends_with("0 / 3, in veins from 0.6 m down"),
        "{words}"
    );
}
