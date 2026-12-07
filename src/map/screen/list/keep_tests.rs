//! Tests of the list kept in place: its rows stay the same entities while the distances move
//! and a name is typed, none of them is hidden, and only an entry that comes or goes builds
//! the rows anew.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{Said, same_rows};
use crate::computer::tests_rig::{game, run, tap};
use crate::computer::{Board, Typing};
use crate::map::Places;
use crate::map::screen::entries::Entry;
use crate::map::screen::faces::Face;
use crate::map::screen::list::EntryButton;
use crate::universe::Universe;

/// Opens the map of a game seated in the ship of the home planet, with one pin dropped.
fn opened(tag: &str) -> App {
    let mut app = game(tag);
    tap(&mut app, KeyCode::KeyM, None);
    run(&mut app, 5);
    let home = app.world().resource::<Universe>().home();
    let dropped = app
        .world_mut()
        .resource_mut::<Places>()
        .drop(home, DVec3::Y);
    assert_eq!(dropped, Some(0));
    run(&mut app, 3);
    app
}

/// Returns the rows of the list, in the order of their entities.
fn rows(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    let mut rows = world.query_filtered::<Entity, With<EntryButton>>();
    let mut found: Vec<Entity> = rows.iter(world).collect();
    found.sort();
    found
}

/// Returns true when a row of the list, or a text in one, is hidden.
fn hidden(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut rows = world.query_filtered::<&Visibility, With<EntryButton>>();
    let mut texts = world.query_filtered::<&Visibility, With<Said>>();
    let hidden = |seen: &Visibility| *seen == Visibility::Hidden;
    rows.iter(world).any(hidden) || texts.iter(world).any(hidden)
}

/// Returns the names the rows show.
fn names(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut texts = world.query::<(&Said, &Text)>();
    let names = texts
        .iter(world)
        .filter(|(said, _)| matches!(said, Said::Title(_)));
    names.map(|(_, text)| text.0.clone()).collect()
}

/// The distances of the board move every frame and the list stays the same rows, none of
/// them hidden, for more than two refreshes. Typing the name of the pin writes it into the
/// row it already has.
#[test]
fn the_list_keeps_its_rows_while_its_words_change() {
    let mut app = opened("list-keep");
    let before = rows(&mut app);
    assert!(!before.is_empty());
    for _ in 0..80 {
        let mut board = app.world_mut().resource_mut::<Board>();
        board
            .lines
            .iter_mut()
            .for_each(|line| line.distance += 1.0e6);
        run(&mut app, 1);
        assert_eq!(rows(&mut app), before, "the rows were built anew");
        assert!(!hidden(&mut app), "a row was hidden");
    }
    *app.world_mut().resource_mut::<Typing>() = Typing::Name(0, "Zed".to_string());
    run(&mut app, 2);
    assert_eq!(rows(&mut app), before);
    assert!(names(&mut app).iter().any(|name| name == "Zed_"));
}

/// Returns the face of a row of the board at `index` with `fact` at its right end.
fn row(index: usize, fact: &str) -> Face {
    Face {
        entry: Entry::Row(index),
        icon: None,
        title: format!("Row {index}"),
        fact: fact.to_string(),
        inset: false,
        disc: Some(Color::WHITE),
    }
}

/// Rows whose names or facts differ are the same rows; another entry, another disc, another
/// count or another heading are not.
#[test]
fn only_a_new_entry_builds_the_rows_anew() {
    let last = [row(0, "1 km"), row(1, "2 km")];
    let mut now = [row(0, "3 km"), row(1, "4 km")];
    now[1].title = "Renamed".to_string();
    assert!(same_rows(&last, &now));
    assert!(!same_rows(&last, &last[..1]));
    let moved = [row(1, "1 km"), row(0, "2 km")];
    assert!(!same_rows(&last, &moved));
    let tinted = [
        row(0, "1 km"),
        Face {
            disc: None,
            ..row(1, "2 km")
        },
    ];
    assert!(!same_rows(&last, &tinted));
    let head = |title: &str| Face {
        entry: Entry::Head("Pins"),
        title: title.to_string(),
        ..row(0, "")
    };
    assert!(!same_rows(&[head("Pins")], &[head("Places")]));
}
