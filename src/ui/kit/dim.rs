//! The disabled look of rows: a row, a tab or a field that carries `InteractionDisabled` shows
//! its texts in the disabled colour and does nothing when activated. Say beside it, in words,
//! why it cannot be used. Pills dim themselves in `skin`.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use crate::ui::style::{Look, Tone};
use crate::ui::theme;

/// Dims the toned texts of every disabled row. It runs after the texts are painted, so a row
/// stays dim whatever its look.
pub(in crate::ui) fn dim(
    rows: Query<Entity, (With<Look>, With<InteractionDisabled>)>,
    kids: Query<&Children>,
    mut texts: Query<&mut TextColor, With<Tone>>,
) {
    for row in &rows {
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
