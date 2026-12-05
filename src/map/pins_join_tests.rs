//! Tests of the one name the player and the ship share while they stand together on the map.

use bevy::prelude::*;

use super::{AT_SHIP, TOGETHER, joined, together};
use crate::map::pins_draw::Dress;
use crate::ui::{Icon, theme};

/// Returns the look of a marker with `icon` and `name`.
fn look(icon: Icon, name: &str) -> Dress<'_> {
    Dress {
        icon,
        fill: theme::TEXT,
        name,
    }
}

/// The player and the ship share one name only while both are drawn closer than a name is
/// wide.
#[test]
fn the_two_share_a_name_only_when_close() {
    let me = Some(Vec2::new(300.0, 200.0));
    let near = Some(Vec2::new(300.0 + TOGETHER - 1.0, 200.0));
    let far = Some(Vec2::new(300.0 + TOGETHER, 200.0));
    assert!(together(me, near));
    assert!(!together(me, far));
    assert!(!together(me, None) && !together(None, near));
}

/// While they share a name the player says both and the ship says nothing, each keeping its
/// icon. Another marker, and every marker when they are apart, keeps its name.
#[test]
fn the_player_says_both_and_the_ship_nothing() {
    let (me, ship, home) = (
        look(Icon::User, "You"),
        look(Icon::ShipParked, "Ship"),
        look(Icon::Home, "Home"),
    );
    let pair = Some((0, 2));
    assert_eq!(joined(me, 0, pair), look(Icon::User, AT_SHIP));
    assert_eq!(joined(ship, 2, pair), look(Icon::ShipParked, ""));
    assert_eq!(joined(home, 1, pair), home);
    assert_eq!(joined(me, 0, None), me);
    assert_eq!(joined(ship, 2, None), ship);
}
