//! The search over the list of the map: its key or a click starts it, the letters typed filter
//! the bodies of the level, and Escape clears it.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::computer::{Board, Computer, Typing, type_into};
use crate::ui::{Icon, Line, Role, Tone, frame, icon_slot, key_cap, label, spacer, theme};

/// The key that starts a search.
pub const SEARCH_KEY: KeyCode = KeyCode::Slash;

/// What the search box says while nothing is searched.
pub const SEARCH_HINT: &str = "Search";

/// Marks the search box, a button that starts a search.
#[derive(Component)]
pub struct SearchBox;

/// Marks the words of the search box.
#[derive(Component)]
pub struct SearchText;

/// The search box: a row as high as a control with a lens, the words searched and the key
/// that starts a search.
pub fn search_box() -> impl Bundle {
    let node = Node {
        width: percent(100),
        height: px(theme::ROW_HEIGHT),
        flex_shrink: 0.0,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::horizontal(px(theme::S2)),
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    let words = (SearchText, label(SEARCH_HINT, Role::Small, Tone::Muted));
    let lens = icon_slot(Some(Icon::Search), Tone::Muted);
    (
        SearchBox,
        frame(),
        Line(Role::Small),
        node,
        children![lens, words, spacer(), key_cap(SEARCH_KEY)],
    )
}

/// Applies one pressed key and the `text` it types to the search, and returns true when the
/// search changed. Escape clears it and ends the search. The text is what the layout types,
/// dead keys and AltGr included, so an accent typed in two presses arrives whole.
pub fn edit(filter: &mut String, (key, text): (&Key, &str), typing: &mut Typing) -> bool {
    match key {
        Key::Escape => {
            *typing = Typing::Off;
            !std::mem::take(filter).is_empty()
        }
        Key::Enter => {
            *typing = Typing::Off;
            false
        }
        Key::Backspace => filter.pop().is_some(),
        _ => type_into(filter, text),
    }
}

/// Starts a search on its key, edits it with the keys pressed this frame, ends it on Enter
/// and clears it on Escape. Escape also clears a search left over once typing ended. The list
/// is then built again from its first row. Keys pressed before the screen opened are dropped
/// on the frame it opens.
///
/// The typing is written only when a key is for the search. Writing it marks it changed, and
/// the keys of the map stand down on the frame it changes, so an Escape with nothing to clear
/// must not write it: that Escape is the one that goes back.
pub(super) fn type_filter(
    mut typed: MessageReader<KeyboardInput>,
    (keys, opened): (Res<ButtonInput<KeyCode>>, Res<State<Computer>>),
    mut typing: ResMut<Typing>,
    mut board: ResMut<Board>,
) {
    if opened.is_changed() {
        typed.clear();
        return;
    }
    if typing.is_off() && keys.just_pressed(SEARCH_KEY) {
        *typing = Typing::Search;
        typed.clear();
        return;
    }
    let mut filter = board.filter.clone();
    let mut changed = false;
    for key in typed.read().filter(|key| key.state == ButtonState::Pressed) {
        let left_over = typing.is_off() && key.logical_key == Key::Escape && !filter.is_empty();
        if matches!(*typing, Typing::Search) || left_over {
            let typed = key.text.as_deref().unwrap_or_default();
            changed |= edit(&mut filter, (&key.logical_key, typed), &mut typing);
        }
    }
    if changed {
        (board.filter, board.stale) = (filter, true);
        (board.cursor, board.top) = (0, 0);
    }
}

/// Writes the search box: the search with a caret while it is typed, what was typed after it
/// ended, or the hint while nothing is.
pub(super) fn show_search(
    typing: Res<Typing>,
    board: Res<Board>,
    mut texts: Query<(&mut Text, &mut Tone), With<SearchText>>,
) {
    if !(typing.is_changed() || board.is_changed()) {
        return;
    }
    let (words, tone) = match (&*typing, board.filter.is_empty()) {
        (Typing::Search, _) => (format!("{}_", board.filter), Tone::Plain),
        (_, true) => (SEARCH_HINT.to_string(), Tone::Muted),
        (_, false) => (board.filter.clone(), Tone::Plain),
    };
    for (mut text, mut shown) in &mut texts {
        text.set_if_neq(Text(words.clone()));
        shown.set_if_neq(tone);
    }
}

/// Ends any typing and clears the search, so neither outlives the screen: the keys of the
/// game work again once it closes, and Escape closes it once it opens again. Typing already
/// off is not written, so the keys of the map do not stand down a frame for nothing.
pub(super) fn stop_typing(mut typing: ResMut<Typing>, mut board: ResMut<Board>) {
    typing.set_if_neq(Typing::Off);
    if !board.filter.is_empty() {
        (board.filter, board.stale) = (String::new(), true);
    }
}
