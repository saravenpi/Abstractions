//! Tests of what the left mouse button does on a rock, a tree or the ground: bare hands, a slung
//! tool, a pickaxe and a hammer break; an axe chops a tree; a drawn weapon swings and a gun fires.

use super::pick::hold::breaks;
use super::pick::tier::{Breaker, breaker};
use crate::craft::arms::form_of;
use crate::craft::build::Figure;
use crate::craft::matter::Mineral;
use crate::craft::wield::{Held, Hold};

/// Returns a hand holding the catalogue tool of `figure` with a flint head.
fn holding(figure: Figure) -> Held {
    let form = form_of(figure).expect("a catalogue tool");
    let build = form.build(Mineral::Flint).expect("the tool builds");
    assert_eq!(Figure::of(form.intent, &build), figure);
    Held(Some(Hold {
        id: 1,
        intent: form.intent,
        build,
    }))
}

/// Bare hands break, chop and dig, and so does any tool while it is slung on the back.
#[test]
fn bare_hands_break() {
    for tree in [false, true] {
        assert!(breaks(&Held::default(), (false, false), tree));
        assert!(breaks(&Held::default(), (true, false), tree));
        assert!(breaks(&holding(Figure::Spear), (false, false), tree));
    }
}

/// A drawn pickaxe or hammer breaks anything; a drawn axe chops a tree and swings at a rock.
#[test]
fn mining_tools_break() {
    for figure in [Figure::Pickaxe, Figure::Hammer] {
        let held = holding(figure);
        assert!(breaks(&held, (true, false), false) && breaks(&held, (true, false), true));
    }
    let axe = holding(Figure::Axe);
    assert!(breaks(&axe, (true, false), true));
    assert!(!breaks(&axe, (true, false), false));
}

/// A drawn weapon swings, whatever it is aimed at, and a gun in the hand fires.
#[test]
fn weapons_swing_and_guns_fire() {
    for figure in [
        Figure::Spear,
        Figure::Knife,
        Figure::Blade,
        Figure::Maul,
        Figure::Club,
    ] {
        let held = holding(figure);
        assert!(!breaks(&held, (true, false), false), "{figure:?}");
        assert!(!breaks(&held, (true, false), true), "{figure:?}");
    }
    assert!(!breaks(&Held::default(), (false, true), false));
}

/// The tools that have a dig mode and a mining tier are the ones the button breaks with when drawn:
/// the HUD never offers a dig mode for a tool that swings.
#[test]
fn the_dig_tools_are_the_tools_that_break() {
    for figure in Figure::ALL {
        let held = holding(figure);
        let digs = matches!(breaker(&held), Breaker::Pick | Breaker::Hammer);
        assert_eq!(digs, breaks(&held, (true, false), false), "{figure:?}");
    }
}
