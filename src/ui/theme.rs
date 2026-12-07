//! Type scale, spacing scale and shape tokens shared by every menu and screen. The colour
//! tokens live in `theme/tone.rs` and are read through this module: `theme::TEXT`.
//!
//! The owner's direction of 2026-12-02: a black and white interface of frosted glass, close to
//! muse, the owner's own design system. Buttons are pills, containers are rounded, Magnetik
//! Medium only and never bold. No border around a card, a panel, a button or a field: surfaces
//! are told apart by fill, tone, blur and space.
//!
//! Sizes are logical pixels at the 1280 by 720 reference. `UiScale` (see `ui::camera`) scales
//! the whole interface with the window height, so a layout is designed once.

mod tone;

pub use tone::*;

/// Title screen text size.
pub const FONT_TITLE: f32 = 72.0;
/// Line height of [`FONT_TITLE`].
pub const LINE_TITLE: f32 = 80.0;
/// Banner and full-screen menu heading size.
pub const FONT_HEADING: f32 = 32.0;
/// Line height of [`FONT_HEADING`].
pub const LINE_HEADING: f32 = 40.0;
/// Card title, primary button, prompt warning and menu item size.
pub const FONT_BODY: f32 = 20.0;
/// Line height of [`FONT_BODY`].
pub const LINE_BODY: f32 = 28.0;
/// Size of all HUD text, list rows, facts, hints and key caps. The smallest text anywhere.
pub const FONT_SMALL: f32 = 16.0;
/// Line height of [`FONT_SMALL`].
pub const LINE_SMALL: f32 = 24.0;
/// Size of every icon: the 24 pixel grid the icons are drawn on, never scaled by a fraction.
pub const ICON: f32 = 24.0;
/// Icon size used only inline in a 16 pixel text line.
pub const ICON_SMALL: f32 = 16.0;
/// Letter spacing of uppercase section labels, in pixels.
pub const CAPS_SPACING: f32 = 3.0;
/// Character advance budget of the UI font, Magnetik Medium (proportional geometric sans),
/// as a fraction of the font size.
pub const GLYPH_ASPECT: f32 = 0.6;
/// Most characters the value of a settings row may show. Every value is checked against it.
pub const VALUE_CHARS: usize = 14;
/// Width of the value column of a settings row: `VALUE_CHARS` glyphs of body text.
pub const VALUE_WIDTH: f32 = 168.0;

/// Width of the value zone of a settings row: the value column, then the room of the two
/// buttons that step it. Every row keeps the room, so values share one left line.
pub const VALUE_CLUSTER: f32 = VALUE_WIDTH + 2.0 * (ICON + S1);

/// Spacing step 1: between an icon and its text, between lines of one fact.
pub const S1: f32 = 4.0;
/// Spacing step 2: between small siblings, such as a key cap and its action, and chips.
pub const S2: f32 = 8.0;
/// Spacing step 3: horizontal padding of a one-line strip, between rows of a list.
pub const S3: f32 = 16.0;
/// Spacing step 4: padding of a panel on all sides, gap between groups inside a panel.
pub const S4: f32 = 24.0;
/// Spacing step 5: screen edge margin on every side, gap between two panels.
pub const S5: f32 = 32.0;
/// Spacing step 6: between sections of a full-screen menu, top margin under a title.
pub const S6: f32 = 48.0;

/// Distance from the edge of the fill of a row to its text. Every text of a page that is not in
/// a row is inset by the same amount, so all text of a page shares one left line.
pub const INSET: f32 = S2;
/// Gap between an icon and the label it leads, wherever an icon leads a label.
pub const ICON_GAP: f32 = S2;
/// Space above the title of a section of a page.
pub const SECTION_ABOVE: f32 = S5;
/// Space above the title of a group inside a card or a panel.
pub const GROUP_ABOVE: f32 = S4;
/// Space between the title of a section or a group and its content. It is smaller than the
/// space above, so a title belongs to what it heads.
pub const TITLE_BELOW: f32 = S2;
/// Width of one column of the alignment grid.
pub const COLUMN: f32 = 48.0;
/// Space between two columns of the alignment grid, and between two blocks side by side.
pub const GUTTER: f32 = S5;

/// Returns the width of `columns` columns of the alignment grid with the gutters between them.
/// Every block of a page is a whole number of columns wide, so blocks share vertical lines.
pub const fn span(columns: u32) -> f32 {
    columns as f32 * (COLUMN + GUTTER) - GUTTER
}

/// Old name of [`S1`].
pub const GAP_XS: f32 = S1;
/// Old name of [`S2`].
pub const GAP_S: f32 = S2;
/// Old name of [`S3`].
pub const GAP_M: f32 = S3;
/// Old name of [`S4`].
pub const GAP_L: f32 = S4;
/// Old name of [`S6`].
pub const GAP_XL: f32 = S6;

/// Width of a menu item column.
pub const MENU_WIDTH: f32 = 300.0;
/// Height of one settings or table row. Also the smallest hit target.
pub const ROW_HEIGHT: f32 = 32.0;
/// Height of one row of a dense table.
pub const ROW_COMPACT: f32 = 28.0;
/// Height of a tall row, a tile or a large button.
pub const ROW_TALL: f32 = S6;
/// Height of a list row that shows a body line with a small line under it, with [`S2`] above and below.
pub const ROW_PAIR: f32 = LINE_BODY + LINE_SMALL + 2.0 * S2;
/// Distance from the screen edge to every panel and full screen: [`S5`].
pub const EDGE: f32 = S5;
/// Distance from the screen edge to every element of the in-game HUD, under an `OverWorld` root:
/// [`S3`]. The HUD hugs the edges closer than the panels do, so it covers less of the world.
pub const HUD_EDGE: f32 = S3;
/// Thickness of thin rules drawn as filled nodes. Not a border.
pub const LINE: f32 = 1.0;

/// Corner radius of a row, a field, a slot and a tile: [`S2`].
pub const RADIUS_S: f32 = S2;
/// Corner radius of a card, a tooltip and a toast: [`S3`].
pub const RADIUS_M: f32 = S3;
/// Corner radius of a panel and a dialog: [`S4`].
pub const RADIUS_L: f32 = S4;
/// Corner radius of every button: more than half of any control, so its ends are half circles.
pub const RADIUS_PILL: f32 = 999.0;
