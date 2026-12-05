//! Tests of the screen driven by its keys and its clicks: the arrows move the choice and keep
//! the chosen row in view, Left and Right switch lists, a locked achievement says what opens it
//! in its row and in the panel, a click chooses a row or skips the current step, and the screen
//! shows three keys at most.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::foot::Press;
use super::order::achievements;
use super::page::Holder;
use super::rig::{app, count, holder, row, tap, texts};
use super::shelf::Entry;
use super::{List, View};
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};
use crate::ui::{KeyName, Reveal, Selected, spell};

/// Returns the place of the one row marked to be brought into view, and whether it is chosen.
fn revealed(app: &mut App) -> (usize, bool) {
    let mut marked = app
        .world_mut()
        .query_filtered::<(&Entry, &Selected), With<Reveal>>();
    let found: Vec<(usize, bool)> = marked
        .iter(app.world())
        .map(|(entry, chosen)| (entry.0, chosen.0))
        .collect();
    assert_eq!(found.len(), 1, "one row is brought into view");
    found[0]
}

/// Down and Up move the choice one row, held to the ends of the list, and the chosen row is the
/// one brought into view after each move.
#[test]
fn the_arrows_move_the_choice_and_keep_it_in_view() {
    let mut app = app(Progress::default());
    assert_eq!(revealed(&mut app), (0, true));
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(app.world().resource::<View>().quest, 0);
    for _ in 0..3 {
        tap(&mut app, KeyCode::ArrowDown);
    }
    assert_eq!(app.world().resource::<View>().quest, 3);
    assert_eq!(revealed(&mut app), (3, true));
    for _ in 0..quest::CHAIN.len() + 2 {
        tap(&mut app, KeyCode::ArrowDown);
    }
    let last = quest::CHAIN.len() - 1;
    assert_eq!(revealed(&mut app), (last, true));
}

/// Right opens the achievements, which list every achievement once, and Left the quests again;
/// each list keeps its own choice.
#[test]
fn left_and_right_switch_lists() {
    let mut app = app(Progress::default());
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(app.world().resource::<View>().list, List::Achievements);
    let mut rows = app.world_mut().query::<&Entry>();
    assert_eq!(rows.iter(app.world()).count(), tree::len());
    assert_eq!(revealed(&mut app), (0, true));
    tap(&mut app, KeyCode::ArrowLeft);
    assert_eq!(app.world().resource::<View>().list, List::Quests);
    assert_eq!(revealed(&mut app), (1, true));
}

/// A locked achievement says what it needs in its row, by name, and the panel says it is
/// locked and what to do first.
#[test]
fn a_locked_entry_says_what_opens_it() {
    let mut app = app(Progress::default());
    let order = achievements();
    let place = order
        .iter()
        .position(|at| tree::at(*at).is_some_and(|node| !node.needs.is_empty()))
        .expect("a node with a need");
    let node = tree::at(order[place]).unwrap();
    let need = tree::find(node.needs[0]).unwrap().name;
    *app.world_mut().resource_mut::<View>() = View {
        list: List::Achievements,
        node: place,
        ..View::default()
    };
    app.update();
    let line = row(&mut app, place);
    let said = texts(app.world(), line);
    assert!(
        said.iter()
            .any(|words| words.starts_with("Needs ") && words.contains(need))
    );
    let body = holder(&mut app, Holder::Body);
    let said = texts(app.world(), body);
    assert!(
        said.iter()
            .any(|words| words.starts_with("Locked.") && words.contains(need))
    );
}

/// A click on a row chooses it, and a click on the skip action skips the current step and moves
/// the choice of the quests along with it.
#[test]
fn a_click_chooses_a_row_or_skips_the_step() {
    let mut app = app(Progress::default());
    let target = row(&mut app, 4);
    app.world_mut().trigger(Activate { entity: target });
    app.update();
    assert_eq!(app.world().resource::<View>().quest, 4);
    let first = row(&mut app, 0);
    app.world_mut().trigger(Activate { entity: first });
    app.update();
    let mut skips = app.world_mut().query::<(Entity, &Press)>();
    let skip = skips
        .iter(app.world())
        .find(|(_, press)| **press == Press::Skip);
    let skip = skip.map(|(entity, _)| entity).expect("the skip action");
    app.world_mut().trigger(Activate { entity: skip });
    app.update();
    let progress = app.world().resource::<Progress>();
    assert!(progress.skipped.contains(quest::CHAIN[0].node));
    assert_eq!(app.world().resource::<View>().quest, 1);
}

/// The screen shows three keycaps at most, with the current step chosen in the quests: the
/// step in the goal and in the panel, and the key that closes. No tab, action or legend shows
/// one.
#[test]
fn the_screen_shows_three_keys_at_most() {
    let mut app = app(Progress::default());
    app.add_systems(Update, spell);
    app.update();
    app.update();
    let shown = count::<KeyName>(&mut app);
    assert!((1..=3).contains(&shown), "{shown} keycaps");
}
