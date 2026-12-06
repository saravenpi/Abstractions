//! What the robot condition corner reads from the body, the shield and the armor: whether it
//! shows at all, the fill of each part, the shield and the armor.

use bevy::prelude::*;

use super::units::percent;
use crate::condition::tune::CRITICAL;
use crate::condition::{Condition, PARTS, Part, Shield};
use crate::craft::Pack;
use crate::ui::theme;

/// Joules under its capacity at which a shield still reads as full.
const FULL: f32 = 0.5;

/// Returns the colour of a fill or a mark that reads `health`, the share left of one part: the
/// warning colour under half and the danger colour under a quarter.
pub fn tone(health: f32) -> Color {
    match health {
        low if low < 0.25 => theme::DANGER,
        mid if mid < 0.5 => theme::WARN,
        _ => theme::TEXT,
    }
}

/// What the corner shows for one state of the robot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// The body the figure draws.
    pub body: Condition,
    /// The part with the least health, and that health.
    pub worst: (Part, f32),
    /// The charged share of the shield, when one is worn.
    pub shield: Option<f32>,
    /// Whether the shield is filling back up.
    pub recharging: bool,
    /// The mean share of a blow that the worn armor stops over every part, when it stops any.
    pub armor: Option<f32>,
    /// The share of stamina left, while it is not whole.
    pub stamina: Option<f32>,
    /// Whether the robot ran out of stamina and is winded.
    pub winded: bool,
    /// Whether the repair station of the base mends the robot.
    pub mending: bool,
}

impl View {
    /// Reads the view from the body, the shield and the pack that holds the worn armor.
    pub fn read(body: &Condition, shield: Shield, pack: Option<&Pack>) -> View {
        let worst = Part::ALL
            .into_iter()
            .map(|part| (part, body.of(part)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((Part::Head, 1.0));
        let worn = shield.max > 0.0;
        let full = shield.now >= shield.max - FULL;
        let stopped = pack.map_or(0.0, |pack| {
            let sum: f32 = Part::ALL.into_iter().map(|p| pack.defense_for(p)).sum();
            sum / PARTS as f32
        });
        View {
            body: *body,
            worst,
            shield: worn.then(|| [shield.share(), 1.0][usize::from(full)]),
            recharging: worn && shield.delay <= 0.0 && !full,
            armor: (stopped > 0.0).then_some(stopped),
            stamina: None,
            winded: false,
            mending: false,
        }
    }

    /// Returns whether the corner shows: a part is hurt, the shield is not full or stamina is
    /// spent. A whole, rested body behind a full shield, or with none, shows nothing.
    pub fn shown(&self) -> bool {
        self.hurt() || self.stamina.is_some()
    }

    /// Returns the word after the shield meter: "Recharging" while it fills back up.
    pub fn shield_line(&self) -> &'static str {
        ["", "Recharging"][usize::from(self.recharging)]
    }

    /// Returns the head or the torso when the robot is critical and that part is what holds its
    /// health down: the part whose loss ends it, named once on the health line.
    pub fn fatal(&self) -> Option<Part> {
        let health = self.body.health();
        let vital = [Part::Head, Part::Torso].into_iter();
        let near = |part: &Part| self.body.of(*part) <= health + 1.0e-4;
        vital.filter(near).find(|_| health < CRITICAL)
    }

    /// Returns the armour line, "Armour 82%", or nothing without armour.
    pub fn armor_line(&self) -> String {
        self.armor.map_or_else(String::new, |stopped| {
            format!("Armour {}", percent(f64::from(stopped)))
        })
    }
}
