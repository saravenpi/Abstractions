//! The one prompt line, bottom centre above the hotbar: a key and what it does. One row, the
//! highest wins: a warning or block sentence, a running course or orbital cruise, one ready to
//! go, the action a key does now to what the robot looks at or stands by
//! ([`crate::player::Interact`]: pull, cut, take, door, repair, board, leave, break stone, mend, take the
//! pilot seat), the key that fires the mining laser for the pilot of a ship that has one, or
//! nothing. A passenger flies no course, so the line shows none. A thing with two actions shows
//! two hints side by side, each with its key. `said` holds what the line says.

mod cue;
mod said;
pub(super) mod taught;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_hints;
#[cfg(test)]
mod tests_taught;

use bevy::prelude::*;

pub use cue::Cue;
pub use said::{State, beside, choose, gun_line, offered, other};

use super::beam::laser_line;
use super::context::{Context, Element, Where};
use super::course::{Course, words, yielded};
use super::crew::Crew;
use super::cruise::{merge, read};
use super::fade::gate;
use super::glide::{Bodies, mine, spoken};
use super::offer::Offer;
use crate::computer::{Destination, Keys, RouteStatus};
use crate::craft::Pack;
use crate::player::Interact;
use crate::settings::{Labels, Persistent, Settings};
use crate::ship::Orbital;
use crate::ship::cargo::laser::Rig;
use crate::space::{Location, Travel};
use crate::ui::{HINT_GAP, KEY_GAP, KeyWords, key_face, theme};
use crate::universe::Universe;
use crate::wind::Thickness;

/// Marks the prompt row.
#[derive(Component)]
pub(super) struct Prompt;

/// Marks the text that names the action of a hint of the prompt: the first hint or the second.
#[derive(Component)]
pub(super) struct PromptAction(usize);

/// Marks the text that names the key of a hint of the prompt: the first hint or the second.
#[derive(Component)]
pub(super) struct PromptKey(usize);

/// The hints the row shows, the first then the second: the label of the key, empty for a
/// sentence, and the words.
type Shown = [Option<(String, String)>; 2];

/// The row of the prompt: the words of a hint, then the key that does it in a keycap, and the
/// same for a second hint a legend gap after the first. A key named in a sentence is a keycap
/// too. It has no panel behind it, and it is hidden until there is something to say.
fn row() -> impl Bundle {
    let hint = |at: usize| {
        let apart = Node {
            margin: UiRect::left(px([0.0, HINT_GAP - KEY_GAP][at])),
            ..default()
        };
        (PromptAction(at), apart, KeyWords::words("", theme::TEXT))
    };
    let cap = |at: usize| (PromptKey(at), Node::default(), key_face(""));
    (
        Prompt,
        gate(Element::Prompt),
        Node {
            display: Display::None,
            align_items: AlignItems::Center,
            column_gap: px(KEY_GAP),
            ..default()
        },
        children![hint(0), cap(0), hint(1), cap(1)],
    )
}

/// The hidden prompt, bottom centre, above the row of the hotbar. `update` fills it.
pub(super) fn line() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            bottom: px(theme::HUD_EDGE + crate::craft::ui::hotbar::SIDE + theme::S2),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        children![row()],
    )
}

/// What decides the prompt.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Reach<'w, 's> {
    location: Option<Res<'w, Location>>,
    interact: Option<Res<'w, Interact>>,
    crew: Crew<'w>,
    settings: Res<'w, Persistent<Settings>>,
    labels: Labels<'w>,
    destination: Res<'w, Destination>,
    route: Res<'w, RouteStatus>,
    universe: Option<Res<'w, Universe>>,
    now: Res<'w, Where>,
    air: Option<Res<'w, Thickness>>,
    players: Bodies<'w, 's>,
    orbital: Option<Res<'w, Orbital>>,
    offer: Option<Res<'w, Offer>>,
    pack: Option<Res<'w, Pack>>,
    rig: Option<Res<'w, Rig>>,
}

impl Reach<'_, '_> {
    /// Returns the course as the adapter reads it, when one is set.
    fn course(&self) -> Option<Course> {
        let target = self.destination.0?;
        Some(Course {
            name: target.name(self.universe.as_deref()?),
            route: *self.route,
            gap: None,
        })
    }

