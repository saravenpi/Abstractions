//! Tuning constants of the HUD.

/// Seconds the prompt offers the orbital cruise or the flight home, once a flight, after the
/// cruise first becomes ready.
pub const OFFER_SECONDS: f32 = 6.0;

/// Metres from the base, on its own planet, past which the prompt offers to fly home.
pub const HOME_FAR: f64 = 5_000.0;

/// Seconds between two refreshes of the flight instruments and the prompt line.
pub const REFRESH: f32 = 0.1;

/// Seconds between two refreshes of the coordinates line.
pub const COORDS_EVERY: f32 = 0.1;

/// Seconds between two refreshes of the climate line.
pub const CLIMATE_EVERY: f32 = 0.5;
