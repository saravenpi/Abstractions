//! Tuning constants of the HUD.

/// Seconds the prompt offers the orbital cruise or the flight home, once a flight, after the
/// cruise first becomes ready.
pub const OFFER_SECONDS: f32 = 6.0;

/// Metres from the base, on its own planet, past which the prompt offers to fly home.
pub const HOME_FAR: f64 = 5_000.0;
