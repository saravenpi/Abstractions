//! The colours of the crosshair. The design rules keep the colours of interface chrome to the
//! tokens of the theme. The crosshair is not chrome: its colour is an accessibility choice of
//! the player, who picks the one they see best over a bright sky, a dark cave and water. So the
//! colours offered are named here, beside the picture they paint, and nothing else may use them.
//!
//! The default, soft white, is the look before the choice existed: the dot in
//! [`theme::CROSSHAIR`], the ticks and the hit mark in [`theme::TEXT`] and [`theme::TEXT_2`].
//! Yellow and cyan differ from the ground by lightness and on the blue to yellow axis, which
//! red-green colour blindness keeps. Magenta holds for blue-yellow colour blindness. Edged
//! white needs no colour at all: its black edge reads over a bright ground, its white over a
//! dark one.

use bevy::prelude::*;

use super::{Part, at};
use crate::settings::{Crosshair, CrosshairColour};
use crate::ui::theme;

/// Yellow of the crosshair.
pub const YELLOW: Color = Color::srgb(1.0, 0.92, 0.0);
/// Cyan of the crosshair.
pub const CYAN: Color = Color::srgb(0.0, 1.0, 1.0);
/// Magenta of the crosshair.
pub const MAGENTA: Color = Color::srgb(1.0, 0.0, 1.0);
/// Green of the crosshair.
pub const GREEN: Color = Color::srgb(0.0, 1.0, 0.0);
/// The edge of the edged white crosshair: black.
pub const EDGE: Color = Color::srgb(0.0, 0.0, 0.0);

/// Width of the edge of the edged white crosshair, in pixels, at every size.
const EDGE_WIDTH: f32 = 1.0;

/// Opacity of a piece at rest: a tick with nothing in reach, the mark of a blow that glanced
/// off. It is the opacity of [`theme::TEXT_2`], so soft white stays what it was.
const REST: f32 = 0.72;

/// Returns the opaque colour `colour` names.
pub const fn base(colour: CrosshairColour) -> Color {
    match colour {
        CrosshairColour::Soft | CrosshairColour::White | CrosshairColour::Edged => theme::TEXT,
        CrosshairColour::Yellow => YELLOW,
        CrosshairColour::Cyan => CYAN,
        CrosshairColour::Magenta => MAGENTA,
        CrosshairColour::Green => GREEN,
    }
}

/// Returns the fill of a tick or of the hit mark in `colour`: opaque when `lit`, an animal in
/// reach or a clean blow, and at rest otherwise.
pub fn tone(colour: CrosshairColour, lit: bool) -> Color {
    match lit {
        true => base(colour),
        false => base(colour).with_alpha(REST),
    }
}

/// Returns the edge of a piece filled with `fill`: black and as opaque as the fill for the
/// edged white, and none for every other colour. It lies outside the piece and moves nothing.
pub fn edge(colour: CrosshairColour, fill: Color) -> Outline {
    let shade = match colour {
        CrosshairColour::Edged => EDGE.with_alpha(fill.alpha()),
        _ => Color::NONE,
    };
    Outline::new(px(EDGE_WIDTH), px(0), shade)
}

/// Returns `part` as `look` draws it: its node from the centre, its fill and its edge. A tick
/// is `lit` and close to the centre while an animal is in reach.
pub fn drawn(part: Part, look: Crosshair, lit: bool) -> (Node, BackgroundColor, Outline) {
    let fill = match (part, look.colour) {
        (Part::Dot, CrosshairColour::Soft) => theme::CROSSHAIR,
        (Part::Dot, colour) => base(colour),
        (_, colour) => tone(colour, lit),
    };
    let node = at(part.place(look.scale(), lit));
    (node, BackgroundColor(fill), edge(look.colour, fill))
}
