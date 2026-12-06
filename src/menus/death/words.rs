//! What the panel of the death sequence writes: where the robot fell, what it lost, and the
//! respawn button.

use super::fallen::Fallen;
use crate::ui::Icon;
use crate::ui::units::distance;

impl Fallen {
    /// Returns where the robot fell to the metre, "840 m from the base", or that it fell on another
    /// planet.
    pub fn place_line(&self) -> String {
        self.from_base.map_or_else(
            || "Away from the planet of the base".to_string(),
            |metres| format!("{} from the base", distance(metres.round())),
        )
    }

    /// Returns the line of what was lost, or nothing when the robot carried nothing.
    pub fn loss_line(&self) -> &'static str {
        ["", "Your gear waits where it fell"][usize::from(self.carried)]
    }

    /// Returns the icon of the respawn button: the base on its planet, else a fresh start.
    pub fn button_icon(&self) -> Icon {
        [Icon::Reload, Icon::Home][usize::from(self.from_base.is_some())]
    }

    /// Returns the label of the respawn button: at the base on its planet, else where it fell.
    pub fn button_line(&self) -> &'static str {
        ["Respawn", "Respawn at base"][usize::from(self.from_base.is_some())]
    }
}
