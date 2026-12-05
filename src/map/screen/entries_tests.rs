//! Tests of the list of the map: its order at each level, and where the arrows move.

use super::{Counts, Entry, HERE, PINS, PLACES, PLAYERS, Why, chosen, entries, step};
use crate::map::here::Here;
use crate::map::screen::desk::Pick;

/// A chart lists its bodies first, then the marks, the pins and, in a session, the players.
#[test]
fn a_chart_lists_its_bodies_first() {
    let list = entries(Counts {
        rows: Some(2),
        pins: 1,
        friends: 1,
        session: true,
    });
    let wanted = [
        Entry::Head(PLACES),
        Entry::Row(0),
        Entry::Row(1),
        Entry::Head(HERE),
        Entry::Mark(Here::You),
        Entry::Mark(Here::Home),
        Entry::Mark(Here::Ship),
        Entry::Head(PINS),
        Entry::Pin(0),
        Entry::Head(PLAYERS),
        Entry::Friend(0),
    ];
    assert_eq!(list, wanted);
}

/// A surface lists no body, every empty group says so, and the players show only in a
/// session or when one is met.
#[test]
fn a_surface_starts_with_the_marks() {
    let alone = entries(Counts::default());
    assert_eq!(alone[0], Entry::Head(HERE));
    assert_eq!(alone.last(), Some(&Entry::Empty(Why::NoPin)));
    assert!(!alone.contains(&Entry::Head(PLAYERS)));
    let session = entries(Counts {
        session: true,
        ..Counts::default()
    });
    assert_eq!(session.last(), Some(&Entry::Empty(Why::Alone)));
    let searched = entries(Counts {
        rows: Some(0),
        ..Counts::default()
    });
    assert_eq!(searched[1], Entry::Empty(Why::NoPlace));
}

/// The arrows skip the headings and the notes, cross from one group to the next, and stop at
/// both ends. With nothing selected, down starts at the top and up at the bottom.
#[test]
fn the_arrows_cross_the_groups() {
    let list = entries(Counts {
        rows: Some(2),
        pins: 0,
        friends: 0,
        session: false,
    });
    assert_eq!(step(&list, None, 1), Some(Entry::Row(0)));
    assert_eq!(step(&list, None, -1), Some(Entry::Mark(Here::Ship)));
    let you = Entry::Mark(Here::You);
    assert_eq!(step(&list, Some(Entry::Row(1)), 1), Some(you));
    assert_eq!(step(&list, Some(you), -1), Some(Entry::Row(1)));
    assert_eq!(step(&list, Some(Entry::Row(0)), -1), Some(Entry::Row(0)));
    let ship = Entry::Mark(Here::Ship);
    assert_eq!(step(&list, Some(ship), 5), Some(ship));
    assert_eq!(step(&[], None, 1), None);
}

/// One thing is selected at a time: the row under the cursor, the selected pin, a mark or a
/// player.
#[test]
fn one_entry_is_the_selected_one() {
    assert_eq!(chosen(Pick::None, 3, Some(1)), None);
    assert_eq!(chosen(Pick::Row, 3, Some(1)), Some(Entry::Row(3)));
    assert_eq!(chosen(Pick::Pin, 3, Some(1)), Some(Entry::Pin(1)));
    assert_eq!(chosen(Pick::Pin, 3, None), None);
    let home = Pick::Mark(Here::Home);
    assert_eq!(chosen(home, 0, None), Some(Entry::Mark(Here::Home)));
    assert_eq!(chosen(Pick::Friend(2), 0, None), Some(Entry::Friend(2)));
}
