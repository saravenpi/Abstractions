//! Pure editing of individual settings.

use bevy::prelude::KeyCode;

pub use super::binds::Bind;
use super::{fight, lights};
use crate::settings::{Graphics, Settings, hud_moved, render_step};
use crate::view::ViewPrefs;
use crate::world::RENDER_STEPS;

/// One editable setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    RenderDistance,
    RenderScale,
    AntiAliasing,
    LightingQuality,
    Shadows,
    ShadowDetail,
    ShadowDistance,
    CloudShadows,
    AutoExposure,
    WhiteBalance,
    LocalShadows,
    WaterGlint,
    WaterReflections,
    Vsync,
    Fullscreen,
    AmbientOcclusion,
    Bloom,
    Clouds,
    ShowFps,
    Fov,
    Sensitivity,
    InvertY,
    Master,
    Music,
    Effects,
    Range,
    Mono,
    CompanionVoice,
    VoiceVolume,
    OpenMic,
    Microphone,
    ViewFoot,
    ViewShip,
    HeadBob,
    AutoFollow,
    SpeedFx,
    CheckUpdates,
    Hitstop,
    WorldMarkers,
    Blood,
    DebugLog,
    Interface,
    HudSize,
    ReduceMotion,
    CrosshairSize,
    CrosshairColour,
    Toasts,
    QuestTracker,
    GrassDensity,
    SmallLife,
    Combat,
    ScreenShake,
    Flashes,
    Outline,
    HitIndicators,
    Key(Bind),
}

/// Moves a whole number by `dir` inside `lo..=hi`.
fn bump_int(value: u32, dir: i32, lo: u32, hi: u32) -> u32 {
    value.saturating_add_signed(dir).clamp(lo, hi)
}

/// Moves a render distance to the named step `dir` steps away, staying on the first and last.
fn bump_step(rings: u32, dir: i32) -> u32 {
    let last = RENDER_STEPS.len() as i32 - 1;
    let at = (render_step(rings) as i32 + dir).clamp(0, last);
    RENDER_STEPS[at as usize].1
}

/// Moves a value by `dir` tenths inside `lo..=hi`.
pub(super) fn bump_tenths(value: f32, dir: i32, lo: f32, hi: f32) -> f32 {
    (((value * 10.0).round() + dir as f32) / 10.0).clamp(lo, hi)
}

/// Returns the on/off flag a graphics field edits, if it is a toggle.
fn flag(graphics: &mut Graphics, field: Field) -> Option<&mut bool> {
    match field {
        Field::Shadows => Some(&mut graphics.shadows),
        Field::Vsync => Some(&mut graphics.vsync),
        Field::Fullscreen => Some(&mut graphics.fullscreen),
        Field::AmbientOcclusion => Some(&mut graphics.ambient_occlusion),
        Field::Bloom => Some(&mut graphics.bloom),
        Field::Clouds => Some(&mut graphics.clouds),
        Field::ShowFps => Some(&mut graphics.show_fps),
        _ => None,
    }
}

/// Steps a graphics setting by `dir`. Toggles flip and numbers move and clamp.
fn step_graphics(g: &mut Graphics, field: Field, dir: i32) {
    if let Some(flag) = flag(g, field) {
        *flag = !*flag;
        return;
    }
    match field {
        Field::RenderDistance => g.render_distance = bump_step(g.render_distance, dir),
        Field::RenderScale => g.render_scale = g.render_scale.moved(dir),
        Field::AntiAliasing => g.anti_aliasing = g.anti_aliasing.moved(dir),
        Field::Fov => g.fov = bump_int(g.fov, dir * 5, 60, 110),
        Field::GrassDensity => g.grass = g.grass.moved(dir),
        _ => lights::step(g, field, dir),
    }
}

/// Steps a camera setting by `dir`: the two views switch between first and third person, the
/// comfort options flip, the speed effects move by tenths.
fn step_view(view: &mut ViewPrefs, field: Field, dir: i32) {
    match field {
        Field::SpeedFx => view.speed_fx = bump_tenths(view.speed_fx, dir, 0.0, 1.0),
        Field::ViewFoot => view.on_foot = view.on_foot.toggled(),
        Field::ViewShip => view.ship = view.ship.toggled(),
        Field::HeadBob => view.head_bob = !view.head_bob,
        Field::AutoFollow => view.auto_follow = !view.auto_follow,
        _ => {}
    }
}

/// Steps a setting by `dir`. Toggles flip, numbers move and clamp, keys are untouched.
pub fn step(settings: &mut Settings, field: Field, dir: i32) {
    let (c, a, play) = (
        &mut settings.controls,
        &mut settings.audio,
        &mut settings.gameplay,
    );
    step_graphics(&mut settings.graphics, field, dir);
    step_view(&mut settings.view, field, dir);
    fight::step(play, field, dir);
    match field {
        Field::Sensitivity => c.mouse_sensitivity = bump_tenths(c.mouse_sensitivity, dir, 0.1, 3.0),
        Field::InvertY => c.invert_y = !c.invert_y,
        Field::Master => a.master = bump_tenths(a.master, dir, 0.0, 1.0),
        Field::Music => a.music = bump_tenths(a.music, dir, 0.0, 1.0),
        Field::Effects => a.effects = bump_tenths(a.effects, dir, 0.0, 1.0),
        Field::Range => a.range = a.range.toggled(),
        Field::Mono => a.mono = !a.mono,
        Field::CompanionVoice => a.companion = a.companion.moved(dir),
        Field::CheckUpdates => settings.updates.check_at_launch ^= true,
        Field::WorldMarkers => play.set_markers(play.markers().moved(dir)),
        Field::Blood => play.blood = !play.blood,
        Field::Interface => play.interface = play.interface.moved(dir),
        Field::HudSize => play.hud_size = hud_moved(play.hud_size, dir),
        Field::ReduceMotion => play.reduce_motion = !play.reduce_motion,
        Field::CrosshairSize => play.crosshair.size = play.crosshair.resized(dir),
        Field::CrosshairColour => play.crosshair.colour = play.crosshair.colour.moved(dir),
        Field::Toasts => play.toasts = play.toasts.moved(dir),
        Field::SmallLife => play.small_life = play.small_life.moved(dir),
        Field::Hitstop => play.hitstop = bump_tenths(play.hitstop, dir, 0.0, 1.0),
        _ => {}
    }
}

/// Assigns a key to an action.
pub fn set_key(settings: &mut Settings, bind: Bind, key: KeyCode) {
    *bind.slot(&mut settings.controls.keys) = key;
}
