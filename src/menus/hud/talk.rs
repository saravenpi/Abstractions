//! Who is talking: a short list in the top left corner, under the climate line, of the other
//! players heard now, each by name after the way their voice comes: a speaker for a voice through
//! the air, waves for the radio. A call from far away is a voice message: its row says when it
//! arrives while it is on its way, and how long ago it was sent while it plays. It shows only
//! while someone talks or a message is coming.

use bevy::prelude::*;

use super::context::Element;
use super::fade::{Quiet, gate};
use crate::audio::talk::tune::LINES;
use crate::net::{MESSAGE_LATE, Players, Talker, Talking};
use crate::screens::Screen;
use crate::ui::{Icon, Role, Tone, icon_sized, text, theme};

/// Marks the list of who is talking.
#[derive(Component)]
pub(super) struct TalkList;

/// Marks the row of one talker, by its place in the list.
#[derive(Component)]
pub(super) struct TalkRow(usize);

/// Marks the icon of a row: true for the radio, false for the air.
#[derive(Component)]
pub(super) struct TalkWay(bool);

/// Marks the name of a row.
#[derive(Component)]
pub(super) struct TalkName;

/// The list, one hidden row per line of the mixer, quiet until someone talks.
pub(super) fn list() -> impl Bundle {
    (
        TalkList,
        gate(Element::Talk),
        Quiet(true),
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(theme::S1),
            margin: UiRect::top(px(theme::S2)),
            ..default()
        },
        Children::spawn(SpawnIter((0..LINES).map(row))),
    )
}

/// The hidden row `slot`: the two icons of the ways and the name.
fn row(slot: usize) -> impl Bundle {
    let way = |radio: bool, icon: Icon| {
        (
            TalkWay(radio),
            icon_sized(icon, Tone::Plain, theme::ICON_SMALL),
        )
    };
    (
        TalkRow(slot),
        Node {
            display: Display::None,
            align_items: AlignItems::Center,
            column_gap: px(theme::S2),
            ..default()
        },
        children![
            way(false, Icon::Volume),
            way(true, Icon::Wifi),
            (
                TalkName,
                text("", Role::Small, theme::TEXT),
                TextLayout::no_wrap()
            ),
        ],
    )
}

/// The rows, the icons of their ways and their names.
type Rows<'w, 's> = (
    Query<'w, 's, (&'static TalkRow, &'static mut Node, &'static Children), Without<TalkWay>>,
    Query<'w, 's, (&'static TalkWay, &'static mut Node), Without<TalkRow>>,
    Query<'w, 's, &'static mut Text, With<TalkName>>,
);

/// Writes who talks into the rows, and quiets the list while nobody does.
fn update(
    talking: Res<Talking>,
    players: Res<Players>,
    mut list: Query<&mut Quiet, With<TalkList>>,
    (mut rows, mut ways, mut names): Rows,
) {
    for mut quiet in &mut list {
        quiet.set_if_neq(Quiet(talking.0.is_empty()));
    }
    for (row, mut node, children) in &mut rows {
        let talker = talking.0.get(row.0);
        node.display = [Display::None, Display::Flex][usize::from(talker.is_some())];
        let Some(talker) = talker else {
            continue;
        };
        for child in children {
            if let Ok((way, mut node)) = ways.get_mut(*child) {
                node.display = [Display::None, Display::Flex][usize::from(way.0 == talker.radio)];
            }
            if let Ok(mut name) = names.get_mut(*child) {
                let known = players.0.iter().find(|(id, _)| *id == talker.player.0);
                let who =
                    known.map_or_else(|| format!("Player {}", talker.player.0), |(_, n)| n.clone());
                name.0 = label(&who, talker);
            }
        }
    }
}

/// Returns `seconds` in words, to the second under a minute and to the minute past an hour:
/// "45 s", "4 min 12 s", "2 h 5 min".
pub(super) fn span(seconds: f64) -> String {
    let whole = seconds.max(0.0).round() as u64;
    let (hours, minutes, rest) = (whole / 3_600, whole / 60 % 60, whole % 60);
    match (hours, minutes) {
        (0, 0) => format!("{rest} s"),
        (0, _) => format!("{minutes} min {rest} s"),
        _ => format!("{hours} h {minutes} min"),
    }
}

/// Returns the row of `talker` called `who`: the name, then when a message arrives, or how long
/// ago the one playing was sent, and whether part of it was lost.
pub(super) fn label(who: &str, talker: &Talker) -> String {
    let when = match (talker.wait > 0.0, talker.late >= MESSAGE_LATE) {
        (true, _) => format!(", message in {}", span(talker.wait)),
        (false, true) => format!(", sent {} ago", span(talker.late)),
        (false, false) => String::new(),
    };
    let lost = if talker.lost { ", part lost" } else { "" };
    format!("{who}{when}{lost}")
}

/// Registers the list of who is talking, written when it changes.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        update
            .run_if(in_state(Screen::Gameplay))
            .run_if(resource_exists::<Players>)
            .run_if(resource_exists_and_changed::<Talking>),
    );
}
