//! The keys and the clicks of the open screen: Up and Down choose an entry of the open list,
//! Left and Right switch lists, one key skips the current quest step, one goes back to it,
//! and one hides the quest tracker of the HUD. A click chooses a row or a tab, runs an action,
//! or closes the screen.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::foot::{Press, after};
use super::order::{current_place, len, moved};
use super::page::Close;
use super::shelf::{Entry, Tab};
use super::{Journey, List, View};
use crate::journey::progress::Progress;
use crate::journey::quest;
use crate::settings::{GuideHints, Persistent, Settings};

/// The key that skips the current quest step.
pub const SKIP: KeyCode = KeyCode::KeyX;

/// The key that chooses the current quest step.
pub const CURRENT: KeyCode = KeyCode::KeyC;

/// The key that hides and shows the quest tracker of the HUD.
pub const HIDE: KeyCode = KeyCode::KeyH;

/// Moves the choice one entry up or down the open list, held to its ends.
pub(super) fn choose(keys: Res<ButtonInput<KeyCode>>, mut view: ResMut<View>) {
    let by = isize::from(keys.just_pressed(KeyCode::ArrowDown))
        - isize::from(keys.just_pressed(KeyCode::ArrowUp));
    if by == 0 {
        return;
    }
    let next = moved(view.chosen(), by, len(view.list));
    let wanted = view.choose(next);
    view.set_if_neq(wanted);
}

/// Returns the list a key opens from `open`: Left the quests and Right the achievements. Tab
/// is left to the map, which it opens.
pub fn switched(keys: &ButtonInput<KeyCode>, open: List) -> List {
    match (
        keys.just_pressed(KeyCode::ArrowLeft),
        keys.just_pressed(KeyCode::ArrowRight),
    ) {
        (true, false) => List::Quests,
        (false, true) => List::Achievements,
        _ => open,
    }
}

/// Switches lists on Left or Right.
pub(super) fn switch(keys: Res<ButtonInput<KeyCode>>, mut view: ResMut<View>) {
    let list = switched(&keys, view.list);
    let wanted = View { list, ..*view };
    view.set_if_neq(wanted);
}

/// Runs `press`: skips the current step or goes back to it, and moves the view with it. The
/// tracker lives in the settings and is flipped on its own.
pub fn run(press: Press, view: &mut View, progress: &mut Progress) {
    let before = current_place(progress);
    if press == Press::Skip {
        quest::skip(progress);
    }
    *view = after(press, *view, (before, current_place(progress)));
}

/// Hides the quest tracker of the HUD when it shows, and brings it back briefly when it is hidden.
fn flip(settings: &mut Persistent<Settings>) {
    let next = |hints: GuideHints| match hints {
        GuideHints::Never => GuideHints::Briefly,
        _ => GuideHints::Never,
    };
    if let Err(error) = settings.update(|s| s.gameplay.guide_hints = next(s.gameplay.guide_hints)) {
        warn!("could not save the settings: {error}");
    }
}

/// Runs the action of each key pressed.
pub(super) fn acts(
    keys: Res<ButtonInput<KeyCode>>,
    (mut view, mut progress): (ResMut<View>, ResMut<Progress>),
    settings: Option<ResMut<Persistent<Settings>>>,
) {
    for (key, press) in [(SKIP, Press::Skip), (CURRENT, Press::Current)] {
        if keys.just_pressed(key) {
            run(press, &mut view, &mut progress);
        }
    }
    if let Some(mut settings) = settings.filter(|_| keys.just_pressed(HIDE)) {
        flip(&mut settings);
    }
}

/// What a click can reach: the rows, the tabs, the actions and the close action.
type Targets<'w, 's> = (
    Query<'w, 's, &'static Entry>,
    Query<'w, 's, &'static Tab>,
    Query<'w, 's, &'static Press>,
    Query<'w, 's, (), With<Close>>,
);

/// Chooses the row or the tab a click activates, runs its action, or closes the screen.
pub(super) fn pick(
    event: On<Activate>,
    (entries, tabs, presses, close): Targets,
    (mut view, mut progress): (ResMut<View>, ResMut<Progress>),
    settings: Option<ResMut<Persistent<Settings>>>,
    mut next: ResMut<NextState<Journey>>,
) {
    let hit = event.entity;
    if let Ok(Entry(place)) = entries.get(hit) {
        let wanted = view.choose(*place);
        view.set_if_neq(wanted);
    }
    if let Ok(Tab(list)) = tabs.get(hit) {
        let wanted = View {
            list: *list,
            ..*view
        };
        view.set_if_neq(wanted);
    }
    match presses.get(hit) {
        Ok(Press::Tracker) => settings.into_iter().for_each(|mut s| flip(&mut s)),
        Ok(press) => run(*press, &mut view, &mut progress),
        Err(_) => {}
    }
    if close.contains(hit) {
        next.set(Journey::Closed);
    }
}
