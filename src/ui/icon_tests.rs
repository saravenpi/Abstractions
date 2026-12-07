//! Font tests: every icon has a glyph in the embedded icon font, and the embedded
//! interface font is an OpenType file with the characters the game writes.

use std::collections::HashSet;

use bevy::prelude::*;

use super::font::INTERFACE_OTF;
use super::font_rig::{be16, glyph_index, table};
use super::icon::{CODEPOINTS, ICONS_TTF, Icon};
use super::theme;

/// Every icon maps to a glyph of the embedded font, and no two icons share a codepoint.
#[test]
fn every_icon_has_a_glyph_in_the_embedded_font() {
    assert_eq!(&ICONS_TTF[..4], [0, 1, 0, 0]);
    for (at, icon) in Icon::ALL.into_iter().enumerate() {
        assert_eq!(
            CODEPOINTS[at].0, icon,
            "the table follows the declaration order"
        );
        let index = glyph_index(ICONS_TTF, icon.codepoint());
        assert!(index > 0, "{icon:?} has no glyph");
        assert_eq!(icon.glyph().chars().count(), 1);
    }
    let codes: HashSet<char> = Icon::ALL.iter().map(|icon| icon.codepoint()).collect();
    assert_eq!(codes.len(), Icon::ALL.len());
    assert_eq!(
        glyph_index(ICONS_TTF, 'A'),
        0,
        "the parser finds glyphs everywhere"
    );
}

/// Non-ASCII characters the interface writes across units, headings, hints and bindings.
const UI_GLYPHS: &str = "°…×—²§¨´¡º½ß€";

/// Returns the mean advance width of printable non-space ASCII glyphs as a share of `unitsPerEm`.
fn average_ascii_advance(data: &[u8]) -> f32 {
    let units = be16(data, table(data, b"head") + 18) as f32;
    let metrics = be16(data, table(data, b"hhea") + 34);
    let hmtx = table(data, b"hmtx");
    let total: f32 = ('!'..='~')
        .map(|c| {
            let glyph = glyph_index(data, c);
            be16(data, hmtx + 4 * glyph.min(metrics - 1)) as f32 / units
        })
        .sum();
    total / ('!'..='~').count() as f32
}

/// The interface font is an OpenType file Bevy takes as a font asset, it has a glyph for every
/// printable ASCII character and required UI symbol, and its mean ASCII advance sits within budget.
#[test]
fn the_interface_font_loads_and_covers_ascii() {
    assert_eq!(&INTERFACE_OTF[..4], b"OTTO");
    let font = Font::from_bytes(INTERFACE_OTF.to_vec());
    assert_eq!(font.data.len(), INTERFACE_OTF.len());
    for c in ' '..='~' {
        assert!(glyph_index(INTERFACE_OTF, c) > 0, "no glyph for {c:?}");
    }
    for c in UI_GLYPHS.chars() {
        assert!(glyph_index(INTERFACE_OTF, c) > 0, "no glyph for {c:?}");
    }
    let avg = average_ascii_advance(INTERFACE_OTF);
    assert!(
        avg > 0.45 && avg < theme::GLYPH_ASPECT,
        "average ASCII advance {avg}"
    );
}
