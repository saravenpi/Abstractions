//! Interaction look of buttons: their fill and the text colours that follow.
//!
//! One control, one state, one fill, all from the tone ramp of `ui::theme`. At rest a button has
//! no fill, and a [`Filled`] one rests on `GLASS_RAISED`. Under the pointer it takes `HOVER`,
//! with the keyboard focus `FOCUS`, chosen `SELECT`, held down `PRESSED`. The [`Primary`] action
//! is a white pill with `INK` text: `PRIMARY` at rest, full white while it is the current one.
//! Nothing here has a hue, a border or a ring: a state is told by the weight of its fill.

use bevy::ecs::query::QueryData;
use bevy::input_focus::{FocusCause, InputFocus, tab_navigation::TabIndex};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;

use super::theme;

/// How a button currently looks.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    /// Nothing happens to the button.
    #[default]
    Rest,
    /// Focused or hovered.
    Active,
    /// Held down.
    Pressed,
}

/// Marks a button that rests on a faint fill, such as a text field or a slot: it has no outline,
/// so the fill shows where it is.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Filled;

/// Marks a button as the chosen one of its group: the open tab, the destination row, the armed
/// choice. It changes the look only, never the keyboard focus.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Selected(pub bool);

/// Marks a button as the primary action of its group: a filled white pill whose texts are ink.
/// Use one for a group, on the action the player most likely wants: Play, Create, Craft, Join.
/// The builders `action`, `item` and `link` set it for a label of [`Tone::Accent`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Primary(pub bool);

/// Kind of a text inside a button. Kinds differ by brightness only. The fill of the button says
/// its state, its texts do not change hue.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// White.
    Plain,
    /// White, for the label of the main action of a group. A button built with it is [`Primary`].
    Accent,
    /// Dimmed white.
    Muted,
    /// White, for a destructive action. Its wording and its confirmation mark it.
    Danger,
    /// Hidden until its row is the current one.
    Marker,
    /// The name of a key: the secondary text colour, whatever the look of its button.
    Key,
}

/// What the fill of a button is worked out from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Face {
    /// What happens to the button.
    pub look: Look,
    /// Whether it is the chosen one of its group.
    pub selected: bool,
    /// Whether it is the primary action.
    pub primary: bool,
    /// Whether it rests on a faint fill.
    pub filled: bool,
    /// Whether it holds the keyboard focus. Without it, a current button is under the pointer.
    pub focused: bool,
}

/// Returns the text color of a tone in a given look, on a dark surface.
pub fn tone_color(tone: Tone, look: Look) -> Color {
    match (tone, look) {
        (Tone::Marker, Look::Rest) => Color::NONE,
        (Tone::Marker, _) | (Tone::Accent, _) => theme::ACCENT,
        (Tone::Muted, Look::Rest) | (Tone::Key, _) => theme::TEXT_2,
        _ => theme::TEXT,
    }
}

/// Returns the text color of a tone inside a button: a selected button shows its dimmed texts
/// at full brightness.
pub fn shade(tone: Tone, look: Look, selected: bool) -> Color {
    let shown = match (selected, tone) {
        (true, Tone::Muted) => Tone::Plain,
        _ => tone,
    };
    tone_color(shown, look)
}

/// Returns the text color of a tone on the white fill of a primary action: ink, lighter for
/// the name of a key and a dimmed text.
pub fn ink(tone: Tone, look: Look) -> Color {
    match (tone, look) {
        (Tone::Marker, Look::Rest) => Color::NONE,
        (Tone::Key | Tone::Muted, _) => theme::INK_2,
        _ => theme::INK,
    }
}

/// Returns the fill of a button that is not the primary action and not held down: the selection
/// tint under a chosen one, the focus tint under the one that holds the focus, the hover tint
/// under the pointer, the raised tint under a filled one at rest, nothing otherwise.
fn tint(face: Face) -> Color {
    let current = face.look == Look::Active;
    match (face.selected || (face.filled && current), current) {
        (true, _) => theme::SELECT,
        (false, true) if face.focused => theme::FOCUS,
        (false, true) => theme::HOVER,
        (false, false) if face.filled => theme::GLASS_RAISED,
        (false, false) => Color::NONE,
    }
}

