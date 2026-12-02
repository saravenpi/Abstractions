//! Icons, drawn as glyphs of the Material Symbols Sharp icon font embedded in the binary.
//!
//! The look follows the owner's direction of 2026-11-20: square corners, no borders, no round
//! caps. The font is a subset of `MaterialSymbolsSharp[FILL,GRAD,opsz,wght].ttf`, instanced at
//! weight 400, FILL 0, GRAD 0, optical size 24, cut to the glyphs below. `packaging/icons.py`
//! builds it and writes `icon/codes.rs` from the list in `icon/names.rs`: to add an icon, add
//! one line there, its variant and its Material name, and run the script. The source and its commit
//! are in `packaging/icons.md`. The licence (Apache-2.0) is in `LICENSES/`. Icons are real
//! pictures with a name on screen somewhere: an icon never stands alone without a text, and
//! no black box sits behind it. Colour comes from the tokens of `ui::theme`: `ACCENT` for the
//! course, `PIN` for pins, `WARN` and `DANGER` for trouble, `TEXT` for home and the ship.

use bevy::asset::uuid_handle;
use bevy::prelude::*;
use bevy::text::LineHeight;

use super::style::Tone;
use super::text::Paint;
use super::theme;

/// Declares [`Icon`] from a list of `Variant => "material_name",` lines: the enum, whose variants
/// each carry the Material Symbols Sharp name of their glyph as their doc, and the list of all
/// of them, which must be as long as the table of codepoints.
macro_rules! icons {
    ($($variant:ident => $name:literal,)*) => {
        /// The icons the game uses. The doc of each is the Material Symbols Sharp name of its
        /// glyph.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Icon {
            $(#[doc = $name] $variant,)*
        }

        impl Icon {
            /// Every icon, in declaration order.
            pub const ALL: [Icon; super::CODEPOINTS.len()] = [$(Icon::$variant,)*];
        }
    };
}

mod codes;
mod names;

pub use codes::CODEPOINTS;
pub use names::Icon;

/// Bytes of the icon font file.
pub(super) const ICONS_TTF: &[u8] =
    include_bytes!("../../assets/fonts/material-symbols-sharp-subset.ttf");

/// Handle of the icon font asset, filled at startup.
pub const ICON_FONT: Handle<Font> = uuid_handle!("6c1f0a52-3d0e-4b6e-9a57-4f1d2c7b8e90");

impl Icon {
    /// Returns the codepoint of the icon in the icon font.
    pub const fn codepoint(self) -> char {
        CODEPOINTS[self as usize].1
    }

    /// Returns the icon as the text of a node that uses [`ICON_FONT`].
    pub fn glyph(self) -> String {
        self.codepoint().to_string()
    }
}

/// One icon on its 24 pixel grid, coloured by `paint`: a [`Tone`], which follows the button
/// around it, or a colour token.
pub fn icon(icon: Icon, paint: impl Paint) -> impl Bundle {
    icon_sized(icon, paint, theme::ICON)
}

/// The picture of an icon `size` pixels high, coloured by `paint`, with no node of its own: for
/// a mark that its screen places by hand, on a map or over the world. Without an icon it is
/// empty until its screen writes one. Its box is as high as its picture, whatever size it is
/// given later. Anywhere else an icon is an [`icon`].
pub fn picture(icon: impl Into<Option<Icon>>, paint: impl Paint, size: f32) -> impl Bundle {
    let glyph = icon.into().map(Icon::glyph).unwrap_or_default();
    (
        Text::new(glyph),
        TextFont::from_font_size(size).with_font(ICON_FONT),
        LineHeight::RelativeToFont(1.0),
        TextLayout::no_wrap(),
        paint.paint(),
    )
}

/// One icon drawn `size` pixels high, for marks that must stay out of the way. Its box is
/// `size` pixels square, so a line centres it and it stays on the grid.
pub fn icon_sized(icon: Icon, paint: impl Paint, size: f32) -> impl Bundle {
    (
        picture(icon, paint, size),
        Node {
            min_width: px(size),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// The room of one icon, holding `symbol` when there is one. A label without an icon keeps
/// the room, so that it lines up with labels that have one.
pub fn icon_slot(symbol: Option<Icon>, tone: Tone) -> impl Bundle {
    (
        Node {
            width: px(theme::ICON),
            height: px(theme::ICON),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            if let Some(symbol) = symbol {
                parent.spawn(icon(symbol, tone));
            }
        })),
    )
}

/// Puts the embedded font behind [`ICON_FONT`]. Does nothing in an app without text.
pub(super) fn load(fonts: Option<ResMut<Assets<Font>>>) {
    if let Some(mut fonts) = fonts
        && let Err(error) = fonts.insert(ICON_FONT.id(), Font::from_bytes(ICONS_TTF.to_vec()))
    {
        warn!("could not register the icon font: {error}");
    }
}
