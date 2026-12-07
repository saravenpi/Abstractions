//! The state of the largest animal of a planet in a fight: how hurt it is, when it may attack again,
//! the attack it is making, where it is in its combo, and its rage.

use bevy::prelude::*;

pub use super::boss_special::{Beat, BossSpecial};
use super::fight::plan::Plan;
use super::fight::tune::COMBO_REST;
use crate::combat::Phase;

/// The fight of one of the largest animals of a planet, on each of them as it is drawn.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BossMind {
    /// 1 above half its health, 2 once it is wounded below it and attacks more often, 3 once it is
    /// near death below a quarter and strings its longest, fastest combos.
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
    /// Where it is in its combos, and the way it has seen the robot move.
    pub plan: Plan,
    /// The phase of the attack last told to the animation, the effects and the sounds.
    pub said: Option<Phase>,
}

impl BossMind {
    /// Returns the mind of an animal that is whole and has not attacked yet.
    pub fn new() -> Self {
        Self {
            phase: 1,
            special_cd: COMBO_REST.0,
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
            plan: Plan::default(),
            said: None,
        }
    }

    /// Marks the animal wounded when `hp_share` is under a half and near death under a quarter, and
    /// enraged when its rage wakes (see [`super::fight::brain::rage::Rage::wake`]): each brings its
    /// next combo closer. Returns true on the frame one happens, once, so it growls.
    pub fn check_enrage(&mut self, hp_share: f32) -> bool {
        let raged = self.plan.rage.wake(hp_share);
        let phase = 1 + u8::from(hp_share < 0.5) + u8::from(hp_share < 0.25);
        let wounded = phase > self.phase;
        if wounded {
            self.phase = phase;
        }
        if wounded || raged {
            self.special_cd = self.special_cd.min(self.cooldown());
        }
        wounded || raged
    }

    /// Returns the seconds between two combos at the Normal level of the "Combat" setting: fewer
    /// once it is wounded, fewer near death, fewer while enraged, and more while tired after its
    /// rage.
    pub fn cooldown(&self) -> f32 {
        let rest = match self.phase {
            0 | 1 => COMBO_REST.0,
            2 => COMBO_REST.1,
            _ => COMBO_REST.2,
        };
        rest * self.plan.rage.pace()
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
        self.said = None;
    }

    /// Ends the attack and starts the wait before the next, stretched by `grit`: the beat of the next
    /// step of its combo, or the rest between two combos after the last.
    pub fn finish(&mut self, grit: f32) {
        self.active = None;
        self.timer = 0.0;
        self.special_cd = grit * self.plan.next().unwrap_or(self.cooldown());
    }
}

impl Default for BossMind {
    fn default() -> Self {
        Self::new()
    }
}
