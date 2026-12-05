//! Computer tests: the filter and the order of the list, alone and typed into the open map.
//! The look of a row is tested with the list of the map, `crate::map::screen::faces`.

use bevy::prelude::*;

use super::empty::{NOTHING, empty};
use super::sift::{FILTER_CHARS, arrange, matches, type_into};
use super::tests_rig::{game, run, tap};
use super::*;
use crate::universe::{GalaxyId, Universe};

/// Returns a row named `title`, `distance` metres away.
fn line(title: &str, distance: f64) -> Line {
    Line {
        title: title.to_string(),
        detail: String::new(),
        target: Target::Galaxy(GalaxyId::default()),
        distance,
        visited: false,
        at: default(),
    }
}

/// The filter keeps the rows whose name holds it, whatever the case, and the order by name
/// sorts them from A to Z while the default order leaves them as built.
#[test]
fn the_filter_narrows_the_rows_and_the_order_sorts_them() {
    let rows = || {
        vec![
            line("Varena", 0.0),
            line("Kolva (home)", 5.0),
            line("arko", 9.0),
        ]
    };
    let names = |lines: Vec<Line>| lines.into_iter().map(|line| line.title).collect::<Vec<_>>();
    assert_eq!(
        names(arrange(rows(), "", Sort::Near)),
        ["Varena", "Kolva (home)", "arko"]
    );
    assert_eq!(
        names(arrange(rows(), "", Sort::Name)),
        ["arko", "Kolva (home)", "Varena"]
    );
    assert_eq!(
        names(arrange(rows(), "KO", Sort::Near)),
        ["Kolva (home)", "arko"]
    );
    assert_eq!(
        names(arrange(rows(), "ko", Sort::Name)),
        ["arko", "Kolva (home)"]
    );
    assert!(arrange(rows(), "zz", Sort::Near).is_empty());
    assert!(matches("Varena", "") && matches("Varena", "REN") && !matches("Varena", "x"));
    assert_eq!(Sort::default(), Sort::Near);
}

/// Every printable character is typed into the filter, digits and spaces included, in lower
/// case and up to its length, and control characters are not. The list says what to do when
/// nothing is left. It replaces the rule that kept digits out of the filter for the level keys:
/// those keys now stand down while the search is typed.
#[test]
fn the_filter_takes_printable_characters_and_the_empty_list_says_why() {
    let mut filter = String::new();
    assert!(type_into(&mut filter, "K") && type_into(&mut filter, "o"));
    assert!(type_into(&mut filter, "0") && type_into(&mut filter, " "));
    assert!(!type_into(&mut filter, "\t") && !type_into(&mut filter, "\u{8}"));
    assert_eq!(filter, "ko0 ");
    assert!(type_into(&mut filter, "abcdefghijklmnopqrstuvwxyz"));
    assert_eq!(filter.chars().count(), FILTER_CHARS);
    assert!(!type_into(&mut filter, "z"));
    assert_eq!(empty(0, ""), NOTHING);
    assert_eq!(
        empty(0, "zz"),
        "No place is called \"zz\". Press \u{27E6}Esc\u{27E7} to clear the search."
    );
    assert_eq!(empty(3, "zz"), "");
}

/// A search left over once typing went elsewhere, as after naming a favourite, is cleared by
/// Escape, and the next Escape closes the map.
#[test]
fn escape_clears_a_search_left_over() {
    let mut app = game("leftover");
    tap(&mut app, KeyCode::Tab, None);
    run(&mut app, 5);
    tap(&mut app, KeyCode::Slash, None);
    tap(&mut app, KeyCode::KeyK, Some("k"));
    *app.world_mut().resource_mut::<Typing>() = Typing::Off;
    run(&mut app, 2);
    let open = |app: &App| *app.world().resource::<State<Computer>>().get() == Computer::Open;
    assert_eq!(app.world().resource::<Board>().filter, "k");
    tap(&mut app, KeyCode::Escape, None);
    assert!(open(&app) && app.world().resource::<Board>().filter.is_empty());
    tap(&mut app, KeyCode::Escape, None);
    run(&mut app, 2);
    assert!(!open(&app));
}

/// Searches the open panel for the first word of the home planet's generated name, and checks
/// that the list keeps the rows that hold it, the home planet among them.
fn search_home(app: &mut App) {
    let universe = *app.world().resource::<Universe>();
    let home = universe.planet(universe.home()).name;
    let word: String = home.chars().take_while(|c| c.is_alphabetic()).collect();
    let before = app.world().resource::<Board>().clone();
    tap(app, KeyCode::Slash, None);
    for letter in word.chars() {
        tap(app, KeyCode::KeyA, Some(&letter.to_string()));
    }
    let board = app.world().resource::<Board>().clone();
    let wanted = arrange(before.lines, &word, before.sort).len();
    assert_eq!(
        (board.filter, board.lines.len()),
        (word.to_lowercase(), wanted)
    );
    assert!(board.lines.iter().any(|line| line.title.starts_with(&home)));
}

/// The search key starts a search, typing then narrows the list, Backspace widens it again,
/// and Escape clears the search before it closes the map.
#[test]
fn typing_in_the_panel_filters_the_list() {
    let mut app = game("filter");
    tap(&mut app, KeyCode::Tab, None);
    run(&mut app, 5);
    let rows = |app: &App| app.world().resource::<Board>().lines.len();
    let open = |app: &App| *app.world().resource::<State<Computer>>().get() == Computer::Open;
    let all = rows(&app);
    assert!(all > 2);
    search_home(&mut app);
    tap(&mut app, KeyCode::Backspace, None);
    for (code, letter) in [
        (KeyCode::KeyZ, "z"),
        (KeyCode::KeyQ, "q"),
        (KeyCode::KeyZ, "z"),
    ] {
        tap(&mut app, code, Some(letter));
    }
    assert_eq!(rows(&app), 0);
    tap(&mut app, KeyCode::Escape, None);
    assert!(open(&app) && rows(&app) == all);
    assert!(app.world().resource::<Board>().filter.is_empty());
    tap(&mut app, KeyCode::Escape, None);
    run(&mut app, 2);
    assert!(!open(&app));
}
