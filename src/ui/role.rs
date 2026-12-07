//! Text roles. A role fixes the size of a text and its line height, both tokens of the theme,
//! so every text box has a known height and its baseline a known place in it. No caller sets
//! a font size or a line height: `ui::text` makes every text from a role.
//!
//! The layout engine knows no baseline of a text, so the place of a baseline is worked out
//! here, the way the text engine does it. The font, Magnetik Medium, rises [`ASCENT`] sizes
//! and falls [`DESCENT`]. The text engine rounds each to a whole pixel, shares what the line
//! height leaves between above and below, the larger half below, and puts the baseline that
//! far under the top of the box:
//!
//! | Role | Size | Line | Baseline under the top | Line middle over the baseline |
//! | --- | --- | --- | --- | --- |
//! | `Small` | 16 | 24 | 17 | 5 |
//! | `Body` | 20 | 28 | 21 | 7 |
//! | `Heading` | 32 | 40 | 31 | 11 |
//! | `Title` | 72 | 80 | 64 | 24 |
//!
//! A text put in a `ui::Line` of another role takes the box of that role and stands on its
//! baseline: see [`stand`]. The middle of a line is within a pixel of the middle of a capital
//! on `Small`, `Body` and `Heading`, so an icon or a box centred on a line is centred on its
//! capitals.

use bevy::prelude::*;
use bevy::text::LineHeight;

use super::line::seat;
use super::theme;

/// Rise of Magnetik Medium over its baseline, as a share of the font size.
pub const ASCENT: f32 = 2004.0 / 2048.0;

/// Fall of Magnetik Medium under its baseline, as a share of the font size.
pub const DESCENT: f32 = 587.0 / 2048.0;

/// Height of the capitals of Magnetik Medium, as a share of the font size.
#[cfg(test)]
pub const CAPITAL: f32 = 1434.0 / 2048.0;

/// What a text is on its screen. It sets the size and the line height. A text in a `ui::Line`
/// is seated on the baseline of the line when it is spawned.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[component(on_add = seat)]
pub enum Role {
    /// The name of the game on the title screen.
    Title,
    /// The heading of a page and a banner.
    Heading,
    /// A card title, a menu item, a primary button and the name of a setting.
    Body,
    /// Everything else: HUD text, list rows, facts, hints and key names. The smallest text.
    Small,
}

impl Role {
    /// Every role, from the largest.
    pub const ALL: [Role; 4] = [Role::Title, Role::Heading, Role::Body, Role::Small];

    /// Returns the font size of the role, in pixels at the 720 reference.
    pub const fn size(self) -> f32 {
        match self {
            Role::Title => theme::FONT_TITLE,
            Role::Heading => theme::FONT_HEADING,
            Role::Body => theme::FONT_BODY,
            Role::Small => theme::FONT_SMALL,
        }
    }

    /// Returns the line height of the role: the height of the box of one line of its text.
    pub const fn line(self) -> f32 {
        match self {
            Role::Title => theme::LINE_TITLE,
            Role::Heading => theme::LINE_HEADING,
            Role::Body => theme::LINE_BODY,
            Role::Small => theme::LINE_SMALL,
        }
    }

    /// Returns the character width budget of the role, from [`theme::GLYPH_ASPECT`].
    pub const fn glyph(self) -> f32 {
        theme::GLYPH_ASPECT * self.size()
    }

    /// Returns how far under the top of its box the baseline of the role is, in logical
    /// pixels, when one logical pixel is `scale` pixels of the screen. See [`baseline`].
    pub fn baseline_at(self, scale: f32) -> f32 {
        baseline(self.size(), self.line(), scale)
    }

    /// Returns how far under the top of its box the baseline of the role is, at the 720
    /// reference.
    pub fn baseline(self) -> f32 {
        self.baseline_at(1.0)
    }

    /// Returns what makes a text of the role: its font size and its line height.
    pub fn font(self) -> impl Bundle {
        (
            TextFont::from_font_size(self.size()),
            LineHeight::Px(self.line()),
        )
    }
}

/// Returns how far under the top of its box the baseline of a text of `size` on a line `line`
/// high is, in logical pixels, when one logical pixel is `scale` pixels of the screen. It
/// follows the text engine: the rise and the fall of the font are rounded to whole pixels of
/// the screen, and the half of what the line height leaves that goes above is rounded down.
pub fn baseline(size: f32, line: f32, scale: f32) -> f32 {
    let rise = (ASCENT * size * scale).round();
    let fall = (DESCENT * size * scale).round();
    let above = ((line * scale - rise - fall) / 2.0).floor();
    (rise + above) / scale
}

/// Returns the space to put above and under the box of a text of `role` so it takes the box
/// of a line of `main` and stands on its baseline. Both are positive for a smaller text, which
/// takes them as padding. A larger text gets negative ones and takes them as margins.
pub fn stand(role: Role, main: Role) -> (f32, f32) {
    let above = main.baseline() - role.baseline();
    (above, main.line() - role.line() - above)
}
