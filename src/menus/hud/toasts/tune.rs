//! Measures of the toast stack: how many show, where they stand and how long a waiting one is
//! still worth showing. Pixels are logical, at the 720 pixel reference.

use crate::craft::ui::hotbar;
use crate::ui::theme;

/// Toasts on screen at once. The rest wait in the queue.
pub const VISIBLE: usize = 3;

/// Toasts that may wait at once. Past it the lightest, oldest one is dropped.
pub const QUEUE: usize = 16;

/// Widest a toast gets, in pixels: five columns of the grid. Longer words wrap.
pub const WIDTH: f32 = theme::span(5);

/// Pixels between two toasts of the stack.
pub const GAP: f32 = theme::S2;

/// Pixels from the bottom of the screen to the foot of the stack: above the hotbar and the prompt
/// line over it, so the stack clears them at every window width.
pub const BOTTOM: f32 = theme::HUD_EDGE + hotbar::SIDE + theme::S2 + theme::LINE_SMALL + theme::S2;

/// Pixels a toast pads its words by, across and down.
pub const PAD: (f32, f32) = (theme::S3, theme::S2);

/// Height in pixels a toast is given in the stack: its padding, a title line of the large size
/// and one line of detail.
pub const USUAL: f32 = 2.0 * PAD.1 + theme::LINE_BODY + theme::LINE_SMALL;

/// Tallest a toast gets, in pixels, when its detail wraps to a second line. It is cut there.
pub const TALLEST: f32 = USUAL + theme::LINE_SMALL;

/// Tallest the whole stack gets, in pixels: every toast at its usual height. The stack is cut
/// there, so it never reaches the minimap above it.
pub const HEIGHT: f32 = VISIBLE as f32 * USUAL + (VISIBLE as f32 - 1.0) * GAP;

/// Seconds an ordinary toast may wait, behind a menu or a full stack, before it is stale and
/// dropped unseen.
pub const STALE_NOTE: f32 = 6.0;

/// Seconds a toast for something the player worked for may wait before it is dropped.
pub const STALE_GOOD: f32 = 10.0;

/// Seconds a toast the player should act on may wait before it is dropped. A toast for something
/// rare waits as long as it takes.
pub const STALE_WARN: f32 = 20.0;
