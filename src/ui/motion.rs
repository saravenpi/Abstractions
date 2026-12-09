//! Durations of every interface animation, in seconds.
//!
//! Rules: ease-out only, no bounce, no overshoot, no looping pulse except the warp spool bar.
//! The title slideshow loops, but it is a slow cross-fade between still pictures, never a pulse.

/// Fade of hints, banners, tooltips and HUD elements that change context.
pub const FADE: f32 = 0.12;
/// Fade of a panel as it enters.
pub const PANEL_FADE: f32 = 0.16;
/// Distance in pixels a panel slides toward its edge while it enters.
pub const PANEL_SLIDE: f32 = 8.0;
/// Cross-fade of the map picture when the level changes.
pub const LEVEL_FADE: f32 = 0.20;
/// Seconds the map takes to glide 95 percent of the way onto what a click focuses, on every
/// level: the lens eases out onto its goal and never overshoots it.
pub const FOCUS_GLIDE: f32 = 0.25;
/// Time the pointer rests on an icon before its tooltip shows.
pub const TOOLTIP_DELAY: f32 = 0.4;
/// Seconds from one picture of the title slideshow to the next, the cross-fade included.
pub const SLIDE: f32 = 12.0;
/// Seconds of the cross-fade between two pictures of the title slideshow, at the end of [`SLIDE`].
pub const SLIDE_FADE: f32 = 1.5;
/// Seconds a toast takes to enter: it fades in and slides [`TOAST_SLIDE`] pixels to its place.
pub const TOAST_IN: f32 = 0.16;
/// Seconds a toast takes to fade out once its hold is over.
pub const TOAST_OUT: f32 = 0.24;
/// Distance in pixels a toast slides in from, on the side of the screen edge. Reduce motion sets
/// it to nothing: the toast only fades.
pub const TOAST_SLIDE: f32 = 16.0;
/// Seconds an ordinary toast holds between its entry and its exit.
pub const TOAST_NOTE: f32 = 2.5;
/// Seconds a toast for something the player worked for holds.
pub const TOAST_GOOD: f32 = 3.5;
/// Seconds a toast the player should act on holds.
pub const TOAST_WARN: f32 = 5.0;
/// Seconds a toast for something rare holds.
pub const TOAST_GREAT: f32 = 6.0;
/// Seconds the quest step stays over the game after it appears, under the guide hints Briefly.
pub const GUIDE: f32 = 5.0;

/// Returns `t` eased out: fast at the start, slow at the end. `t` is clamped to 0 to 1.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

/// Returns `alpha` moved `dt` seconds toward 1 when `shown`, toward 0 otherwise, in [`FADE`]
/// seconds for the whole way.
pub fn approach(alpha: f32, shown: bool, dt: f32) -> f32 {
    let step = dt / FADE;
    match shown {
        true => (alpha + step).min(1.0),
        false => (alpha - step).max(0.0),
    }
}

/// Returns the share of the way left that a glide of [`FOCUS_GLIDE`] covers in `dt` seconds.
/// Taken every frame it eases out: 95 percent of the way in [`FOCUS_GLIDE`] seconds, whatever
/// the frame rate.
pub fn glide(dt: f32) -> f32 {
    1.0 - (-dt * 20.0_f32.ln() / FOCUS_GLIDE).exp()
}
