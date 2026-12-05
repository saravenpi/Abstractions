//! Whether the HUD shows: it shows while the player controls the game, and the interface takes
//! the HUD size while it does.

use bevy::prelude::*;

use super::HudRoot;
use crate::ui::HudShown;

/// Shows the HUD while the player controls the game or types in the chat over it, and tells the
/// interface, which then takes the HUD size.
pub(super) fn show(
    In(control): In<bool>,
    mut roots: Query<&mut Visibility, With<HudRoot>>,
    shown: Option<ResMut<HudShown>>,
) {
    let wanted = [Visibility::Hidden, Visibility::Inherited][usize::from(control)];
    for mut visibility in &mut roots {
        visibility.set_if_neq(wanted);
    }
    if let Some(mut shown) = shown {
        shown.set_if_neq(HudShown(control));
    }
}

/// Gives the menus back the size of the interface once the game is left.
pub(super) fn forget(shown: Option<ResMut<HudShown>>) {
    if let Some(mut shown) = shown {
        shown.set_if_neq(HudShown(false));
    }
}
