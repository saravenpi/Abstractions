//! Tests of the buttons of the detail panel: what each kind of thing offers, and which button
//! is the filled one.

use super::{Act, Deed, Kind, deeds, kind};
use crate::computer::Target;
use crate::map::deeds::Button;
use crate::map::here::Here;
use crate::map::screen::desk::Pick;

/// Returns a Go button that works.
fn go() -> Button {
    Button {
        stop: false,
        enabled: true,
        home: false,
    }
}

/// Returns what the buttons of `list` do, in order.
fn acts(list: &[Deed]) -> Vec<Act> {
    list.iter().map(|deed| deed.act).collect()
}

/// A planet offers its surface, Go and Home, and Go is the filled button.
#[test]
fn a_planet_offers_open_go_and_home() {
    let list = deeds(Kind::Body, Some(go()));
    assert_eq!(acts(&list), [Act::Open, Act::Go, Act::Home]);
    assert_eq!(list[0].words, "Open map");
    assert!(list[1].primary && !list[0].primary);
}

/// While Go cannot work its button stays, dimmed, and the button that opens the place is the
/// filled one. Where Go flies home, the Home button stands for it, filled, under the key that
/// flies home everywhere, so one action never shows two keys.
#[test]
fn a_blocked_go_hands_the_fill_to_open() {
    let blocked = Button {
        enabled: false,
        ..go()
    };
    let list = deeds(Kind::Star, Some(blocked));
    assert!(list[0].primary && !list[1].enabled && !list[1].primary);
    let home = Button { home: true, ..go() };
    let list = deeds(Kind::Body, Some(home));
    assert_eq!(acts(&list), [Act::Open, Act::Home]);
    assert_eq!(list[1].words, "Fly home");
    assert!(list[1].primary && list[1].enabled);
    let held = Button {
        enabled: false,
        ..home
    };
    let list = deeds(Kind::Body, Some(held));
    assert!(!list[1].enabled && list[0].primary);
}

/// The world of a surface offers Go, Home and a pin; a pin offers to be shown, followed,
/// renamed and removed; a mark and a player only to be shown; nothing offers Home.
#[test]
fn each_kind_has_its_buttons() {
    let world = deeds(Kind::World, Some(go()));
    assert_eq!(acts(&world), [Act::Go, Act::Home, Act::Pin]);
    let pin = deeds(Kind::Pin, Some(go()));
    assert_eq!(acts(&pin), [Act::Open, Act::Go, Act::Rename, Act::Remove]);
    assert_eq!(acts(&deeds(Kind::Mark, Some(go()))), [Act::Open]);
    assert_eq!(acts(&deeds(Kind::Friend, None)), [Act::Open]);
    assert_eq!(acts(&deeds(Kind::Nothing, None)), [Act::Home]);
}

/// A route that is flown reads Stop, and Home is offered beside it.
#[test]
fn a_flown_route_reads_stop() {
    let stop = Button {
        stop: true,
        enabled: true,
        home: true,
    };
    let list = deeds(Kind::Body, Some(stop));
    assert_eq!(list[1].words, "Stop");
    assert_eq!(acts(&list), [Act::Open, Act::Go, Act::Home]);
}

/// The kind follows the selection: a pin only while one is selected, the world itself on a
/// surface with nothing selected, and on a chart the row under the cursor.
#[test]
fn the_kind_follows_the_selection() {
    let star = Some(Target::Star(Default::default()));
    assert_eq!(kind(Pick::Row, false, false, star), Kind::Star);
    assert_eq!(kind(Pick::Row, false, false, None), Kind::Nothing);
    assert_eq!(kind(Pick::None, false, false, star), Kind::Nothing);
    assert_eq!(kind(Pick::None, false, true, None), Kind::World);
    assert_eq!(kind(Pick::Pin, true, true, None), Kind::Pin);
    assert_eq!(kind(Pick::Pin, false, true, None), Kind::World);
    assert_eq!(kind(Pick::Mark(Here::Home), false, true, None), Kind::Mark);
    assert_eq!(kind(Pick::Friend(0), false, false, star), Kind::Friend);
}
