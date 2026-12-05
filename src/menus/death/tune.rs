//! Tuning of the death sequence, in real seconds: the world may run slower meanwhile.

/// Seconds from the fall to the panel that says what happened.
pub const PANEL_AT: f32 = 1.5;

/// Seconds from the fall to the moment the respawn button takes a press.
pub const READY_AT: f32 = 2.5;

/// Share of its pace the world slows to while the robot falls, alone in the world, unitless.
pub const SLOW: f32 = 0.3;

/// Seconds the world takes to slow to [`SLOW`].
pub const EASE: f32 = 0.5;

/// Seconds the world stays clear after the fall, so the player sees the robot go down.
pub const VEIL_HOLD: f32 = 0.5;

/// Seconds from the fall to the moment the dark veil covers the world.
pub const VEIL_IN: f32 = 1.5;

/// Seconds the black veil takes to clear after the respawn.
pub const VEIL_OUT: f32 = 0.5;
