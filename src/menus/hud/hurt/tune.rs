//! Tuning of the hurt layer: how long, how large and how strong each sign of a blow is.

/// Arcs that may show at once.
pub const SLOTS: usize = 6;

/// Seconds an arc shows in all, its hold and its fade together.
pub const LIFE: f32 = 1.0;

/// Seconds an arc holds its whole opacity before it fades.
pub const HOLD: f32 = 0.2;

/// Radians within which a new blow refreshes the arc already there instead of taking a slot.
pub const MERGE: f32 = 0.35;

/// Opacity of an arc at its centre for a light, a heavy and a crushing blow.
pub const PEAK: [f32; 3] = [0.35, 0.5, 0.65];

/// Radius of an arc as a share of the screen height, in percent, for a light, a heavy and a
/// crushing blow.
pub const RADIUS: [f32; 3] = [24.0, 32.0, 40.0];

/// Length of an arc along the edge it lies on over its depth into the screen, unitless.
pub const STRETCH: f32 = 1.6;

/// Share of its opacity an arc of a blocked or parried blow shows at, unitless.
pub const GUARDED: f32 = 0.5;

/// Opacity of the red edge at the peak of the strongest blow.
pub const VEIL_PEAK: f32 = 0.3;

/// Least strength of the red edge of a heavy blow that took any integrity, from 0 to 1.
pub const VEIL_FLOOR: f32 = 0.35;

/// Share of integrity a blow takes for the red edge to show at its whole strength, from 0 to 1.
pub const VEIL_LOSS: f32 = 0.1;

/// Share of its strength the red edge of a heavy blow shows at, beside a crushing one.
pub const VEIL_HEAVY: f32 = 0.75;

/// Seconds the red edge of a blow takes to fade from its peak.
pub const VEIL_LIFE: f32 = 0.6;

/// Least seconds between two red edges of blows: at most two a second, under the three flashes a
/// second of the guidelines.
pub const VEIL_GAP: f32 = 0.5;

/// Health under which the low-health edge shows, from 0 to 1: the robot is critical.
pub const LOW: f32 = crate::condition::tune::CRITICAL;

/// Opacity of the low-health edge just under [`LOW`].
pub const LOW_ALPHA: f32 = 0.1;

/// Opacity the low-health edge adds as the robot nears ruin.
pub const LOW_DEEP: f32 = 0.1;

/// Seconds of one slow pulse of the low-health edge: well under one change a second.
pub const LOW_PERIOD: f32 = 1.6;

/// Share of its opacity the low-health edge loses at the bottom of a pulse, unitless.
pub const LOW_SWING: f32 = 0.4;

/// Seconds the low-health edge takes to come or to clear.
pub const LOW_FADE: f32 = 0.5;

/// Seconds the crack of a broken shield takes to fade.
pub const CRACK_LIFE: f32 = 0.45;

/// Opacity of the crack of a broken shield when it shows.
pub const CRACK_PEAK: f32 = 0.8;

/// Share of its opacity the crack shows at when the flashes are reduced, unitless.
pub const CRACK_CALM: f32 = 0.5;

/// Width of a line of the crack, in logical pixels.
pub const CRACK_WIDTH: f32 = 2.0;
