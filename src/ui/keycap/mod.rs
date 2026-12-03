//! Keycaps: the one look of a key wherever the interface names one. A key is never a word of
//! the text around it: its name sits in a small light rounded box, [`theme::KEYCAP`] with
//! [`theme::INK`] text, one line of small text high and padded [`CAP_PAD`] on each side, so a
//! single letter is about square in the monospaced font. On the white fill of the primary
//! action the box turns dark, [`theme::KEYCAP_INK`] with [`theme::TEXT`]. A keycap has no
//! border and casts no HUD shadow: its fill is its backdrop.
//!
//! ```text
//! Open the map  ( M )        Close  ( K ) or ( Esc )        Press ( J ) to open your journey
//! ```
//!
//! [`KeyWords`] lays out a line of keys or a sentence from text in which each key is marked
//! with [`mark`]; [`key_face`] is one keycap whose name a system writes.

mod parse;
mod said;
#[cfg(test)]
mod tests_caps;
#[cfg(test)]
mod tests_said;
#[cfg(test)]
mod tests_source;

use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;
use bevy::prelude::*;

pub use parse::{CLOSE, OPEN, mark};
#[cfg(test)]
pub use parse::{Piece, pieces};
#[cfg(test)]
pub use said::Said;
pub(super) use said::spell;
pub use said::{KeyWords, key_words};

use super::role::Role;
use super::shade::Unshaded;
use super::style::{Look, Primary, Tone};
use super::text::label;
use super::theme;

/// Pixels between the name of a key and each side of its keycap.
pub const CAP_PAD: f32 = theme::S2;

/// Marks the text that names a key: it is drawn as a keycap. Its node takes the padding and
/// the corners of a keycap when it is added, and its colours follow the button around it.
#[derive(Component, Debug, Clone, Copy, Default)]
#[component(on_add = shape)]
#[require(Unshaded)]
pub struct KeyName;

/// Gives a new [`KeyName`] the padding and the corners of a keycap.
fn shape(mut world: DeferredWorld, context: HookContext) {
    let Some(mut node) = world.get_mut::<Node>(context.entity) else {
        return;
    };
    node.padding.left = px(CAP_PAD);
    node.padding.right = px(CAP_PAD);
    node.border_radius = BorderRadius::all(px(theme::RADIUS_S));
}

/// One keycap with `name` in it. A system that shows another key later writes its `Text`.
pub fn key_face(name: impl Into<String>) -> impl Bundle {
    (
        KeyName,
        label(name, Role::Small, theme::INK),
        BackgroundColor(theme::KEYCAP),
    )
}

/// Returns the colour of the name and the fill of a keycap: nothing while it is `hidden`, dark
/// on the white fill of a `primary` action, light everywhere else.
pub fn cap_colours(hidden: bool, primary: bool) -> (Color, Color) {
    match (hidden, primary) {
        (true, _) => (Color::NONE, Color::NONE),
        (false, true) => (theme::TEXT, theme::KEYCAP_INK),
        (false, false) => (theme::INK, theme::KEYCAP),
    }
}

/// What a keycap must be painted again for: a new keycap, or a button that changed its look.
type Repaint = Or<(Added<KeyName>, Changed<Look>, Changed<Primary>)>;

/// The keycaps, with their tone and their colours.
type Caps<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static Tone>,
        &'static mut TextColor,
        &'static mut BackgroundColor,
    ),
    With<KeyName>,
>;

/// Paints every keycap by the button around it: dark on a primary action, light elsewhere, and
/// hidden while it is a [`Tone::Marker`] of a button at rest.
pub(super) fn paint(
    changed: Query<(), Repaint>,
    looks: Query<(&Look, Option<&Primary>)>,
    parents: Query<&ChildOf>,
    mut caps: Caps,
) {
    if changed.is_empty() {
        return;
    }
    for (entity, tone, mut ink, mut fill) in &mut caps {
        let around = parents
            .iter_ancestors(entity)
            .find_map(|at| looks.get(at).ok());
        let look = around.map_or(Look::Rest, |(look, _)| *look);
        let primary = around.is_some_and(|(_, mark)| mark.is_some_and(|mark| mark.0));
        let hidden = tone == Some(&Tone::Marker) && look == Look::Rest;
        let (text, back) = cap_colours(hidden, primary);
        ink.set_if_neq(TextColor(text));
        fill.set_if_neq(BackgroundColor(back));
    }
}