    /// Returns the rows of the wings and of the action key, see [`spoken`]: in a fall the key
    /// that spreads the wings comes before any other action. A thing with two actions gives the
    /// second one too. With nothing aimed at, the held gun offers to reload, see [`gun_line`].
    fn act(&self) -> State {
        let keys = &self.settings.controls.keys;
        let air = self.air.as_deref().map_or(1.0, |air| air.0);
        let (block, wings) = spoken(mine(&self.players), air, keys.jump, self.now.0);
        let chosen = self.interact.as_deref().and_then(Interact::chosen);
        let offer = chosen.filter(|_| wings.is_none());
        let (reload, note) = self.pack.as_deref().map_or((None, None), gun_line);
        State {
            block,
            also: offer.and_then(|offer| other(offer, keys)),
            act: wings
                .map(|(key, words)| (Cue::Key(key), words))
                .or_else(|| offer.map(|offer| offered(offer, keys)))
                .or(reload),
            note,
            ..State::default()
        }
    }

    /// Returns the state of the line: empty in a menu, the wings alone while gliding. The cruise
    /// takes the course rows while it runs; one ready to start comes after a course ready to go.
    fn state(&self) -> State {
        let mut state = self.act();
        if matches!(self.now.0, Context::Gliding | Context::Menu) {
            (state.act, state.also, state.note) = (None, None, None);
            return state;
        }
        let keys = &self.settings.controls.keys;
        let seated = self.location.as_deref().map(|at| at.travel) == Some(Travel::InShip);
        let flying = !self.crew.riding();
        let told = self
            .course()
            .filter(|_| flying)
            .map(|course| words(&course, seated, &Keys::of(keys, &self.labels.get())));
        let offer = self.offer.as_deref().copied().unwrap_or_default();
        let found = (self.location.as_deref(), offer);
        let set = self.destination.0.is_some();
        let cruise = read(self.orbital.as_deref().filter(|_| flying), found, set, keys);
        let (block, running, ready) = merge(cruise, told.unwrap_or_default(), keys.engage);
        let block = yielded(block, seated, state.act.is_some());
        state.block = state.block.or(block).or_else(|| self.crew.block(seated));
        let lasers = self.rig.as_deref().map_or(0, |rig| rig.lasers);
        state.act = state
            .act
            .or_else(|| laser_line(lasers, seated && flying, keys));
        said::with_hold(&mut state, self.crew.hold(seated).then_some(keys.pack));
        (state.running, state.ready) = (running, ready);
        state
    }
}

/// The texts of the prompt: the words of each hint, and the keys.
type Texts<'w, 's> = (
    Query<
        'w,
        's,
        (
            &'static PromptAction,
            &'static mut KeyWords,
            &'static mut Node,
        ),
        (Without<PromptKey>, Without<Prompt>),
    >,
    Query<
        'w,
        's,
        (&'static PromptKey, &'static mut Text, &'static mut Node),
        (Without<PromptAction>, Without<Prompt>),
    >,
);

/// Writes the hints `wanted` on the texts of the row. It hides the texts of a hint that is not
/// shown and the key of a sentence. A sentence is in the warning colour when it is a `warning`,
/// a block, and in `TEXT` when it only tells a state.
fn write((wanted, warning): (&Shown, bool), (mut actions, mut keys): Texts) {
    let on = |shown: bool| [Display::None, Display::Flex][usize::from(shown)];
    for (at, mut said, mut node) in &mut actions {
        let hint = wanted[at.0].as_ref();
        let (cap, words) = hint.map_or(("", ""), |(cap, words)| (cap.as_str(), words.as_str()));
        let tone = [theme::TEXT, theme::WARN][usize::from(cap.is_empty() && warning)];
        said.set_if_neq(KeyWords::words(words, tone));
        node.display = on(hint.is_some());
    }
    for (at, mut text, mut node) in &mut keys {
        let cap = wanted[at.0].as_ref().map_or("", |(cap, _)| cap.as_str());
        text.set_if_neq(Text(cap.to_string()));
        node.display = on(!cap.is_empty());
    }
}

/// Shows the row the line chooses, with the second hint of a thing that has two actions, and
/// rewrites it only when a hint, the label of a key or the warning of a sentence changes.
pub(super) fn update(
    reach: Reach,
    mut shown: Local<(Shown, bool)>,
    fresh: Query<(), Added<Prompt>>,
    mut rows: Query<&mut Node, With<Prompt>>,
    texts: Texts,
) {
    let labels = reach.labels.get();
    let held = reach.settings.gameplay.held_blows;
    let cap = |cue: Option<Cue>| cue.map_or(String::new(), |cue| cue.cap(&labels, held));
    let state = reach.state();
    let first = choose(&state).map(|(key, words)| (cap(key), words));
    let second = beside(&state).map(|(key, words)| (cap(Some(key)), words));
    let wanted = ([first, second], state.block.is_some());
    if wanted == *shown && fresh.is_empty() {
        return;
    }
    shown.clone_from(&wanted);
    let display = [Display::None, Display::Flex][usize::from(wanted.0[0].is_some())];
    for mut node in &mut rows {
        node.display = display;
    }
    write((&wanted.0, wanted.1), texts);
}
