//! The look of pill buttons: a filled pill for the main action, a glass pill for the others, a
//! clear pill for quiet ones and a tinted pill for a destructive one. Each has its fill and its
//! text colour at rest, under the pointer or the focus, held down, chosen and disabled. Focus is
//! shown by a step of the fill, never by a ring.
//!
//! Rows, tabs and fields keep the `Look` of `ui::style`. A pill is painted here because its text
//! changes with its fill: dark on the filled pill, dimmed when disabled.

use bevy::input_focus::{InputFocus, tab_navigation::TabIndex};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{InteractionDisabled, Pressed};

use crate::ui::style::{Look, Selected};
use crate::ui::theme;

/// Opacity of the filled pill at rest. It is whole under the pointer or the focus.
pub const REST: f32 = 0.8;

/// Opacity of the filled pill while held down.
pub const HELD: f32 = 0.64;

/// Opacity of the tint of a destructive pill at rest, under the pointer or the focus, and held
/// down or armed.
pub const TINT: [f32; 3] = [0.16, 0.28, 0.4];

/// Which pill a button is: how much it stands out.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Skin {
    /// The main action of its group: a filled pill. One a group at most.
    Primary,
    /// Any other action: a glass pill.
    #[default]
    Glass,
    /// A quiet action that many siblings repeat, such as one in each row: clear at rest.
    Ghost,
    /// A destructive action: a pill tinted with the danger colour.
    Danger,
}

/// What a pill is doing, which its fill and its texts follow.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Face {
    /// At rest, current or held down.
    pub look: Look,
    /// Chosen in its group, as the armed answer of a question.
    pub chosen: bool,
    /// It cannot be used now.
    pub disabled: bool,
}

/// A text or an icon inside a pill, coloured with it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// The label or the icon.
    Label,
    /// The name of the key that does the same thing.
    Key,
}

/// Returns the fill of a pill of `skin` doing `face`.
pub fn fill(skin: Skin, face: Face) -> Color {
    let step = match (face.look, face.chosen) {
        (Look::Pressed, _) | (_, true) => 2,
        (Look::Active, false) => 1,
        (Look::Rest, false) => 0,
    };
    match (skin, face.disabled) {
        (_, true) => theme::GLASS,
        (Skin::Primary, _) => theme::ACCENT.with_alpha([REST, 1.0, HELD][step]),
        (Skin::Glass, _) => [theme::GLASS, theme::GLASS_RAISED, theme::SELECT][step],
        (Skin::Ghost, _) => [Color::NONE, theme::HOVER, theme::SELECT][step],
        (Skin::Danger, _) => theme::DANGER.with_alpha(TINT[step]),
    }
}

/// Returns the colour of a text of kind `ink` inside a pill of `skin` doing `face`.
pub fn ink(skin: Skin, face: Face, ink: Ink) -> Color {
    let quiet = face.look == Look::Rest && !face.chosen;
    match (skin, ink) {
        _ if face.disabled => theme::TEXT_OFF,
        (Skin::Primary, _) => theme::INK,
        (Skin::Danger, Ink::Label) => theme::DANGER,
        (Skin::Ghost, Ink::Label) if quiet => theme::TEXT_2,
        (_, Ink::Label) => theme::TEXT,
        (_, Ink::Key) => theme::TEXT_2,
    }
}

/// Returns every fill and every text colour a pill can show, for the tests of the colour rule.
pub fn pill_colours() -> Vec<Color> {
    let looks = [Look::Rest, Look::Active, Look::Pressed];
    let skins = [Skin::Primary, Skin::Glass, Skin::Ghost, Skin::Danger];
    let mut colours = Vec::new();
    for (skin, look) in skins.into_iter().flat_map(|s| looks.map(|l| (s, l))) {
        for disabled in [false, true] {
            let face = Face {
                look,
                chosen: false,
                disabled,
            };
            colours.push(fill(skin, face));
            colours.push(ink(skin, face, Ink::Label));
            colours.push(ink(skin, face, Ink::Key));
        }
    }
    colours
}

/// What the face of a pill is read from.
type Pill = (
    Entity,
    &'static Skin,
    &'static Hovered,
    Has<Pressed>,
    Has<TabIndex>,
    Has<InteractionDisabled>,
    Option<&'static Selected>,
    &'static mut Face,
    &'static mut BackgroundColor,
);

/// Derives the face of each pill from the focus, the pointer and what is held, and fills it. A
/// pill that takes the focus is the current one while it holds it, a pointer-only pill while
/// the pointer is on it.
pub(in crate::ui) fn faces(focus: Res<InputFocus>, mut pills: Query<Pill>) {
    for (entity, skin, hovered, pressed, focusable, disabled, selected, mut face, mut fill_of) in
        &mut pills
    {
        let current = match focusable {
            true => focus.get() == Some(entity),
            false => hovered.get(),
        };
        let look = match (pressed, current) {
            (true, _) => Look::Pressed,
            (false, true) => Look::Active,
            _ => Look::Rest,
        };
        let wanted = Face {
            look,
            chosen: selected.is_some_and(|selected| selected.0),
            disabled,
        };
        face.set_if_neq(wanted);
        fill_of.set_if_neq(BackgroundColor(fill(*skin, wanted)));
    }
}

/// A pill whose face or kind changed.
type Repaint = Or<(Changed<Face>, Changed<Skin>)>;

/// Colours the texts and the icons of every pill whose face changed.
pub(in crate::ui) fn inks(
    pills: Query<(Entity, &Skin, &Face), Repaint>,
    kids: Query<&Children>,
    mut texts: Query<(&Ink, &mut TextColor)>,
) {
    for (entity, skin, face) in &pills {
        for child in kids.iter_descendants(entity) {
            if let Ok((kind, mut colour)) = texts.get_mut(child) {
                colour.set_if_neq(TextColor(ink(*skin, *face, *kind)));
            }
        }
    }
}
