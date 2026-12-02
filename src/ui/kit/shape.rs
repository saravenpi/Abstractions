//! The heights of the controls of the kit. Corners come from the radius tokens of the theme:
//! buttons are pills, rows and fields take `RADIUS_S`, cards `RADIUS_M`, dialogs `RADIUS_L`.
//! Nothing has a border: fill, tone and space tell things apart.

use crate::ui::theme;

/// Height of a control: a button, a tab, a row of one line. The smallest hit target.
pub const CONTROL: f32 = theme::ROW_HEIGHT;

/// Height of a large control: a text field, and the one main action of a screen.
pub const CONTROL_LARGE: f32 = theme::LINE_HEADING;
