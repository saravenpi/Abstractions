//! Map tests: what Go offers for a place, the course and the route. Which buttons the detail
//! panel draws from it is tested with the panel, in `crate::map::screen::offers`.

use super::deeds::{Button, offer};
use crate::computer::{Ask, Block, Keys, NO_PLACE, RouteStatus};

/// Returns the names of the default keys.
fn keys() -> Keys {
    Keys {
        rise: "Space".to_string(),
        go: "G".to_string(),
    }
}

/// Returns the question of a card for Mars with the player seated and the route idle, and a
/// trip of about four minutes.
fn base(keys: &Keys) -> Ask<'_> {
    Ask {
        name: "Mars",
        ours: false,
        here: false,
        seated: true,
        status: RouteStatus::Idle,
        eta: Some("about 4 min"),
        keys,
        home: false,
    }
}

/// Without a place the card says how to pick one and has no button. With one it has a button
/// that works while the player sits in the ship and the route is idle, and says to take off
/// while the ship stands on the ground.
#[test]
fn the_offer_without_a_place_and_for_a_ready_ship() {
    let keys = keys();
    let nothing = offer(None);
    assert_eq!(
        (nothing.button, nothing.sentence.as_str()),
        (None, NO_PLACE)
    );
    let go = Button {
        stop: false,
        enabled: true,
        home: false,
    };
    let ready = offer(Some(&base(&keys)));
    assert_eq!(
        (ready.button, ready.sentence.as_str()),
        (Some(go), "About 4 min.")
    );
    let landed = Ask {
        status: RouteStatus::Blocked(Block::Landed),
        ..base(&keys)
    };
    assert_eq!(offer(Some(&landed)).sentence, "Take off first: hold Space.");
}

/// The button reads Stop while the route to the place is flown, and is dim, with its reason,
/// while the player is on foot or the ship stands on the ground.
#[test]
fn the_offer_stops_a_flown_route_and_explains_a_blocked_one() {
    let keys = keys();
    let flown = Ask {
        ours: true,
        status: RouteStatus::InWarp,
        ..base(&keys)
    };
    let stop = Button {
        stop: true,
        enabled: true,
        home: false,
    };
    let warp = offer(Some(&flown));
    assert_eq!(warp.button, Some(stop));
    assert_eq!(warp.sentence, "Warping to Mars. G stops.");
    let on_foot = Ask {
        seated: false,
        ..base(&keys)
    };
    let dim = Button {
        stop: false,
        enabled: false,
        home: false,
    };
    let foot = offer(Some(&on_foot));
    assert_eq!(foot.button, Some(dim));
    assert!(foot.sentence.starts_with("Board your ship first"));
}
