//! Units of the flight instruments: heights, speeds, levers and the lift-off margin as short
//! readable text.

pub use crate::ui::units::speed;
use crate::ui::units::{distance, fixed};

/// Formats a height in metres as a distance. A height below the reference keeps its sign.
pub fn height(metres: f64) -> String {
    let shown = distance(metres.abs());
    match metres < 0.0 && shown != "0 m" {
        true => format!("-{shown}"),
        false => shown,
    }
}

/// Formats a fraction as a whole percentage: 0.654 reads "65 %".
pub fn percent(fraction: f64) -> String {
    format!("{}%", fixed(fraction * 100.0, 0))
}

/// Formats a health as a whole percentage rounded down, so a reading under a threshold never
/// shows the threshold, and never 0 while any is left: 0.249 reads "24%", 0.004 reads "1%".
pub fn health(fraction: f32) -> String {
    let tenths = (fraction * 1000.0).round() / 10.0;
    format!("{}%", tenths.floor().max(f32::from(fraction > 0.0)))
}

/// Formats a lift-off margin, the push of the lift nozzles over the weight of the ship on the
/// ground under it: 1.384 reads "1.38 x weight", and under 1 the world would hold the ship.
pub fn lift(margin: f64) -> String {
    match margin >= 1.0 {
        true => format!("{} x weight", fixed(margin, 2)),
        false => "too heavy".to_string(),
    }
}
