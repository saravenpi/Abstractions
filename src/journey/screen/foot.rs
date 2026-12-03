//! The actions of the screen, each with its key: skip the current step, go back to it, and hide
//! or show the quest tracker of the HUD. The panel pins its actions at its bottom, under the
//! part that scrolls, so they stay in view whatever the panel holds.

use bevy::prelude::*;

use super::hands::{CURRENT, HIDE};
use super::order::current_place;
use super::{List, View};
use crate::journey::progress::Progress;
use crate::ui::{Icon, Tone, action, theme};

/// What an action of the screen does when it is clicked or its key is pressed.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// Skips the current quest step.
    Skip,
    /// Chooses the current quest step in the list of quests.
    Current,
    /// Hides or shows the quest tracker of the HUD.
    Tracker,
}

/// Returns the view after `press`, given the place of the current step `before` and after it:
/// going to the current step opens the quests on it, and a skip moves the choice of the quests
/// along with the step when it was on the step skipped.
pub fn after(press: Press, view: View, (before, now): (Option<usize>, Option<usize>)) -> View {
    let Some(now) = now else {
        return view;
    };
    match press {
        Press::Current => View {
            list: List::Quests,
            quest: now,
            ..view
        },
        Press::Skip if before == Some(view.quest) => View { quest: now, ..view },
        _ => view,
    }
}

/// Returns true when the panel offers to go to the current step: there is one and it is not
/// the entry chosen.
pub fn away(view: &View, progress: &Progress) -> bool {
    let now = current_place(progress);
    now.is_some() && (view.list, Some(view.quest)) != (List::Quests, now)
}

/// Writes the actions of the panel: go to the current step while another entry is chosen, the
/// primary action then, and hide or show the tracker, as `tracker` says it is shown.
pub fn write(parent: &mut ChildSpawnerCommands, progress: &Progress, view: &View, tracker: bool) {
    let row = Node {
        width: percent(100),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S3),
        row_gap: px(theme::S1),
        ..default()
    };
    let shown = away(view, progress);
    let words = ["Show tracker", "Hide tracker"][usize::from(tracker)];
    let look = [Icon::Eye, Icon::EyeOff][usize::from(tracker)];
    parent.spawn(row).with_children(|row| {
        if shown {
            let go = action(Icon::Route, "Current step", CURRENT, Tone::Accent);
            row.spawn((Press::Current, go));
        }
        row.spawn((Press::Tracker, action(look, words, HIDE, Tone::Plain)));
    });
}
