//! The state of the largest animal of a planet in a fight: how hurt it is, when it may attack again,
//! and the attack it is making.

use bevy::prelude::*;

pub use super::boss_special::{Beat, BossSpecial};

/// Seconds between two attacks of an animal that is not badly hurt.
const BASE_CD: f32 = 7.5;

/// The fight of one of the largest animals of a planet, on each of them as it is drawn.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BossMind {
    /// 1 above half its health, 2 once it is wounded below it and attacks more often.
    pub phase: u8,
    /// Seconds before it may start its next attack.
    pub special_cd: f32,
    /// The attack it is making, if any.
    pub active: Option<BossSpecial>,
    /// Seconds since that attack began.
    pub timer: f32,
    /// The flat unit way of the attack in the frame of the animal: where it aimed, and for a charge
    /// the way it runs now.
    pub target_dir: Vec3,
    /// True once the body struck the robot in this attack.
    pub landed: bool,
    /// The spans of the attack, from the size of the body.
    pub beat: Beat,
    /// True once the attack sent what it sends once: the ring of dust of a stomp, the globs of a
    /// spit, the first stride of a charge.
    pub sent: bool,
    /// Metres per second the body runs at in a charge.
    pub pace: f32,
    /// The robot of another player the attack goes for, or nothing for the robot of this machine.
    pub foe: Option<Entity>,
    /// Seconds before the machine that steers the animal tells the others of the attack again.
    pub echo: f32,
    /// True once the animal growled for this attack.
    pub voiced: bool,
}

impl BossMind {
    /// Returns the mind of an animal that is whole and has not attacked yet.
    pub fn new() -> Self {
        Self {
            phase: 1,
            special_cd: 4.5,
            active: None,
            timer: 0.0,
            target_dir: Vec3::NEG_Z,
            landed: false,
            beat: Beat::default(),
            sent: false,
            pace: 0.0,
            foe: None,
            echo: 0.0,
            voiced: false,
        }
    }

    /// Marks the animal wounded when `hp_share` is under a half, which shortens the wait before its
    /// next attack by 30%, and returns true on the frame it happens.
    pub fn check_enrage(&mut self, hp_share: f32) -> bool {
        if self.phase == 1 && hp_share < 0.5 {
            self.phase = 2;
            self.special_cd *= 0.7;
            return true;
        }
        false
    }

    /// Returns the seconds between two attacks: 30% fewer once it is wounded.
    pub fn cooldown(&self) -> f32 {
        if self.phase >= 2 {
            BASE_CD * 0.7
        } else {
            BASE_CD
        }
    }

    /// Returns how many globs one [`BossSpecial::Spit`] throws: 3, and 5 once it is wounded.
    pub fn globs(&self) -> usize {
        if self.phase >= 2 { 5 } else { 3 }
    }

    /// Returns the attack it is winding up, while nothing of it can harm yet.
    pub fn winding(&self) -> Option<BossSpecial> {
        self.active.filter(|_| self.timer < self.beat.wind)
    }

    /// Starts `special` along the flat unit `way` in the frame of the animal, with the spans `beat`.
    pub fn begin(&mut self, special: BossSpecial, way: Vec3, beat: Beat) {
        self.active = Some(special);
        self.timer = 0.0;
        self.target_dir = way;
        self.landed = false;
        self.beat = beat;
        self.sent = false;
        self.pace = 0.0;
        self.foe = None;
        self.echo = 0.0;
        self.voiced = false;
    }

    /// Ends the attack and starts the wait before the next.
    pub fn finish(&mut self) {
        self.active = None;
        self.timer = 0.0;
        self.special_cd = self.cooldown();
    }
}

impl Default for BossMind {
    fn default() -> Self {
        Self::new()
    }
}
