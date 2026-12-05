//! The keys of the map screen. The arrows up and down move the selection, the arrows left
//! and right and the digits change the level, and each button of the detail panel has its
//! key. Nothing here pans the map: the pan keys are other keys, so an arrow always does the
//! same thing wherever the pointer is. The page keys scroll the facts, and a line says so
//! while there is more to read.

use bevy::prelude::*;

use super::actions::Doer;
use super::entries::{Entry, chosen};
use super::levels::{self, LEVELS};
use super::offers::Act;
use super::source::Source;
use crate::settings::{Keymap, Persistent, Settings};
use crate::ui::Role;

/// Marks the facts of the detail panel, which the page keys scroll.
#[derive(Component)]
pub struct Facts;

/// Marks the line under the facts that names the keys that scroll them, shown only while the
/// facts are taller than their room.
#[derive(Component)]
pub struct PageHint;

/// The keys that move the selection, with how far each moves it down the list.
pub const MOVES: [(KeyCode, isize); 2] = [(KeyCode::ArrowUp, -1), (KeyCode::ArrowDown, 1)];

/// The keys that change the level, with how many tabs each moves toward the galaxies.
pub const TURNS: [(KeyCode, isize); 2] = [(KeyCode::ArrowLeft, -1), (KeyCode::ArrowRight, 1)];

/// The key of each level, from the surface out.
pub const LEVEL_KEYS: [KeyCode; LEVELS] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
];

/// The key that flies home.
pub const HOME_KEY: KeyCode = KeyCode::KeyH;

/// The key that drops a pin in the middle of the surface map.
pub const PIN_KEY: KeyCode = KeyCode::KeyP;

/// The key that renames the selected pin.
pub const RENAME_KEY: KeyCode = KeyCode::KeyR;

/// The key that goes back to the level before.
pub const BACK_KEY: KeyCode = KeyCode::Backspace;

/// The keys that scroll the facts, with how many lines each scrolls them down.
pub const PAGES: [(KeyCode, f32); 2] = [(KeyCode::PageUp, -6.0), (KeyCode::PageDown, 6.0)];

/// The keys that do what a button of the detail panel does, the Go key aside: it is bound in
/// the settings.
pub const ACTS: [(KeyCode, Act); 6] = [
    (KeyCode::Enter, Act::Open),
    (HOME_KEY, Act::Home),
    (PIN_KEY, Act::Pin),
    (RENAME_KEY, Act::Rename),
    (KeyCode::Delete, Act::Remove),
    (BACK_KEY, Act::Back),
];

/// Returns how far the keys of `table` pressed this frame add up to.
fn pressed<T: Copy + std::iter::Sum>(keys: &ButtonInput<KeyCode>, table: &[(KeyCode, T)]) -> T {
    let hit = table.iter().filter(|(key, _)| keys.just_pressed(*key));
    hit.map(|(_, by)| *by).sum()
}

/// Changes the level on the arrows left and right and on the digits.
fn turn(keys: &ButtonInput<KeyCode>, doer: &mut Doer) {
    let tabs = doer.nav.tabs();
    let at = levels::index(doer.nav.here());
    let by: isize = pressed(keys, &TURNS);
    let stepped = levels::step(&tabs, at, by).filter(|_| by != 0);
    let digit = LEVEL_KEYS.iter().position(|key| keys.just_pressed(*key));
    let jumped = digit.and_then(|level| tabs[level]);
    if let Some(place) = jumped.or(stepped) {
        doer.nav.show(place);
    }
}

/// Runs the keys of the map, unless a search or a name is typed or was just ended: the key
/// that ends it is not also a key of the map. Escape goes back while there is a level to go
/// back to; with none, it closes the map.
pub(super) fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Option<Res<Persistent<Settings>>>,
    mut facts: Query<&mut ScrollPosition, With<Facts>>,
    mut doer: Doer,
) {
    if !doer.typing.is_off() || doer.typing.is_changed() {
        return;
    }
    let by: isize = pressed(&keys, &MOVES);
    if by != 0 {
        doer.step(by);
    }
    turn(&keys, &mut doer);
    let go = settings.map_or(Keymap::default().engage, |held| held.controls.keys.engage);
    let acts = ACTS.iter().filter(|(key, _)| keys.just_pressed(*key));
    let go = keys.just_pressed(go).then_some(Act::Go);
    let back = keys.just_pressed(KeyCode::Escape) && doer.nav.desk.can_go_back();
    let all = acts
        .map(|(_, act)| *act)
        .chain(go)
        .chain(back.then_some(Act::Back));
    for act in all {
        doer.run(act);
    }
    let lines: f32 = pressed(&keys, &PAGES);
    for mut scroll in facts.iter_mut().filter(|_| lines != 0.0) {
        scroll.0.y = (scroll.0.y + lines * Role::Body.line()).max(0.0);
    }
}

/// Shows the line that names the keys that scroll the facts while the facts are taller than
/// their room, and hides it while they fit, so it is there only when it is of use.
pub(super) fn paged(
    facts: Query<&ComputedNode, With<Facts>>,
    mut hints: Query<&mut Node, With<PageHint>>,
) {
    let over = facts
        .iter()
        .any(|view| view.content_size.y > view.size().y + 0.5);
    let wanted = [Display::None, Display::Flex][usize::from(over)];
    for mut node in hints.iter_mut().filter(|node| node.display != wanted) {
        node.display = wanted;
    }
}

/// Scrolls the facts back to their top when another thing is selected, so its first facts
/// are the ones in view.
pub(super) fn rewind(
    source: Source,
    mut facts: Query<&mut ScrollPosition, With<Facts>>,
    mut last: Local<Option<Entry>>,
) {
    let now = chosen(
        source.desk.pick,
        source.board.cursor,
        source.places.selected,
    );
    if *last == now {
        return;
    }
    *last = now;
    for mut scroll in &mut facts {
        scroll.0.y = 0.0;
    }
}
