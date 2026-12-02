//! What the robot condition corner reads of the stamina: a meter while it is not whole, and the
//! word "Winded" while the robot ran out.

use super::frame::View;
use crate::condition::Stamina;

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
}
