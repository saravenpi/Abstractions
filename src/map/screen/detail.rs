//! The detail panel on the right of the map: the name of the one thing selected as its title,
//! one line on what it is, its facts as rows of a label and a value in body text under their
//! headings, and its actions as buttons that each show their key.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use super::frame::{DeedsBox, FactsBody, Sentence, Subtitle, Title};
use super::keys::ACTS;
use super::measure::FACT_GAP;
use super::offers::{Act, Deed, deeds};
use super::sheet::UNKNOWN;
use super::source::Source;
use super::tell;
use crate::computer::{Card, Odds, Row};
use crate::ui::{
    Icon, KeyLine, KeyWords, Role, Skin, bound, caps, key_button, label, picture, text, theme,
};

/// Seconds between two refreshes of what changes on its own: the distances and the time of a
/// trip.
const REFRESH: f32 = 0.5;

/// Returns the key that does `act`, as its button shows it.
pub fn key(act: Act) -> KeyLine {
    let fixed = ACTS.iter().find(|(_, other)| *other == act);
    match (act, fixed) {
        (Act::Go, _) => KeyLine::new("{}", [bound(|keys| keys.engage)]),
        (_, Some((key, _))) => KeyLine::from(*key),
        _ => KeyLine::from(""),
    }
}

/// Spawns one measure under `facts` as one row: its icon and its label on the left, and on
/// the right its value followed by the few words that compare it or say what it means, in
/// secondary text, when it has some. Value and words go to the next line together when the
/// row is too narrow. A value not known is dimmed.
fn stat(facts: &mut ChildSpawnerCommands, (icon, name): (Icon, &str), value: &str, note: &str) {
    let wrap = Node {
        width: percent(100),
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        column_gap: px(FACT_GAP),
        ..default()
    };
    let side = || Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        ..default()
    };
    let paint = [theme::TEXT, theme::TEXT_2][usize::from(value == UNKNOWN)];
    let named = children![
        picture(icon, theme::TEXT_2, theme::ICON),
        label(name.to_string(), Role::Body, theme::TEXT_2)
    ];
    facts.spawn(wrap).with_children(|row| {
        row.spawn((side(), named));
        row.spawn(side()).with_children(|shown| {
            shown.spawn(label(value.to_string(), Role::Body, paint));
            if !note.is_empty() {
                shown.spawn(label(note.to_string(), Role::Small, theme::TEXT_2));
            }
        });
    });
}

/// Spawns one row of a card under `facts`.
fn fact(facts: &mut ChildSpawnerCommands, row: &Row) {
    match row {
        Row::Heading(_, title) => {
            let node = Node {
                margin: UiRect::top(px(theme::S3)),
                ..default()
            };
            facts.spawn((node, children![caps(title)]));
        }
        Row::Stat {
            icon,
            label,
            value,
            note,
        } => stat(facts, (*icon, label), value, note),
        Row::Meaning(words) => {
            facts.spawn(text(words.clone(), Role::Small, theme::TEXT));
        }
        Row::Note(words) => {
            facts.spawn(text(*words, Role::Small, theme::TEXT));
        }
    }
}

/// Spawns the button of `deed` under `row`: a pill with its picture, its name and its key,
/// filled for the main action and dimmed while it does nothing.
fn button(row: &mut ChildSpawnerCommands, deed: &Deed) {
    let skin = [Skin::Glass, Skin::Primary][usize::from(deed.primary && deed.enabled)];
    let pill = key_button(deed.icon, deed.words, key(deed.act), skin);
    let mut spawned = row.spawn((deed.act, pill));
    if !deed.enabled {
        spawned.insert(InteractionDisabled);
    }
}

/// The texts of the panel: its title, the line under it and the sentence under its buttons.
type Texts<'w, 's> = (
    Query<'w, 's, &'static mut Text, (With<Title>, Without<Subtitle>)>,
    Query<'w, 's, &'static mut Text, (With<Subtitle>, Without<Title>)>,
    Query<'w, 's, &'static mut KeyWords, With<Sentence>>,
);

/// The columns of the panel that are written again: the facts and the buttons.
type Boxes<'w, 's> = (
    Query<'w, 's, Entity, With<FactsBody>>,
    Query<'w, 's, Entity, With<DeedsBox>>,
    Query<'w, 's, (), Added<FactsBody>>,
);

/// Returns true when something the panel shows from may have changed: the selection, the
/// rows, the pins, the level or the course.
fn stale(source: &Source) -> bool {
    let picked = source.desk.is_changed() || source.places.is_changed();
    let moved = source.board.is_changed() || source.level.is_changed();
    let flown = source.course.0.is_changed() || source.course.1.is_changed();
    picked || moved || flown
}

/// Writes the title of `card`, the line under it and `sentence`, each only when it changed.
fn say((mut titles, mut subtitles, mut sentences): Texts, card: &Card, sentence: &str) {
    for mut text in &mut titles {
        text.set_if_neq(Text(card.title.clone()));
    }
    for mut text in &mut subtitles {
        text.set_if_neq(Text(card.subtitle.clone()));
    }
    for mut words in &mut sentences {
        words.set_if_neq(KeyWords::words(sentence.to_string(), theme::TEXT));
    }
}

/// What the panel showed last: its card and its buttons.
type Shown = (Card, Vec<Deed>);

/// Writes the panel when what it shows changed: on any change of the selection, the rows,
/// the pins, the level or the course, twice a second for the distances, and when the screen
/// was just spawned. Only the part that changed is written again.
pub(super) fn write(
    (source, time): (Source, Res<Time>),
    texts: Texts,
    (facts, boxes, fresh): Boxes,
    mut commands: Commands,
    (mut last, mut since, mut odds): (Local<Option<Shown>>, Local<f32>, Local<Odds>),
) {
    *since += time.delta_secs();
    if !(stale(&source) || *since >= REFRESH || !fresh.is_empty()) {
        return;
    }
    *since = 0.0;
    let offer = tell::go(&source);
    let now = (
        tell::card(&source, &mut odds),
        deeds(source.kind(), offer.button),
    );
    say(texts, &now.0, &offer.sentence);
    let old = last.as_ref().filter(|_| fresh.is_empty());
    if old.map(|(card, _)| &card.rows) != Some(&now.0.rows) {
        let fill =
            |list: &mut ChildSpawnerCommands| now.0.rows.iter().for_each(|row| fact(list, row));
        refill(&mut commands, facts.iter().next(), fill);
    }
    if old.map(|(_, deeds)| deeds) != Some(&now.1) {
        let fill =
            |list: &mut ChildSpawnerCommands| now.1.iter().for_each(|deed| button(list, deed));
        refill(&mut commands, boxes.iter().next(), fill);
    }
    *last = Some(now);
}

/// Empties `parent` and fills it again with what `fill` spawns.
fn refill(
    commands: &mut Commands,
    parent: Option<Entity>,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    if let Some(parent) = parent {
        commands.entity(parent).despawn_children();
        commands.entity(parent).with_children(fill);
    }
}

#[cfg(test)]
#[path = "detail_tests.rs"]
mod tests;
