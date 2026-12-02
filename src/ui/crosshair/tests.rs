//! Tests of the crosshair picture: at the default it is the old look to the pixel, every size
//! multiplies every measure and keeps it whole, and every colour stands apart from the others.

use bevy::prelude::*;

use super::{EDGE, Part, at, base, drawn, edge, reach, tone};
use crate::settings::{Crosshair, CrosshairColour};
use crate::ui::theme;

/// Every piece of the crosshair: the dot, the four ticks and the four corners.
fn parts() -> Vec<Part> {
    let ticks = (0..4).map(Part::Tick);
    let corners = (0..4).map(Part::Corner);
    std::iter::once(Part::Dot)
        .chain(ticks)
        .chain(corners)
        .collect()
}

/// Returns `colour` as its four sRGB channels.
fn channels(colour: Color) -> [f32; 4] {
    let colour = colour.to_srgba();
    [colour.red, colour.green, colour.blue, colour.alpha]
}

/// At the default the dot is 2 pixels square at the centre in the crosshair token, the ticks
/// are 2 by 8 at 16 pixels from the centre, 8 with an animal in reach, and the corners of the
/// hit mark are 4 square at 12 pixels: the measures before the options existed.
#[test]
fn the_default_is_the_old_look() {
    let look = Crosshair::default();
    let (dot, fill, line) = drawn(Part::Dot, look, false);
    assert_eq!(dot, at([-1.0, -1.0, 2.0, 2.0]));
    assert_eq!(fill.0, theme::CROSSHAIR);
    assert_eq!(line.color, Color::NONE);
    let rest = [
        [-1.0, -24.0, 2.0, 8.0],
        [16.0, -1.0, 8.0, 2.0],
        [-1.0, 16.0, 2.0, 8.0],
        [-24.0, -1.0, 8.0, 2.0],
    ];
    let close = [
        [-1.0, -16.0, 2.0, 8.0],
        [8.0, -1.0, 8.0, 2.0],
        [-1.0, 8.0, 2.0, 8.0],
        [-16.0, -1.0, 8.0, 2.0],
    ];
    let corners = [
        [-14.0, -14.0, 4.0, 4.0],
        [10.0, -14.0, 4.0, 4.0],
        [10.0, 10.0, 4.0, 4.0],
        [-14.0, 10.0, 4.0, 4.0],
    ];
    let ticks = [0, 1, 2, 3].map(Part::Tick);
    assert_eq!(ticks.map(|tick| tick.place(1.0, false)), rest);
    assert_eq!(ticks.map(|tick| tick.place(1.0, true)), close);
    let marks = [0, 1, 2, 3].map(Part::Corner);
    assert_eq!(marks.map(|mark| mark.place(1.0, false)), corners);
    assert_eq!(reach(1.0), 24.0);
}

/// Soft white paints the ticks and the hit mark in the two text tokens, as before, and no
/// piece of it has an edge.
#[test]
fn soft_white_keeps_the_text_tokens() {
    let soft = CrosshairColour::Soft;
    assert_eq!(tone(soft, true), theme::TEXT);
    assert_eq!(tone(soft, false), theme::TEXT_2);
    let look = Crosshair::default();
    for part in parts() {
        for lit in [false, true] {
            assert_eq!(drawn(part, look, lit).2.color, Color::NONE, "{part:?}");
        }
    }
    assert_eq!(drawn(Part::Tick(0), look, false).1.0, theme::TEXT_2);
    assert_eq!(drawn(Part::Tick(0), look, true).1.0, theme::TEXT);
}

/// Every size multiplies every measure of every piece by its factor, and keeps every width and
/// length a whole number of pixels and every offset on a half pixel at most.
#[test]
fn every_size_scales_every_piece_on_whole_pixels() {
    for size in Crosshair::SIZES {
        let look = Crosshair { size, ..default() };
        let factor = size as f32 / 100.0;
        for part in parts() {
            for lit in [false, true] {
                let (whole, placed) = (part.place(1.0, lit), part.place(look.scale(), lit));
                assert_eq!(placed, whole.map(|v| v * factor), "{size} {part:?}");
                let [left, top, width, height] = placed;
                assert_eq!([width.fract(), height.fract()], [0.0, 0.0], "{size}");
                assert_eq!([(left * 2.0).fract(), (top * 2.0).fract()], [0.0, 0.0]);
                assert_eq!(drawn(part, look, lit).0, at(placed), "{size} {part:?}");
            }
        }
        assert_eq!(reach(look.scale()), 24.0 * factor);
    }
    let largest = Crosshair {
        size: 300,
        ..default()
    };
    assert_eq!(
        drawn(Part::Dot, largest, false).0,
        at([-3.0, -3.0, 6.0, 6.0])
    );
}

/// Every colour reaches every piece: the dot and a lit piece are opaque in it, a piece at rest
/// is the same colour at the opacity of the secondary text, and the colours other than the
/// three whites all differ.
#[test]
fn every_colour_paints_every_piece() {
    for colour in CrosshairColour::ALL {
        let look = Crosshair {
            colour,
            ..default()
        };
        let [red, green, blue, _] = channels(base(colour));
        assert_eq!(channels(base(colour))[3], 1.0, "{colour:?}");
        if colour != CrosshairColour::Soft {
            assert_eq!(drawn(Part::Dot, look, false).1.0, base(colour));
        }
        for part in parts().into_iter().skip(1) {
            let lit = channels(drawn(part, look, true).1.0);
            let rest = channels(drawn(part, look, false).1.0);
            assert_eq!(lit, [red, green, blue, 1.0], "{colour:?} {part:?}");
            assert_eq!(rest, [red, green, blue, 0.72], "{colour:?} {part:?}");
        }
    }
    let mut seen: Vec<[u32; 3]> = CrosshairColour::ALL
        .map(|colour| channels(base(colour)))
        .map(|[r, g, b, _]| [r.to_bits(), g.to_bits(), b.to_bits()])
        .to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), CrosshairColour::ALL.len() - 2);
}

/// Only the edged white has an edge: black, one pixel wide outside the piece, and as opaque as
/// the fill it surrounds, so it fades with a hit mark and is gone with it.
#[test]
fn only_the_edged_white_has_an_edge() {
    for colour in CrosshairColour::ALL {
        let line = edge(colour, base(colour));
        let edged = colour == CrosshairColour::Edged;
        assert_eq!(line.color != Color::NONE, edged, "{colour:?}");
        assert_eq!((line.width, line.offset), (px(1), px(0)));
    }
    let edged = CrosshairColour::Edged;
    assert_eq!(edge(edged, theme::TEXT).color, EDGE);
    assert_eq!(edge(edged, theme::TEXT.with_alpha(0.5)).color.alpha(), 0.5);
    assert_eq!(edge(edged, Color::NONE).color.alpha(), 0.0);
}
