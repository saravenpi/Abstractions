//! Players page: who shares the session, opened from the pause page while joined or hosting.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;

use super::{Menu, Nav};
use crate::net::Players;
use crate::ui::{
    Blurred, Cancels, Icon, Role, Skin, Tone, back, button, empty_state, entry, hints, legend,
    page_body, page_foot, page_frame, page_head, page_status, page_title, rows, scroll_area,
    section, sections, theme,
};

/// Grid columns of the names: room for a name of the most characters a name may have, with its
/// icon.
const COLUMNS: u32 = 6;

/// The keys of the page, shown in its footer after Back.
const HINTS: [(&str, &str); 2] = [("Back", "Enter"), ("Scroll", "Wheel")];

/// Returns the lines of the page: one name each, or nothing when the player is alone.
pub(super) fn lines(players: &Players) -> Vec<String> {
    players.0.iter().map(|(_, name)| name.clone()).collect()
}

/// Returns the status of the page, at the right end of its heading: how many share the session.
pub(super) fn count(players: &Players) -> String {
    match players.0.len() {
        0 => String::new(),
        1 => "1 player with you".to_string(),
        many => format!("{many} players with you"),
    }
}

/// One line: the icon of a player and the name.
fn line(name: String) -> impl Bundle {
    let node = Node {
        width: percent(100),
        min_height: px(theme::ROW_HEIGHT),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(theme::INSET)),
        ..default()
    };
    let named = entry(Icon::User, &name, Role::Body, Tone::Plain);
    (node, children![named])
}

/// The names in one section that scrolls in the height the window leaves.
fn names(players: &Players) -> impl Bundle {
    let node = Node {
        width: px(theme::span(COLUMNS)),
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let listed = (
        rows(),
        Children::spawn(SpawnIter(lines(players).into_iter().map(line))),
    );
    let here = section(Icon::Users, "In this session", listed);
    (
        node,
        children![scroll_area(children![(sections(), children![here])])],
    )
}

/// The Back button under the list, which takes the focus: the page has no other control.
fn leave() -> impl Bundle {
    let node = Node {
        margin: UiRect::top(px(theme::S3)),
        flex_shrink: 0.0,
        ..default()
    };
    let back = button(0, Icon::Back, "Back", Skin::Glass);
    (node, children![(back, Nav::Back, Cancels, AutoFocus)])
}

/// Spawns the page: the names, or why there is none, then Back.
fn spawn(mut commands: Commands, players: Res<Players>) {
    let head = page_head(children![
        page_title("Players"),
        page_status(count(&players))
    ]);
    let foot = page_foot(children![
        (back("Back"), Nav::Back, Cancels),
        legend(hints(&HINTS))
    ]);
    let body = commands.spawn(page_body(FlexDirection::Column)).id();
    match players.0.is_empty() {
        true => {
            let why = "Friends who join this world are listed here.";
            let alone = empty_state(Icon::Users, "Nobody else is here yet", why);
            commands.spawn((alone, ChildOf(body)));
        }
        false => {
            commands.spawn((names(&players), ChildOf(body)));
        }
    }
    commands.spawn((leave(), ChildOf(body)));
    let frame = (page_frame(theme::SCRIM), Blurred);
    let root = commands.spawn((DespawnOnExit(Menu::Players), frame)).id();
    commands.spawn((head, ChildOf(root)));
    commands.entity(body).insert(ChildOf(root));
    commands.spawn((foot, ChildOf(root)));
}

/// Registers the players page.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::Players), spawn);
}
