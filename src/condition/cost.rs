//! What a hurt part costs the robot, in a few words the HUD writes after its name and health.

use super::tune::BROKEN;
use super::{Condition, Part};

impl Condition {
    /// Returns what `part` at its present health costs the robot, in words: a leg slows it, or
    /// makes it crawl with the other leg as hurt; an arm swings weaker, or is broken and holds
    /// nothing; a wing lifts less, a boot thrusts less; the head and the torso end the robot at 0.
    pub fn cost(&self, part: Part) -> &'static str {
        let health = self.of(part);
        match part {
            Part::Head | Part::Torso => "fatal at 0%",
            Part::LegL | Part::LegR if self.crawling() => "crawling",
            Part::LegL | Part::LegR => "slower",
            Part::ArmL | Part::ArmR if health < BROKEN => "holds nothing",
            Part::ArmL | Part::ArmR => "weaker swing",
            Part::WingL | Part::WingR => "less lift",
            Part::BootL | Part::BootR => "less thrust",
        }
    }
}
