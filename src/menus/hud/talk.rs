//! Who is talking: a short list in the top left corner, under the climate line, of the other
//! players heard now, each by name after the way their voice comes: a speaker for a voice through
//! the air, waves for the radio. It shows only while someone talks.

use bevy::prelude::*;

use super::context::Element;
use super::fade::{Quiet, gate};
use crate::audio::talk::tune::LINES;
use crate::net::{Players, Talking};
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
        let Some((player, radio)) = talker else {
            continue;
        };
        for child in children {
            if let Ok((way, mut node)) = ways.get_mut(*child) {
                node.display = [Display::None, Display::Flex][usize::from(way.0 == *radio)];
            }
            if let Ok(mut name) = names.get_mut(*child) {
                let known = players.0.iter().find(|(id, _)| *id == player.0);
                name.0 =
                    known.map_or_else(|| format!("Player {}", player.0), |(_, name)| name.clone());
            }
        }
    }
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