/// Returns the fill of a button. The primary action is white, at full strength while it is the
/// current one. Any other button is tinted by its state, each state stronger than the last:
/// hover, focus, selected, pressed.
pub fn surface(face: Face) -> Color {
    match (face.primary, face.look) {
        (true, Look::Active) => theme::ACCENT,
        (true, _) => theme::PRIMARY,
        (false, Look::Pressed) => theme::PRESSED,
        (false, _) => tint(face),
    }
}

/// Buttons whose hover state changed and that can hold focus.
type NewlyHovered = (Changed<Hovered>, With<TabIndex>);

/// Moves input focus to the focusable button the pointer enters.
pub(super) fn focus_on_hover(
    buttons: Query<(Entity, &Hovered), NewlyHovered>,
    mut focus: ResMut<InputFocus>,
) {
    for (entity, hovered) in &buttons {
        if hovered.get() && focus.get() != Some(entity) {
            focus.set(entity, FocusCause::Navigated);
        }
    }
}

/// Everything the look of one button depends on, and what shows it.
#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct ButtonState {
    entity: Entity,
    look: &'static mut Look,
    background: &'static mut BackgroundColor,
    hovered: &'static Hovered,
    selected: Option<&'static Selected>,
    primary: Option<&'static Primary>,
    pressed: Has<Pressed>,
    focusable: Has<TabIndex>,
    filled: Has<Filled>,
}

/// Derives each button's look from focus, hover and press state, then its fill.
///
/// A focusable button is the current one while it holds the focus. A pointer-only button is
/// the current one while hovered.
pub(super) fn update_looks(focus: Res<InputFocus>, mut buttons: Query<ButtonState>) {
    for mut button in &mut buttons {
        let focused = button.focusable && focus.get() == Some(button.entity);
        let active = focused || (!button.focusable && button.hovered.get());
        let wanted = match (button.pressed, active) {
            (true, _) => Look::Pressed,
            (false, true) => Look::Active,
            _ => Look::Rest,
        };
        button.look.set_if_neq(wanted);
        let face = Face {
            look: wanted,
            selected: button.selected.is_some_and(|selected| selected.0),
            primary: button.primary.is_some_and(|primary| primary.0),
            filled: button.filled,
            focused,
        };
        button.background.set_if_neq(BackgroundColor(surface(face)));
    }
}

/// What a text colour depends on: a changed look, selection, primary mark or tone anywhere.
type Repaint = Or<(
    Changed<Look>,
    Changed<Selected>,
    Changed<Primary>,
    Changed<Tone>,
)>;

/// What a text reads from the button around it.
type Around = (
    &'static Look,
    Option<&'static Selected>,
    Option<&'static Primary>,
);

/// Colors every toned text by the look of its nearest button ancestor: ink on a primary action,
/// white on anything else. Does nothing on a frame where no look, selection or tone changed.
pub(super) fn paint_texts(
    changed: Query<(), Repaint>,
    looks: Query<Around>,
    parents: Query<&ChildOf>,
    mut texts: Query<(Entity, &Tone, &mut TextColor)>,
) {
    if changed.is_empty() {
        return;
    }
    for (entity, tone, mut color) in &mut texts {
        let around = parents
            .iter_ancestors(entity)
            .find_map(|ancestor| looks.get(ancestor).ok());
        let wanted = match around {
            Some((look, _, Some(Primary(true)))) => ink(*tone, *look),
            Some((look, selected, _)) => shade(*tone, *look, selected.is_some_and(|s| s.0)),
            None => shade(*tone, Look::Rest, false),
        };
        color.set_if_neq(TextColor(wanted));
    }
}

#[cfg(test)]
#[path = "style_tests.rs"]
mod tests;
