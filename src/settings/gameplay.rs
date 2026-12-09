//! Gameplay options: how a fight feels, apart from the picture, the controls and the sound.

use serde::{Deserialize, Serialize};

use super::crosshair::Crosshair;
use super::shake::Shake;

/// How large the interface is drawn, as a share of the size its window gives it.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InterfaceSize {
    /// Three quarters of the usual size.
    Small,
    /// The size that follows the window height.
    #[default]
    Normal,
    /// One and a quarter times the usual size.
    Large,
}

impl InterfaceSize {
    /// Every step, from the smallest.
    pub const ALL: [InterfaceSize; 3] = [Self::Small, Self::Normal, Self::Large];

    /// Returns the factor the step multiplies the scale of the window height by.
    pub const fn factor(self) -> f32 {
        match self {
            Self::Small => 0.75,
            Self::Normal => 1.0,
            Self::Large => 1.25,
        }
    }

    /// Returns the name of the step with its share, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Small => "Small 75%",
            Self::Normal => "Normal 100%",
            Self::Large => "Large 125%",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(1) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}

/// How much small life is drawn around the player: the swarms, flutterers, glows, crawlers and
/// skaters of the ambient tier. Fewer is a subset of more: a swarm seen at Few is seen at Full.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SmallLife {
    /// None at all.
    Off,
    /// Half as many groups.
    Few,
    /// As many as the place supports.
    #[default]
    Full,
}

impl SmallLife {
    /// Every step, from none.
    pub const ALL: [SmallLife; 3] = [Self::Off, Self::Few, Self::Full];

    /// Returns the share of the groups the place supports that are drawn.
    pub const fn factor(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Few => 0.5,
            Self::Full => 1.0,
        }
    }

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Few => "Few",
            Self::Full => "Full",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(2) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}

/// Gameplay options.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Gameplay {
    /// Strength of the hitstop and its shake, from 0 (off) to 1 (full): the short freeze of the robot
    /// and the animal it struck at the moment of a hit.
    pub hitstop: f32,
    /// Whether pins, the course and other markers show over the world, with an arrow at the
    /// edge of the screen when they are out of view.
    pub world_markers: bool,
    /// True to keep only the markers the player tracks and friends over the world: the Minimal
    /// step of [`super::WorldMarkers`]. It means nothing while `world_markers` is off.
    pub markers_minimal: bool,
    /// True to show the blood of a wound: the spurts and the stains. The bleeding itself goes on
    /// either way.
    pub blood: bool,
    /// How large the interface is, the HUD and the menus together.
    pub interface: InterfaceSize,
    /// How large the HUD over the game is, in percent of the size of the interface: one of
    /// [`super::HUD_SIZES`]. The menus keep the size of the interface.
    pub hud_size: u8,
    /// True to calm what moves on its own: the title pictures do not drift, toasts and progress
    /// bars do not slide, the low-health edge does not breathe, the static of a hurt head is slow
    /// and the dust of a boss is thinner. It governs no camera shake and no flash: Screen shake
    /// and Flashes do.
    pub reduce_motion: bool,
    /// The size and the colour of the crosshair.
    pub crosshair: Crosshair,
    /// Which toasts show, the short messages that say something happened.
    pub toasts: super::Toasts,
    /// When the current quest step shows over the game. A file that sets the old quest tracker
    /// switch still loads.
    #[serde(alias = "quest_tracker", deserialize_with = "super::hints::read")]
    pub guide_hints: super::GuideHints,
    /// How much small life is drawn around the player.
    pub small_life: SmallLife,
    /// How hard fights are.
    pub combat: super::Combat,
    /// How much the camera shakes and punches in a fight.
    pub shake: Shake,
    /// How bright the flashes of a fight are.
    pub flashes: super::Flashes,
    /// How strongly the thing the crosshair aims at is outlined.
    pub outline: super::Outline,
    /// How strongly the HUD shows the blows the robot takes.
    pub hit_indicators: super::HitIndicators,
    /// Blows the player has landed by holding the left mouse button, counted up to the number past
    /// which the prompt stops naming the hold.
    pub held_blows: u8,
    /// True to write the debug lines of the game to its log as well, for a bug report. The
    /// environment variable `ABSTRACTIONS_LOG=debug` turns them on whatever this says.
    pub debug_log: bool,
}

impl Gameplay {
    /// Returns how much a hitstop shakes and kicks the camera of the robot that struck: its
    /// strength, and nothing with Screen shake off.
    pub fn hitstop_camera(&self) -> f32 {
        self.hitstop.clamp(0.0, 1.0) * self.shake.on()
    }
}

impl Default for Gameplay {
    fn default() -> Self {
        Self {
            hitstop: 1.0,
            world_markers: true,
            markers_minimal: false,
            blood: true,
            interface: InterfaceSize::Normal,
            hud_size: super::HUD_USUAL,
            reduce_motion: false,
            crosshair: Crosshair::default(),
            toasts: super::Toasts::All,
            guide_hints: super::GuideHints::Briefly,
            small_life: SmallLife::Full,
            combat: super::Combat::Normal,
            shake: Shake::Low,
            flashes: super::Flashes::Full,
            outline: super::Outline::Subtle,
            hit_indicators: super::HitIndicators::Full,
            held_blows: 0,
            debug_log: false,
        }
    }
}
