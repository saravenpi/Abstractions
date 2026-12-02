//! The special attacks of a boss: what each is called, how long it winds up and lasts, and the
//! gesture its body makes, which the player reads it from.

use super::kinds::Kind;
use super::timing::Attacking;
use super::tune::{AFTER, DASH, RAMPAGE, STRIKE};

/// Special attack a boss titan can telegraph and unleash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BossSpecial {
    /// The boss rears and stamps: a shockwave runs out over the ground from it and strikes where its
    /// ring passes a robot on the ground. A robot in the air over the ring takes nothing.
    SeismicSlam,
    /// The boss ducks its head, then sprints straight on and strikes what its body runs into, and
    /// stands open after.
    RampageCharge,
    /// The boss draws its head back, then throws 3 (Phase 1) or 5 (Phase 2) glowing bolts on an arc:
    /// each strikes only what its ball touches.
    BioBarrage,
}

impl BossSpecial {
    /// Returns the uppercase HUD callout label for this special attack.
    pub fn label(self) -> &'static str {
        match self {
            BossSpecial::SeismicSlam => "SEISMIC SLAM",
            BossSpecial::RampageCharge => "RAMPAGE CHARGE",
            BossSpecial::BioBarrage => "BIO BARRAGE",
        }
    }

    /// Returns the telegraph windup duration in seconds before impact or launch.
    pub fn windup(self) -> f32 {
        match self {
            BossSpecial::SeismicSlam => 1.15,
            BossSpecial::RampageCharge => 0.9,
            BossSpecial::BioBarrage => 0.85,
        }
    }

    /// Returns the seconds the whole special lasts: its windup, then the charge and the rest after
    /// it, or the moment a slam or a barrage takes to play out.
    pub fn length(self) -> f32 {
        match self {
            BossSpecial::RampageCharge => self.windup() + RAMPAGE.1 + RAMPAGE.2,
            _ => self.windup() + AFTER,
        }
    }

    /// Returns the gesture the body makes `timer` seconds into the special, as an attack whose blow
    /// arrives when the windup ends: it rears and stamps for a slam, ducks its horns for a charge and
    /// draws back then throws its head for a barrage.
    pub fn gesture(self, timer: f32) -> Attacking {
        let (kind, blow) = match self {
            BossSpecial::SeismicSlam => (Kind::Trample, DASH),
            BossSpecial::RampageCharge => (Kind::Charge, 0.0),
            BossSpecial::BioBarrage => (Kind::Lunge, STRIKE),
        };
        Attacking {
            kind,
            t: timer,
            wind: (self.windup() - blow).max(0.1),
            struck: true,
        }
    }
}
