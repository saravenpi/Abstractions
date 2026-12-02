//! Sample toasts, in dev builds only: one key writes a toast of each weight, to look at the stack
//! and to let the probe take a picture of it.

use bevy::prelude::*;

use crate::ui::{Icon, Toast, Weight};

/// The key that writes one toast of each weight.
pub const KEY: KeyCode = KeyCode::F9;

/// Returns one toast of each weight, from the lightest: the fourth waits for a free place.
pub fn samples() -> [Toast; 4] {
    [
        Toast::note(Icon::Pack, "Iron ore +3"),
        Toast::note(Icon::Workshop, "Made a flint axe").weighing(Weight::Good),
        Toast::note(Icon::Pack, "Pack full")
            .with_detail("Drop something or wear a backpack")
            .weighing(Weight::Warn),
        Toast::note(Icon::Planet, "Kepler 4 b")
            .with_detail("First visit: now on the charts")
            .weighing(Weight::Great),
    ]
}

/// Writes the sample toasts when [`KEY`] goes down.
pub fn fire(keys: Res<ButtonInput<KeyCode>>, mut toasts: MessageWriter<Toast>) {
    if !keys.just_pressed(KEY) {
        return;
    }
    for toast in samples() {
        toasts.write(toast);
    }
}
