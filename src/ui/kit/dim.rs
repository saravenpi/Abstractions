//! The disabled look: a button, a row, a tab or a field that carries `InteractionDisabled` has
//! no fill, shows its texts in the disabled colour and does nothing when activated. Say beside
//! it, in words, why it cannot be used.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use crate::ui::style::{Look, Tone};
use crate::ui::theme;

/// The disabled controls, with their fill.
type Off<'w, 's> =
    Query<'w, 's, (Entity, &'static mut BackgroundColor), (With<Look>, With<InteractionDisabled>)>;

/// Clears the fill and dims the toned texts of every disabled control. It runs after the looks
/// and the texts are painted, so a control stays dim whatever its look.
pub(in crate::ui) fn dim(
    mut rows: Off,
    kids: Query<&Children>,
    mut texts: Query<&mut TextColor, With<Tone>>,
) {
    for (row, mut fill) in &mut rows {
        fill.set_if_neq(BackgroundColor(Color::NONE));
        for child in kids.iter_descendants(row) {
            if let Ok(mut colour) = texts.get_mut(child) {
                colour.set_if_neq(TextColor(theme::TEXT_OFF));
            }
        }
    }
}

/// Has the texts of a row painted again once it can be used again.
pub(in crate::ui) fn undim(
    mut freed: RemovedComponents<InteractionDisabled>,
    mut looks: Query<&mut Look>,
) {
    for entity in freed.read() {
        if let Ok(mut look) = looks.get_mut(entity) {
            look.set_changed();
        }
    }
}
