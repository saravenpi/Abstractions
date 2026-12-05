//! Sample toasts, in dev builds only: the chat command `/toast` writes a toast of each weight, or
//! the one of the weight it names, to look at the stack.

use crate::ui::{Icon, Toast, Weight};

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
