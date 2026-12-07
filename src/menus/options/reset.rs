//! Putting one tab of the settings back on its defaults: every row the tab shows, and nothing
//! another tab shows. The defaults of the keys are physical keys, the same places on every
//! keyboard layout.

use super::Tab;
use super::field::{Bind, set_key};
use crate::settings::Settings;

/// Puts every setting `tab` shows back on its default in `settings`.
pub fn reset(settings: &mut Settings, tab: Tab) {
    let base = Settings::default();
    match tab {
        Tab::Graphics => settings.graphics = base.graphics,
        Tab::Controls => controls(settings, &base),
        Tab::Ship => keys(settings, &base, ship_only()),
        Tab::Audio => settings.audio = base.audio,
        Tab::General => general(settings, &base),
        Tab::Access => access(settings, &base),
        Tab::Help => {}
    }
}

/// Returns the binds the ship tab shows: every key of the ship but the view key and the two voice
/// keys, which are on the controls tab.
pub fn ship_only() -> impl Iterator<Item = Bind> {
    let shared = |bind: &Bind| matches!(bind, Bind::View | Bind::Pack | Bind::Talk | Bind::Radio);
    Bind::SHIP.into_iter().filter(move |bind| !shared(bind))
}

/// Puts the keys of `binds` in `settings` back on those of `base`.
fn keys(settings: &mut Settings, base: &Settings, binds: impl IntoIterator<Item = Bind>) {
    for bind in binds {
        set_key(settings, bind, bind.key(&base.controls.keys));
    }
}

/// Puts the mouse, the camera and the keys on foot of `settings` back on those of `base`, and
/// keeps the keys only the ship tab shows.
fn controls(settings: &mut Settings, base: &Settings) {
    let (mouse, from) = (&mut settings.controls, &base.controls);
    (mouse.mouse_sensitivity, mouse.invert_y) = (from.mouse_sensitivity, from.invert_y);
    keys(settings, base, Bind::FOOT);
    let (view, from) = (&mut settings.view, &base.view);
    (view.on_foot, view.ship, view.auto_follow) = (from.on_foot, from.ship, from.auto_follow);
}

/// Puts the rows of the general tab of `settings` back on those of `base`.
fn general(settings: &mut Settings, base: &Settings) {
    let (play, from) = (&mut settings.gameplay, &base.gameplay);
    (play.blood, play.small_life, play.combat) = (from.blood, from.small_life, from.combat);
    play.debug_log = from.debug_log;
    settings.updates.check_at_launch = base.updates.check_at_launch;
}

/// Puts the rows of the accessibility tab of `settings` back on those of `base`: seeing, the
/// crosshair and motion.
fn access(settings: &mut Settings, base: &Settings) {
    let (play, from) = (&mut settings.gameplay, &base.gameplay);
    (
        play.interface,
        play.hud_size,
        play.toasts,
        play.quest_tracker,
    ) = (
        from.interface,
        from.hud_size,
        from.toasts,
        from.quest_tracker,
    );
    (play.world_markers, play.markers_minimal) = (from.world_markers, from.markers_minimal);
    (play.outline, play.hit_indicators, play.crosshair) =
        (from.outline, from.hit_indicators, from.crosshair);
    (play.reduce_motion, play.hitstop, play.shake, play.flashes) =
        (from.reduce_motion, from.hitstop, from.shake, from.flashes);
    let (view, from) = (&mut settings.view, &base.view);
    (view.head_bob, view.speed_fx) = (from.head_bob, from.speed_fx);
}
