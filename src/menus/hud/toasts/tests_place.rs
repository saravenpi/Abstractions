//! Tests of the place of the stack: at 1280 by 720 and at 3440 by 1440, at every interface size,
//! it stays clear of the hotbar and its prompt, the compass and its banner, the minimap, the
//! crosshair and the left half of the screen, where the instruments and the frame of the robot are.

use bevy::prelude::*;

use super::tune::{BOTTOM, GAP, HEIGHT, PAD, TALLEST, USUAL, WIDTH};
use crate::craft::pack::SLOTS;
use crate::craft::ui::hotbar;
use crate::menus::hud::minimap::widget;
use crate::menus::hud::{compass, needle};
use crate::settings::InterfaceSize;
use crate::ui::{theme, ui_scale};

/// The tallest toast is taller than the usual one.
const _: () = assert!(TALLEST > USUAL);

/// The windows the stack is checked in, in pixels.
const WINDOWS: [Vec2; 2] = [Vec2::new(1280.0, 720.0), Vec2::new(3440.0, 1440.0)];

/// Returns the size of the interface of `window` at the step `size`, in the logical pixels every
/// HUD measure is in.
fn screen(window: Vec2, size: InterfaceSize) -> Vec2 {
    window / ui_scale(window, size)
}

/// Returns the most room the stack takes on `screen`.
fn stack(screen: Vec2) -> Rect {
    let (right, foot) = (screen.x - theme::HUD_EDGE, screen.y - BOTTOM);
    Rect::new(right - WIDTH, foot - HEIGHT, right, foot)
}

/// Returns the room of the hotbar and of the prompt line over it, which is taken to be no wider
/// than the compass.
fn hotbar_room(screen: Vec2) -> Rect {
    let slots = SLOTS as f32;
    let wide = (slots * hotbar::SIDE + (slots - 1.0) * theme::S2).max(needle::WIDTH);
    let foot = screen.y - theme::HUD_EDGE;
    let top = foot - hotbar::SIDE - theme::S2 - theme::LINE_SMALL;
    Rect::new((screen.x - wide) * 0.5, top, (screen.x + wide) * 0.5, foot)
}

/// Returns the room of the compass and of the banner of places under it.
fn compass_room(screen: Vec2) -> Rect {
    let banner = theme::S4 + theme::LINE_HEADING + theme::S1 + theme::LINE_SMALL;
    let foot = theme::HUD_EDGE + compass::HEIGHT + banner;
    let half = needle::WIDTH * 0.5;
    Rect::new(
        screen.x * 0.5 - half,
        theme::HUD_EDGE,
        screen.x * 0.5 + half,
        foot,
    )
}

/// Returns the room of the minimap and its caption, in the top right corner.
fn minimap_room(screen: Vec2) -> Rect {
    let side = (screen.y * widget::SIDE / 1080.0).clamp(widget::LIMITS.0, widget::LIMITS.1);
    let right = screen.x - theme::HUD_EDGE;
    let foot = theme::HUD_EDGE + side + widget::CAPTION;
    Rect::new(right - side, theme::HUD_EDGE, right, foot)
}

/// Returns the room around the crosshair, the reticle included.
fn crosshair(screen: Vec2) -> Rect {
    Rect::from_center_half_size(screen * 0.5, Vec2::splat(theme::S6 * 2.0))
}

/// The stack overlaps nothing else of the HUD and stays on the screen, in both windows at every
/// interface size.
#[test]
fn the_stack_stays_clear_of_the_rest_of_the_hud() {
    for (window, size) in WINDOWS
        .into_iter()
        .flat_map(|w| InterfaceSize::ALL.map(|s| (w, s)))
    {
        let at = screen(window, size);
        let room = stack(at);
        let others = [
            ("hotbar", hotbar_room(at)),
            ("compass", compass_room(at)),
            ("minimap", minimap_room(at)),
            ("crosshair", crosshair(at)),
            ("left half", Rect::new(0.0, 0.0, at.x * 0.5, at.y)),
        ];
        for (name, other) in others {
            let overlap = room.intersect(other);
            assert!(
                overlap.is_empty(),
                "{name} at {window} {size:?}: {room:?} {other:?}"
            );
        }
        assert!(room.min.y >= theme::HUD_EDGE && room.max.x <= at.x - theme::HUD_EDGE);
    }
}

/// Every measure of the stack is a multiple of four pixels, and a toast of the usual height
/// holds a large title and one line of detail.
#[test]
fn the_measures_sit_on_the_four_pixel_grid() {
    for measure in [
        BOTTOM,
        GAP,
        HEIGHT,
        PAD.0,
        PAD.1,
        TALLEST,
        USUAL,
        WIDTH,
        theme::HUD_EDGE,
    ] {
        assert_eq!(measure % 4.0, 0.0, "{measure}");
    }
    assert!(USUAL >= 2.0 * PAD.1 + theme::LINE_BODY + theme::LINE_SMALL);
}
