//! Rage: an animal that lost a share of its health or was staggered twice in a run grows enraged. It
//! then waits less between its attacks and delays more of them, and the largest animal makes the
//! combos of its wounded phase. It tells it with its voice. After a while the rage burns out and the
//! animal is tired: it winds up and recovers slower and waits longer, the opening Monster Hunter
//! gives after an enraged spell.

use super::tune::{RAGE_BREAKS, RAGE_HURT, RAGE_PACE, RAGE_RUN, RAGE_TIME};

/// The temper of an animal in a fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    /// As it always fights.
    Calm,
    /// Enraged, for the seconds left.
    Angry(f32),
    /// Tired after its rage, for the seconds left.
    Tired(f32),
}

/// The rage of an animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rage {
    /// Its temper now.
    pub mood: Mood,
    /// Staggers in the run under way.
    pub breaks: u8,
    /// Seconds since its last stagger.
    pub since: f32,
    /// Share of its health it had when it last grew enraged, or when its rage was first allowed.
    pub mark: f32,
    /// True when the level of the "Combat" setting lets it grow enraged.
    pub on: bool,
}

impl Default for Rage {
    fn default() -> Self {
        Self {
            mood: Mood::Calm,
            breaks: 0,
            since: 0.0,
            mark: 1.0,
            on: false,
        }
    }
}

impl Rage {
    /// Counts a stagger: a run of them enrages the animal.
    pub fn broke(&mut self) {
        if self.since > RAGE_RUN {
            self.breaks = 0;
        }
        self.breaks = self.breaks.saturating_add(1);
        self.since = 0.0;
    }

    /// Returns true when the animal, with `health` of its health left, grows enraged now, and makes
    /// it so: calm, allowed to, and either [`RAGE_HURT`] of its health lost since the mark or
    /// [`RAGE_BREAKS`] staggers in a run.
    pub fn wake(&mut self, health: f32) -> bool {
        if !self.on {
            self.mark = health;
            return false;
        }
        let hurt = health < self.mark - RAGE_HURT;
        let wakes = self.mood == Mood::Calm && (hurt || self.breaks >= RAGE_BREAKS);
        if wakes {
            (self.mood, self.breaks, self.mark) = (Mood::Angry(RAGE_TIME.0), 0, health);
        }
        wakes
    }

    /// Moves the rage on by `dt` seconds: an enraged animal tires once its rage is spent, and a tired
    /// one calms.
    pub fn tick(&mut self, dt: f32) {
        self.since += dt;
        self.mood = match self.mood {
            Mood::Angry(left) if left > dt => Mood::Angry(left - dt),
            Mood::Angry(_) => Mood::Tired(RAGE_TIME.1),
            Mood::Tired(left) if left > dt => Mood::Tired(left - dt),
            _ => Mood::Calm,
        };
    }

    /// Returns true while the animal is enraged.
    pub fn angry(&self) -> bool {
        matches!(self.mood, Mood::Angry(_))
    }

    /// Returns true while the animal is tired after its rage.
    pub fn tired(&self) -> bool {
        matches!(self.mood, Mood::Tired(_))
    }

    /// Returns the share every wait between two attacks takes: less while enraged, more while tired.
    pub fn pace(&self) -> f32 {
        match self.mood {
            Mood::Calm => 1.0,
            Mood::Angry(_) => RAGE_PACE.0,
            Mood::Tired(_) => RAGE_PACE.1,
        }
    }
}
