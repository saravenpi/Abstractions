//! What the hands do to the map besides clicking: the wheel, the trackpad, the pinch and the
//! zoom keys, the same on every level.
//!
//! The wheel of a mouse turns by lines and zooms, and so do a pinch and the zoom keys. A
//! trackpad or a smooth wheel scrolls by pixels, a swipe of two fingers, and pans, as a map
//! does. A drag pans too.

use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

use super::map::SIZE;

/// Pixels around a mark within which the pointer is on it.
pub const REACH: f32 = 10.0;

/// Pixels the pointer travels with the button held before a click becomes a drag.
pub const SLOP: f32 = 3.0;

/// How much closer one notch of the wheel brings the map, the same on every level.
pub const ZOOM_STEP: f32 = 1.5;

/// Pixels of an up or down scroll by pixels worth one notch of the wheel: a Mac reports its
/// mouse wheel and its trackpad in pixels.
pub const PIXELS_PER_NOTCH: f32 = 40.0;

/// Seconds between two clicks on the same thing that still count as a double click.
pub const DOUBLE_CLICK: f32 = 0.4;

/// The key that shows the whole level again.
pub const RESET_KEY: KeyCode = KeyCode::Digit0;

/// Notches of the wheel a zoom key is worth each second it is held.
pub const KEY_ZOOM: f32 = 6.0;

/// The keys that zoom, each with the way it zooms: closer for plus, farther for minus.
pub const ZOOM_KEYS: [(KeyCode, f32); 4] = [
    (KeyCode::Equal, 1.0),
    (KeyCode::NumpadAdd, 1.0),
    (KeyCode::Minus, -1.0),
    (KeyCode::NumpadSubtract, -1.0),
];

/// What the hands did to the map lately: how fast it drifts after a drag and the pinch of
/// this frame.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Hand {
    /// Speed of the map in map pixels per second, kept while dragging and coasting after.
    pub drift: Vec2,
    /// Pinch of this frame: the share the trackpad gesture grew by, closer when positive.
    pub pinch: f32,
}

/// Returns the notches the wheel turned this frame, closer when positive. Scrolling up or down
/// zooms whatever reports it, a wheel by lines or a Mac by pixels, [`PIXELS_PER_NOTCH`] a notch.
pub fn turn(scroll: &AccumulatedMouseScroll) -> f32 {
    match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / PIXELS_PER_NOTCH,
    }
}

/// Returns the pixels of the screen a sideways swipe moved the picture by this frame. Only the
/// sideways part of a scroll by pixels pans: up and down zoom, see [`turn`].
pub fn swipe(scroll: &AccumulatedMouseScroll) -> Vec2 {
    match scroll.unit {
        MouseScrollUnit::Line => Vec2::ZERO,
        MouseScrollUnit::Pixel => Vec2::new(scroll.delta.x, 0.0),
    }
}

/// Returns the notches the zoom keys held turn in `dt` seconds.
pub fn zoom_keys(keys: &ButtonInput<KeyCode>, dt: f32) -> f32 {
    let held = ZOOM_KEYS.iter().filter(|(key, _)| keys.pressed(*key));
    held.map(|(_, way)| way).sum::<f32>() * KEY_ZOOM * dt
}

/// Returns the map pixels that `pixels` of the screen are on a map `side` pixels high.
pub fn to_map(pixels: Vec2, side: f32) -> Vec2 {
    match side > 0.0 {
        true => pixels * SIZE / side,
        false => pixels,
    }
}

impl Hand {
    /// Returns the notches this frame zooms by, from the `wheel` and the pinch.
    pub fn notches(&self, wheel: f32) -> f32 {
        wheel + (1.0 + self.pinch).max(0.1).ln() / ZOOM_STEP.ln()
    }
}

/// Adds up the pinch of this frame.
fn gather(mut pinches: MessageReader<PinchGesture>, mut hand: ResMut<Hand>) {
    let pinch = pinches.read().map(|pinch| pinch.0).sum();
    if hand.pinch != pinch {
        hand.pinch = pinch;
    }
}

/// Registers the hands, which start still each time the map opens.
pub(super) fn plugin(app: &mut App) {
    let still = |mut hand: ResMut<Hand>| *hand = Hand::default();
    app.init_resource::<Hand>()
        .add_systems(OnEnter(super::Computer::Open), still)
        .add_systems(
            Update,
            gather
                .before(super::Input)
                .run_if(super::open::ready)
                .run_if(resource_exists::<Messages<PinchGesture>>),
        );
}
