//! The animals the robot deals with: the name of each over a bar of its health, straight over the
//! world above its head. Only the animal aimed at, the one fought and the one locked on to carry a
//! strip, from a pool of [`SLOTS`], fading out with distance; a boss never does, its name and
//! health show once in the bar at the top. The animal locked on to also carries a mark over its
//! strip. A strip follows its animal on screen, hides when it is off screen or behind the camera,
//! never sits over the crosshair, and when two stand bunched the farther name steps aside.
//!
//! The cost of a frame: one distance check per living animal and the bounds of its own parts
//! (about ten), one projection per strip, then one pass over each kind of node of the pool.
//! Nothing is allocated once the lists have grown.

mod boss;
mod boss_bar;
mod draw;
mod gather;
mod lay;
mod lock_mark;
mod pick;
mod place;
#[cfg(test)]
mod tests_lay;
#[cfg(test)]
mod tests_lock;
#[cfg(test)]
mod tests_pick;
#[cfg(test)]
mod tests_shown;
#[cfg(test)]
mod tests_track;

pub(super) use boss::BossFrame;
#[cfg(test)]
pub use lay::FAR;
pub use lay::{Found, Label, lay};
#[cfg(test)]
pub use place::{clear, hung, over};

use bevy::prelude::*;

use super::context::{Element, Where};
use super::fade::gate;
use crate::avatar::strike::Mark;
use crate::player::Lock;
use crate::space::Anchor;
use crate::ui::{OverWorld, Role, text, theme};
use crate::world::Terrain;
use draw::{Strips, write};
use gather::{Animals, gather};
use lock_mark::{Marker, put, spot};
use place::{Bounds, Lens, kept, sight};

/// Width of the health bar and its height, in pixels.
const BAR: (f32, f32) = (64.0, 4.0);

/// Height of the strip, the name over the bar, in pixels.
const STRIP: f32 = 28.0;

/// Strips in the pool: more than the animals drawn near the robot at once.
pub const SLOTS: usize = 48;

/// Marks the strip of slot `0`.
#[derive(Component)]
pub(super) struct Foe(usize);

/// Marks the name in the strip of slot `0`.
#[derive(Component)]
pub(super) struct FoeName(usize);

/// Marks the track of the health bar in the strip of slot `0`.
#[derive(Component)]
pub(super) struct FoeTrack(usize);

/// Marks the fill of the health bar in the strip of slot `0`.
#[derive(Component)]
pub(super) struct FoeBar(usize);

/// Returns the layer of the strips: its own root over the whole screen, gated by
/// [`Element::Labels`] and not by the reticle, so it shows on foot with or without a tool, with
/// the strips, the mark of the lock-on and the boss bar.
pub(super) fn layer() -> impl Bundle {
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let strips = (0..SLOTS).map(strip);
    (
        (gate(Element::Labels), OverWorld, whole, Pickable::IGNORE),
        children![
            (centre(), Children::spawn(SpawnIter(strips))),
            (centre(), children![lock_mark::mark()]),
            boss_bar::bar()
        ],
    )
}

/// Returns a point at the centre of the screen that strips and the mark hang from.
fn centre() -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        top: percent(50),
        width: px(0),
        height: px(0),
        ..default()
    };
    (node, Pickable::IGNORE)
}

/// Returns the strip of slot `slot`, to hang from the centre of the screen: a name over a health
/// bar, with no panel, hidden.
fn strip(slot: usize) -> impl Bundle {
    let node = Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(theme::S1),
        width: px(2.0 * BAR.0),
        height: px(STRIP),
        ..default()
    };
    let track = Node {
        width: px(BAR.0),
        height: px(BAR.1),
        ..default()
    };
    let fill = (FoeBar(slot), Node::default(), BackgroundColor(theme::TEXT));
    let name = text("", Role::Small, theme::TEXT);
    let track = (FoeTrack(slot), track, BackgroundColor(theme::HAIRLINE));
    (
        (Foe(slot), node),
        children![
            (FoeName(slot), name, TextLayout::no_wrap()),
            (track, children![fill])
        ],
    )
}

/// The lists a frame of labels reuses: the animals found in view, the names laid and the label of
/// each strip.
#[derive(Default)]
pub(super) struct Scratch {
    /// The animals in view.
    found: Vec<Found>,
    /// The rectangles of the names laid.
    taken: Vec<Rect>,
    /// What each strip of the pool shows.
    labels: Vec<Option<Label>>,
}

/// The last blow, the lock-on, the animals, the terrain and the anchor the labels read.
type Struck<'w, 's> = (
    Res<'w, Mark>,
    Option<Res<'w, Lock>>,
    Animals<'w, 's>,
    Option<Res<'w, Terrain>>,
    Option<Res<'w, Anchor>>,
);

/// Labels the animal looked at, the one fought and the one locked on to, over its head, and marks
/// the one locked on to.
pub(super) fn show(
    (mark, lock, beasts, terrain, anchor): Struck,
    (parts, lens): (Bounds, Lens),
    (mut strips, mut marker): (Strips, Marker),
    mut scratch: Local<Scratch>,
) {
    let Scratch {
        found,
        taken,
        labels,
    } = &mut *scratch;
    labels.resize(SLOTS, None);
    let mut locked_at = None;
    match sight(&lens) {
        Some((camera, screen, frustum)) => {
            let foes = (mark.victim, lock.and_then(|lock| lock.0));
            let herd = (&beasts, &parts, anchor.as_deref());
            let head = gather(found, (&camera, screen, frustum), herd, foes);
            let clear = kept(&lens);
            locked_at = head.map(|head| spot(head, screen, clear));
            lay(found, (screen, clear), labels, taken);
        }
        None => labels.iter_mut().for_each(|label| *label = None),
    }
    let life = terrain
        .as_deref()
        .and_then(|terrain| terrain.globe().life());
    write(&mut strips, labels, life);
    put(&mut marker, locked_at);
}

/// Run condition: animal labels mean something where the player is.
fn enabled(now: Res<Where>) -> bool {
    now.has(Element::Labels)
}

/// Registers the strips: they follow the animals every frame while the player controls the game,
/// after the eye of the HUD is captured.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (show, boss::update)
            .after(super::eye::capture)
            .after(crate::fauna::Posed)
            .run_if(enabled)
            .in_set(super::Step::Playing),
    );
}
