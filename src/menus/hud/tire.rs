//! What the robot condition corner reads of the stamina: a meter while it is not whole, and the
//! word "Winded" while the robot ran out, and whether the rest of the corner shows beside it.

use super::frame::View;
use crate::condition::Stamina;
use crate::condition::tune::DAMAGED;

impl View {
    /// Returns this view with `stamina`: its meter while it is not whole.
    pub fn with_stamina(self, stamina: &Stamina) -> View {
        View {
            stamina: (!stamina.full()).then(|| stamina.share()),
            winded: stamina.winded,
            ..self
        }
    }

    /// Returns the word after the stamina meter: "Winded" while the robot ran out.
    pub fn stamina_line(&self) -> &'static str {
        ["", "Winded"][usize::from(self.winded)]
    }

    /// Returns whether the figure and the lines of the body show: a part is hurt or the shield is
    /// not full. Spent stamina alone shows only its own meter.
    pub fn hurt(&self) -> bool {
        self.worst.1 < DAMAGED || self.shield.is_some_and(|share| share < 1.0)
    }
}
