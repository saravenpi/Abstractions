//! The reset button of the map: it shows the whole view again, the whole chart of a diagram or
//! the whole planet, with its zoom and its pan. It is dimmed while the view is whole already,
//! and it shows no key hint.

use bevy::math::DVec2;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::Activate;

use super::desk::Scope;
use crate::computer::Lens;
use crate::map::level::{Level, WHOLE, framed};
use crate::map::sight::Sight;
use crate::map::surface::Surface;
use crate::ui::{Icon, Skin, Tip, button};

/// Marks the button that shows the whole view again.
#[derive(Component)]
pub struct ResetView;

/// Returns the button: a pill with the picture of a reset and the words `Reset view`, and a
/// tip that says what it does.
pub fn reset_button() -> impl Bundle {
    let words = button(1, Icon::Reload, "Reset view", Skin::Glass);
    (ResetView, Tip("Show the whole view again"), words)
}

/// Returns `goal` with the whole planet in view: the zoom of the whole planet, centred, in the
/// shape of `goal`.
pub fn whole_goal(goal: Sight) -> Sight {
    framed(Sight {
        zoom: WHOLE,
        centre: DVec2::ZERO,
        ..goal
    })
}

/// Returns true when the view is whole already: the whole chart of a diagram, or the whole
/// planet the flat map is glided to.
pub fn is_whole(level: Level, lens: Lens, goal: Sight) -> bool {
    match level {
        Level::Chart => lens == Lens::default(),
        Level::Planet(_) => goal.zoom == WHOLE && goal.centre == DVec2::ZERO,
    }
}

/// Dims the button while the view is whole already, and lights it once the view leaves it.
pub(super) fn gate(
    (level, scope, surface): (Res<Level>, Res<Scope>, Res<Surface>),
    buttons: Query<(Entity, Has<InteractionDisabled>), With<ResetView>>,
    mut commands: Commands,
) {
    let whole = is_whole(*level, scope.lens, surface.goal);
    for (button, disabled) in &buttons {
        if whole && !disabled {
            commands.entity(button).insert(InteractionDisabled);
        } else if !whole && disabled {
            commands.entity(button).remove::<InteractionDisabled>();
        }
    }
}

/// Shows the whole view when the reset button is pressed: the whole diagram at once, or the
/// whole planet, which the flat map glides to.
pub(super) fn reset(
    press: On<Activate>,
    buttons: Query<(), With<ResetView>>,
    level: Res<Level>,
    mut scope: ResMut<Scope>,
    mut surface: ResMut<Surface>,
) {
    if buttons.get(press.entity).is_err() {
        return;
    }
    match *level {
        Level::Chart => (scope.lens, scope.goal) = (Lens::default(), None),
        Level::Planet(_) => surface.goal = whole_goal(surface.goal),
    }
}

#[cfg(test)]
#[path = "reset_tests.rs"]
mod tests;
