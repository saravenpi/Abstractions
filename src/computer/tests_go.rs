//! Computer tests: the sentences of the Go card, which name no key, the sentences of the HUD,
//! which name the keys of the flight, and what a press of Go
//! does for each state of the route.

use super::course::{Ask, FLY_HOME, HERE, Press, READY, card_line, hud_line, press};
use super::route::{Block, Keys, RouteStatus, Target};
use crate::universe::Universe;

/// Returns the names of the default keys: the rise key Space and the Go key G.
fn keys() -> Keys {
    Keys {
        rise: "Space".to_string(),
        go: "G".to_string(),
    }
}

/// Returns the question of a card for Mars that is not the course, with the player seated, the
/// route idle and no time to tell.
fn ask() -> Ask<'static> {
    Ask {
        name: "Mars",
        ours: false,
        here: false,
        seated: true,
        status: RouteStatus::Idle,
        eta: None,
        home: false,
    }
}

/// The four reasons the drive may give: on foot, landed, too close to a planet and to a star.
const BLOCKS: [Block; 4] = [
    Block::OnFoot,
    Block::Landed,
    Block::Inside {
        star: false,
        lock: 12,
        tenths: 8,
    },
    Block::Inside {
        star: true,
        lock: 50,
        tenths: 30,
    },
];

/// Every reason the drive cannot take the course is one plain sentence with the fix, and the keys
/// of the flight in the words of the player's bindings. On foot it names no key: the prompt of
/// the hatch does.
#[test]
fn the_block_words_are_the_sentences_of_the_spec() {
    let keys = keys();
    let said = BLOCKS.map(|block| block.words(&keys));
    assert_eq!(
        said,
        [
            "Board your ship first: walk to its hatch.",
            "Take off first: hold Space.",
            "Too close to the planet: fly away from it, then press G.",
            "Too close to the star: fly away from it, then press G.",
        ]
    );
    let rebound = Keys {
        rise: "Up".to_string(),
        go: "Enter".to_string(),
    };
    assert_eq!(Block::OnFoot.words(&rebound), said[0]);
    assert_eq!(Block::Landed.words(&rebound), "Take off first: hold Up.");
}

/// The card of the map says the same reasons with no key at all: no key of the flight works
/// while the map is open.
#[test]
fn the_card_names_no_key() {
    let why = BLOCKS.map(Block::why);
    assert_eq!(
        why,
        [
            "Board your ship first: walk to its hatch.",
            "Take off first.",
            "Too close to the planet: fly away from it first.",
            "Too close to the star: fly away from it first.",
        ]
    );
    assert!(why.iter().all(|line| !line.contains('\u{27E6}')));
}

/// The card says how long the trip takes while Go can start, and why it cannot otherwise, with
/// the player on foot before every other reason.
#[test]
fn the_card_line_says_why_go_cannot_start() {
    let base = ask();
    let timed = Ask {
        eta: Some("about 4 min"),
        ..base
    };
    assert_eq!(card_line(&timed), (true, "About 4 min.".to_string()));
    assert_eq!(card_line(&base), (true, READY.to_string()));
    let here = Ask { here: true, ..base };
    assert_eq!(card_line(&here), (false, HERE.to_string()));
    let landed = RouteStatus::Blocked(Block::Landed);
    let on_foot = Ask {
        seated: false,
        status: landed,
        ..base
    };
    let board = "Board your ship first: walk to its hatch.";
    assert_eq!(card_line(&on_foot), (false, board.to_string()));
    let stuck = Ask {
        status: landed,
        ..base
    };
    assert_eq!(card_line(&stuck), (false, "Take off first.".to_string()));
}

/// While the route to the place is flown, the sentence says what the ship does, and Go stays
/// disabled; the button reads Stop. The card names no key, the HUD names the key that stops the
/// warp. A route to another place does not stop Go for this one.
#[test]
fn the_card_line_follows_the_route() {
    let keys = keys();
    let ours = Ask {
        ours: true,
        ..ask()
    };
    let steps = [
        (RouteStatus::Climbing, "Climbing out of the air."),
        (RouteStatus::Dropping, "Slowing down."),
        (RouteStatus::Aligning(37), "Turning toward Mars."),
        (RouteStatus::Spooling, "Charging the warp drive."),
        (RouteStatus::InWarp, "In warp to Mars."),
        (RouteStatus::Arrived, "Arrived at Mars."),
    ];
    for (status, words) in steps {
        let asked = Ask { status, ..ours };
        assert_eq!(card_line(&asked), (false, words.to_string()), "{status:?}");
    }
    let warp = hud_line("Mars", RouteStatus::InWarp, &keys);
    assert_eq!(warp, "Warping to Mars. G stops.");
    let other = Ask {
        status: RouteStatus::InWarp,
        eta: Some("about 2 min"),
        ..ask()
    };
    assert_eq!(card_line(&other), (true, "About 2 min.".to_string()));
    assert_eq!(hud_line("Mars", RouteStatus::Idle, &keys), "");
}

/// A press of Go sends the ship to the picked place, or to the course when nothing is picked,
/// stops the route that is flown, and does nothing for a player on foot or a blocked drive.
#[test]
fn a_press_of_go_starts_stops_or_does_nothing() {
    let universe = Universe::new(7);
    let (mars, sol) = (
        Target::Body(universe.home()),
        Target::Star(universe.home().star),
    );
    let (idle, warp) = (RouteStatus::Idle, RouteStatus::InWarp);
    let landed = RouteStatus::Blocked(Block::Landed);
    let cases = [
        ((None, None, idle, true), Press::Nothing),
        ((Some(mars), None, idle, true), Press::Go(mars)),
        ((None, Some(mars), idle, true), Press::Go(mars)),
        ((None, Some(mars), warp, true), Press::Stop),
        ((Some(mars), Some(mars), warp, true), Press::Stop),
        ((Some(sol), Some(mars), warp, true), Press::Go(sol)),
        ((Some(mars), None, idle, false), Press::Nothing),
        ((Some(mars), Some(mars), landed, true), Press::Nothing),
        ((Some(mars), Some(mars), warp, false), Press::Stop),
    ];
    for ((pick, course, status, can), wanted) in cases {
        assert_eq!(press(pick, course, status, can), wanted, "{status:?}");
    }
}

/// The card of the home planet offers Fly home to a seated player, on the planet itself too, and
/// asks a player on foot away from it to board first.
#[test]
fn the_home_planet_card_flies_home() {
    let home = Ask {
        home: true,
        here: true,
        ..ask()
    };
    assert_eq!(card_line(&home), (true, FLY_HOME.to_string()));
    let on_foot = Ask {
        seated: false,
        here: false,
        ..home
    };
    assert!(card_line(&on_foot).1.starts_with("Board your ship first"));
}
