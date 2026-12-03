//! Tests of the rules of the screen that need no drawing: when it opens and closes, the view it
//! opens on, how the arrows move the choice, and where an action leaves the view.

use super::foot::{Press, after, away};
use super::open::{next_state, opening};
use super::order::{len, moved};
use super::{Journey, List, View};
use crate::journey::progress::Progress;
use crate::journey::quest;

/// The screen opens on its key where it can, and closes on its key, on Escape, or as soon as
/// it cannot be open.
#[test]
fn the_key_opens_and_the_key_or_escape_closes() {
    assert_eq!(next_state(false, true, (true, false)), Some(Journey::Open));
    assert_eq!(next_state(false, false, (true, false)), None);
    assert_eq!(next_state(false, true, (false, true)), None);
    assert_eq!(next_state(true, true, (true, false)), Some(Journey::Closed));
    assert_eq!(next_state(true, true, (false, true)), Some(Journey::Closed));
    assert_eq!(
        next_state(true, false, (false, false)),
        Some(Journey::Closed)
    );
    assert_eq!(next_state(true, true, (false, false)), None);
}

/// A move is held to the first and the last entry of its list.
#[test]
fn a_move_is_held_to_the_list() {
    assert_eq!(moved(0, -1, 5), 0);
    assert_eq!(moved(0, 1, 5), 1);
    assert_eq!(moved(4, 1, 5), 4);
    assert_eq!(moved(3, -2, 5), 1);
    assert_eq!(moved(0, 1, 0), 0);
}

/// Each list keeps its own choice: choosing in one leaves the other as it was.
#[test]
fn each_list_keeps_its_choice() {
    let view = View::default().choose(3);
    assert_eq!((view.quest, view.node, view.chosen()), (3, 0, 3));
    let view = View {
        list: List::Achievements,
        ..view
    }
    .choose(5);
    assert_eq!((view.quest, view.node, view.chosen()), (3, 5, 5));
}

/// The screen opens on the current step of the quests, and keeps a choice that no longer fits
/// its list inside it.
#[test]
fn the_screen_opens_on_the_current_step() {
    let mut progress = Progress::default();
    progress.done.insert(quest::CHAIN[0].node.to_string());
    let far = View {
        list: List::Achievements,
        quest: 0,
        node: 9999,
    };
    let view = opening(&progress, far);
    assert_eq!(view.list, List::Achievements);
    assert_eq!(view.quest, 1);
    assert_eq!(view.node, len(List::Achievements) - 1);
}

/// Going to the current step opens the quests on it; a skip moves the choice only when it was
/// on the step skipped; with no current step nothing moves.
#[test]
fn an_action_moves_the_view_with_the_step() {
    let elsewhere = View {
        list: List::Achievements,
        quest: 6,
        node: 2,
    };
    let gone = after(Press::Current, elsewhere, (Some(1), Some(1)));
    assert_eq!((gone.list, gone.quest, gone.node), (List::Quests, 1, 2));
    let on = View::default().choose(1);
    assert_eq!(after(Press::Skip, on, (Some(1), Some(2))).quest, 2);
    assert_eq!(after(Press::Skip, elsewhere, (Some(1), Some(2))).quest, 6);
    assert_eq!(after(Press::Current, elsewhere, (None, None)), elsewhere);
}

/// The panel offers to go to the current step only while another entry is chosen.
#[test]
fn the_panel_offers_the_current_step_when_away() {
    let progress = Progress::default();
    assert!(!away(&View::default(), &progress));
    assert!(away(&View::default().choose(2), &progress));
    let other = View {
        list: List::Achievements,
        ..View::default()
    };
    assert!(away(&other, &progress));
}
