//! Players page: who shares the session, opened from the pause page while joined or hosting, with
//! how loud each voice is and whether it is muted, kept by name in the settings.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;

use super::{Menu, Nav};
use crate::net::Players;
use crate::settings::{PEER_MAX, Peers, Persistent, Settings};
use crate::ui::{
    Blurred, Cancels, Edited, Icon, Skin, Stepper, Value, back, button, empty_state, hints, legend,
    page_body, page_foot, page_frame, page_head, page_status, page_title, rows, scroll_area,
    section, sections, stepper, theme, toggle,
};

/// Grid columns of the rows: as wide as the rows of the options.
const COLUMNS: u32 = 8;

/// Steps of the volume of a voice, in percent.
const VOLUME_STEP: i32 = 10;

/// Marks a row that sets the voice of the player of that name.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
struct VoiceOf(String);

/// The keys of the page, shown in its footer after Back.
const HINTS: [(&str, &str); 2] = [("Back", "Esc"), ("Scroll", "Wheel")];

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

/// The two rows of one player: the volume of the voice, by name, then its mute.
fn line((name, peers): (String, &Peers)) -> impl Bundle + use<> {
    let peer = peers.of(&name);
    let level = (peer.volume * 100.0).round() as i32;
    let most = (PEER_MAX * 100.0) as i32;
    let volume = Stepper::range(level, 0, most).by(VOLUME_STEP, "%");
    let mute = format!("Mute {name}");
    let node = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        ..default()
    };
    (
        node,
        children![
            (stepper(0, Icon::User, &name, volume), VoiceOf(name.clone())),
            (toggle(0, Icon::Volume, &mute, peer.muted), VoiceOf(name)),
        ],
    )
}

/// The players in one section that scrolls in the height the window leaves.
fn names(players: &Players, peers: &Peers) -> impl Bundle + use<> {
    let node = Node {
        width: px(theme::span(COLUMNS)),
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let voices: Vec<_> = lines(players)
        .into_iter()
        .map(|name| line((name, peers)))
        .collect();
    let listed = (rows(), Children::spawn(SpawnIter(voices.into_iter())));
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

/// Spawns the page: the players and their voices, or why there is none, then Back.
fn spawn(
    mut commands: Commands,
    players: Res<Players>,
    settings: Option<Res<Persistent<Settings>>>,
) {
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
            let peers = settings
                .map(|settings| settings.voices.clone())
                .unwrap_or_default();
            commands.spawn((names(&players, &peers), ChildOf(body)));
        }
    }
    commands.spawn((leave(), ChildOf(body)));
    let frame = (page_frame(theme::SCRIM), Blurred);
    let root = commands.spawn((DespawnOnExit(Menu::Players), frame)).id();
    commands.spawn((head, ChildOf(root)));
    commands.entity(body).insert(ChildOf(root));
    commands.spawn((foot, ChildOf(root)));
}

/// Saves the volume or the mute of a voice the player changed.
fn edited(
    event: On<Edited>,
    rows: Query<&VoiceOf>,
    settings: Option<ResMut<Persistent<Settings>>>,
) {
    let (Ok(VoiceOf(name)), Some(mut settings)) = (rows.get(event.source), settings) else {
        return;
    };
    let saved = settings.update(|s| match event.value {
        Value::Whole(percent) => s.voices.set(name, percent),
        Value::Flag(muted) => s.voices.mute(name, muted),
        _ => {}
    });
    if let Err(error) = saved {
        warn!("could not save settings: {error}");
    }
}

/// Registers the players page.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::Players), spawn)
        .add_observer(edited);
}
