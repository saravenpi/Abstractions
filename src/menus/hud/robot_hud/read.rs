//! What the corner writes of the health of the robot: the number, the repair under way or the
//! word "Critical" near the fall, and the hurt parts with what each costs.

use super::super::frame::View;
use super::super::units::percent;
use bevy::prelude::Color;

use crate::condition::Part;
use crate::condition::tune::CRITICAL;
use crate::craft::mend::tune::STATION_RATE;
use crate::ui::theme;
use crate::ui::units::duration;

/// Health of a part under which its line shows what it costs, from 0 to 1.
pub const COSTLY: f32 = 0.75;

/// Lines of hurt parts shown at most.
pub const COSTS: usize = 3;

impl View {
    /// Returns how near the robot is to falling, from 1 (whole) to 0.
    pub fn health(&self) -> f32 {
        self.body.health()
    }

    /// Returns the health line, "Health 64%".
    pub fn health_line(&self) -> String {
        format!("Health {}", percent(f64::from(self.health())))
    }

    /// Returns whether the robot is near falling: its health is under [`CRITICAL`].
    pub fn critical(&self) -> bool {
        self.health() < CRITICAL
    }

    /// Returns this view with the repair station at work on the robot or not.
    pub fn with_mending(self, mending: bool) -> View {
        View { mending, ..self }
    }

    /// Returns the words after the health: "Repairing, 4 s to whole" while the station works,
    /// "Critical" near the fall, else nothing.
    pub fn state_line(&self) -> String {
        let left = (1.0 - self.worst.1).max(0.0) / STATION_RATE;
        match (self.mending, self.critical()) {
            (true, _) => format!("Repairing, {} to whole", duration(f64::from(left).ceil())),
            (false, true) => "Critical".to_string(),
            (false, false) => String::new(),
        }
    }

    /// Returns the colour of the words after the health: the danger colour near the fall, plain
    /// while the station mends.
    pub fn state_tone(&self) -> Color {
        [theme::DANGER, theme::TEXT][usize::from(self.mending)]
    }

    /// Returns the hurt part of `rank`, worst first, among those under [`COSTLY`].
    pub fn costly(&self, rank: usize) -> Option<Part> {
        let hurt = self.body.damaged().into_iter();
        hurt.filter(|part| self.body.of(*part) < COSTLY).nth(rank)
    }

    /// Returns the line of the hurt part of `rank`, "Left leg 20%: slower", or nothing.
    pub fn cost_line(&self, rank: usize) -> String {
        self.costly(rank).map_or_else(String::new, |part| {
            let health = percent(f64::from(self.body.of(part)));
            format!("{} {health}: {}", part.name(), self.body.cost(part))
        })
    }
}
