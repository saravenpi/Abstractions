//! The end of a repair: once the station of the base has made the robot whole, a toast says so.
//! The rising chime that goes with it is the body voice of `audio::vitals`.

use bevy::prelude::*;

use crate::condition::Condition;
use crate::home::Bay;
use crate::screens::Screen;
use crate::ui::{Icon, Toast, Weight};

/// Returns the toast of a repair that made the robot whole.
pub fn repaired() -> Toast {
    Toast::note(Icon::Repair, "Fully repaired").weighing(Weight::Good)
}

/// Says "Fully repaired" when the station stops on a whole robot. It stops by itself then, and
/// a robot that steps out of the cradle half mended hears nothing.
fn announce(
    (bay, condition): (Res<Bay>, Res<Condition>),
    mut working: Local<bool>,
    mut toasts: MessageWriter<Toast>,
) {
    let stopped = *working && !bay.working;
    *working = bay.working;
    if stopped && condition.intact() {
        toasts.write(repaired());
    }
}

/// Registers the toast of the end of a repair, while the station changes in a world.
pub(in crate::menus::hud) fn plugin(app: &mut App) {
    app.add_message::<Toast>().add_systems(
        Update,
        announce
            .run_if(resource_exists_and_changed::<Bay>)
            .run_if(in_state(Screen::Gameplay)),
    );
}
