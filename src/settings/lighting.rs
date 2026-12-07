//! The lighting options of the graphics settings, and the four global presets that set all
//! visual quality options together while preserving display preferences (`vsync`, `fullscreen`,
//! `fov`, `show_fps`). High and Ultra mirror the actors in calm water, Low and Medium do not.
//!
//! Every option only decides how much of the light the game computes. The lights themselves,
//! the sun, the moon, the lamps and the glow of living things, are always there.

use serde::{Deserialize, Serialize};

use super::aa::AntiAliasing;
use super::grass::GrassDensity;
use super::model::Graphics;
use super::reflect::{Reflections, Stored};
use super::scale::RenderScale;
use super::shadows::{ShadowDetail, ShadowReach};

/// A lighting preset. `Custom` is what the options read when they match none of the four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
    Ultra,
    Custom,
}

impl Quality {
    /// The four presets, from the lightest to the heaviest.
    pub const PRESETS: [Quality; 4] =
        [Quality::Low, Quality::Medium, Quality::High, Quality::Ultra];

    /// Returns the name shown in the menu.
    pub fn name(self) -> &'static str {
        match self {
            Quality::Low => "Low",
            Quality::Medium => "Medium",
            Quality::High => "High",
            Quality::Ultra => "Ultra",
            Quality::Custom => "Custom",
        }
    }
}

/// The lighting options that [`Graphics`] does not already hold. A file is read through
/// [`Stored`], which gives a file without the water reflections those of its preset.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(from = "Stored")]
pub struct Lighting {
    /// Size of the shadow maps.
    pub shadow_detail: ShadowDetail,
    /// How far the sun casts shadows.
    pub shadow_reach: ShadowReach,
    /// Whether the clouds shade the ground, the plants and the props. Ultra enables it by default,
    /// and Low, Medium and High keep it off. Files written before it was opt-in saved it as
    /// `cloud_shadows`, which is no longer read.
    pub cloud_shade: bool,
    /// Whether the camera exposure follows the light, as an eye adapts. Off keeps one exposure.
    pub auto_exposure: bool,
    /// Whether the camera adapts its white to the colour of the light, as an eye does.
    pub white_balance: bool,
    /// Whether the lamp of the robot casts shadows.
    pub local_shadows: bool,
    /// Whether the sea shows the glint of the sun and the moon, not only the sky.
    pub water_glint: bool,
    /// What calm water mirrors besides the sky: nothing, or the actors near it.
    pub reflections: Reflections,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            shadow_detail: ShadowDetail::High,
            shadow_reach: ShadowReach::Normal,
            cloud_shade: false,
            auto_exposure: true,
            white_balance: true,
            local_shadows: false,
            water_glint: true,
            reflections: Reflections::Actors,
        }
    }
}

/// Returns shadow flags and dimensions `(shadows, detail, reach, local)` for `quality`.
fn shadow_of(quality: Quality) -> (bool, ShadowDetail, ShadowReach, bool) {
    match quality {
        Quality::Low => (false, ShadowDetail::Low, ShadowReach::Near, false),
        Quality::Medium => (true, ShadowDetail::Low, ShadowReach::Normal, false),
        Quality::High => (true, ShadowDetail::High, ShadowReach::Normal, false),
        _ => (true, ShadowDetail::Ultra, ShadowReach::Far, true),
    }
}

impl Graphics {
    /// Builds a preset copy of `self`, replacing all visual quality fields and keeping display
    /// preferences (`vsync`, `fullscreen`, `fov`, `show_fps`).
    fn preset(
        &self,
        view: (RenderScale, AntiAliasing, u32, GrassDensity),
        quality: Quality,
    ) -> Graphics {
        let (shadows, detail, reach, local_shadows) = shadow_of(quality);
        let high = matches!(quality, Quality::High | Quality::Ultra);
        let not_low = quality != Quality::Low;
        Graphics {
            render_scale: view.0,
            anti_aliasing: view.1,
            render_distance: view.2,
            grass: view.3,
            shadows,
            ambient_occlusion: high,
            bloom: not_low,
            clouds: not_low,
            lighting: Lighting {
                shadow_detail: detail,
                shadow_reach: reach,
                cloud_shade: quality == Quality::Ultra,
                auto_exposure: not_low,
                white_balance: not_low,
                local_shadows,
                water_glint: not_low,
                reflections: Reflections::of(detail),
            },
            ..self.clone()
        }
    }

    /// Returns the options a global quality preset sets, or `self` unchanged for `Custom`. Only
    /// display and interface preferences (`vsync`, `fullscreen`, `fov`, `show_fps`) are preserved.
    pub fn with_quality(&self, quality: Quality) -> Graphics {
        let view = match quality {
            Quality::Low => (RenderScale::Half, AntiAliasing::Off, 3, GrassDensity::Low),
            Quality::Medium => (
                RenderScale::ThreeQuarter,
                AntiAliasing::Fxaa,
                4,
                GrassDensity::Medium,
            ),
            Quality::High => (
                RenderScale::ThreeQuarter,
                AntiAliasing::Smaa,
                8,
                GrassDensity::High,
            ),
            Quality::Ultra => (
                RenderScale::Native,
                AntiAliasing::Smaa,
                16,
                GrassDensity::High,
            ),
            Quality::Custom => return self.clone(),
        };
        self.preset(view, quality)
    }

    /// Returns the preset whose options these are, or `Custom`.
    pub fn quality(&self) -> Quality {
        let same = |quality: Quality| self.with_quality(quality) == *self;
        Quality::PRESETS
            .into_iter()
            .find(|&quality| same(quality))
            .unwrap_or(Quality::Custom)
    }

    /// Moves to the preset `dir` steps away, staying on the first and the last. From `Custom`
    /// a step goes to the nearest end of the way it points.
    pub fn step_quality(&mut self, dir: i32) {
        let last = Quality::PRESETS.len() as i32 - 1;
        let at = Quality::PRESETS.iter().position(|&q| q == self.quality());
        let next = match at {
            Some(at) => (at as i32 + dir).clamp(0, last),
            None if dir < 0 => 0,
            None => last,
        };
        *self = self.with_quality(Quality::PRESETS[next as usize]);
    }
}
