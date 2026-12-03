//! Colour tokens: a black and white interface of frosted glass. Each token is used for one thing.
//!
//! Chrome has no hue. Every token here is a grey, white or black, except the three that carry a
//! meaning: `PIN`, `WARN` and `DANGER`. A friend has one colour per player, from `map::palette`.
//!
//! The surface ramp, from the back to the front. The fills are white at a small alpha, laid one
//! over the other, so each step is a little lighter than the one under it:
//!
//! | Step | Token | Used for |
//! | --- | --- | --- |
//! | Backdrop | `SCRIM`, `TINT` | The blurred, darkened game behind a full screen |
//! | Panel | `GLASS` | A panel over the blurred backdrop |
//! | Panel | `PANEL` | A panel straight over the live world, where there is no blur |
//! | Raised | `GLASS_RAISED` | A card on a panel, a field and a slot at rest |
//! | Hover | `HOVER` | The control under the pointer |
//! | Focus | `FOCUS` | The control that holds the keyboard focus |
//! | Selected | `SELECT` | The chosen row, tab or tile |
//! | Pressed | `PRESSED` | A control while it is held down |
//! | Primary | `PRIMARY`, `ACCENT` | The primary action: a white pill with `INK` text |
//! | Disabled | none | A disabled control has no fill and its text is `TEXT_OFF` |
//! | Keycap | `KEYCAP`, `KEYCAP_INK` | The box of a key name: light with `INK`, dark on the primary action |
//!
//! The text ramp: `TEXT`, `TEXT_2`, `TEXT_OFF` on a dark surface, `INK`, `INK_2` on a white fill.
//!
//! The numbers of the glass ramp are worked out in linear light, as the screen blends. Laid on
//! `GLASS_RAISED` on `GLASS`, `TEXT` keeps 10.5 to 1 over a black scene and 5.9 to 1 over a pure
//! white one, `TEXT_2` 7.8 and 4.5. On a hovered, focused, selected or pressed control there,
//! `TEXT` keeps 7.1, 5.4, 4.5 and 4.1 to 1 over black, and 4.7, 3.9, 3.5 and 3.3 over white. The
//! focused control stands 2.2 to 1 from the glass around it over black and 1.5 over white.
//! `ui::tests_tone` holds these numbers.

use bevy::prelude::*;

/// Share of the light of the blurred game that the backdrop of a menu removes.
///
/// It is set so that both text tones keep 4.5 to 1 on a card on a glass panel over a pure white
/// sky, and so that the fill of the focused control still shows there.
pub const TINT: f32 = 0.92;

/// Dark neutral background of screens with nothing behind them: title, loading, boot.
pub const BACKGROUND: Color = Color::srgb(0.03, 0.03, 0.03);
/// Backdrop of a menu when the blurred game is not available: the same darkening, without blur.
pub const SCRIM: Color = Color::srgba(0.0, 0.0, 0.0, TINT);
/// Primary text.
pub const TEXT: Color = Color::srgb(1.0, 1.0, 1.0);
/// Secondary text and labels: white at 72 percent.
pub const TEXT_2: Color = Color::srgba(1.0, 1.0, 1.0, 0.72);
/// Disabled text only: white at 45 percent. It never carries information alone.
pub const TEXT_OFF: Color = Color::srgba(1.0, 1.0, 1.0, 0.45);
/// Text and icons on a white fill: the label of the primary action.
pub const INK: Color = Color::srgb(0.03, 0.03, 0.03);
/// Secondary text on a white fill, such as a dimmed label of the primary action: 4.7 to 1 on
/// `PRIMARY`.
pub const INK_2: Color = Color::srgba(0.03, 0.03, 0.03, 0.85);
/// Fill of a panel straight over the live world, where nothing is blurred: the main menu, the
/// title, a tooltip, a note on the map. A dark tint at 62 percent, so the world shows through.
/// Over black every text keeps 7 to 1 or more. The in-game HUD has no panel: its text carries
/// [`HUD_SHADOW`].
pub const PANEL: Color = Color::srgba(0.025, 0.025, 0.025, 0.62);
/// Fill of a panel over the `Blurred` backdrop: frosted glass, a light tint over the blur.
pub const GLASS: Color = Color::srgba(1.0, 1.0, 1.0, 0.03);
/// Fill of a card on a glass panel, and of a field or a slot at rest: one step lighter.
pub const GLASS_RAISED: Color = Color::srgba(1.0, 1.0, 1.0, 0.02);
/// Fill of the control under the pointer.
pub const HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.05);
/// Fill of the control that holds the keyboard focus: twice [`HOVER`], weaker than [`SELECT`].
/// A menu entry also shows its chevron.
pub const FOCUS: Color = Color::srgba(1.0, 1.0, 1.0, 0.10);
/// Fill of the chosen row, tab or tile: a white fill clearly stronger than [`HOVER`].
pub const SELECT: Color = Color::srgba(1.0, 1.0, 1.0, 0.14);
/// Fill of a control while it is held down.
pub const PRESSED: Color = Color::srgba(1.0, 1.0, 1.0, 0.16);
/// Fill of the primary action at rest and while held down: a white pill. Its texts are [`INK`].
pub const PRIMARY: Color = Color::srgba(1.0, 1.0, 1.0, 0.64);
/// White at full strength: the fill of the primary action under the pointer or the focus, the
/// course and its marks, a meter, the bar of the held slot. It has no hue: the course is told
/// from home, the ship and the pins by its icon.
pub const ACCENT: Color = Color::srgb(1.0, 1.0, 1.0);
/// Fill of a keycap: the light rounded box that holds the name of a key, so a key never reads
/// as a word of the text around it. Its text is [`INK`]: 15 to 1 or more over any scene.
pub const KEYCAP: Color = Color::srgba(1.0, 1.0, 1.0, 0.88);
/// Fill of a keycap on the white fill of the primary action, where a light cap would not show:
/// a dark box with [`TEXT`] in it.
pub const KEYCAP_INK: Color = Color::srgba(0.03, 0.03, 0.03, 0.9);
/// Pins: waypoints and favourites, one kind.
pub const PIN: Color = Color::srgb(1.0, 0.86, 0.35);
/// A blocked course, weather and heat warnings, frame integrity under 50 percent.
pub const WARN: Color = Color::srgb(1.0, 0.60, 0.25);
/// Frame integrity under 25 percent, a broken part.
pub const DANGER: Color = Color::srgb(1.0, 0.40, 0.38);

/// Dividing lines and the track of a meter.
pub const HAIRLINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.25);
/// Crosshair dot.
pub const CROSSHAIR: Color = Color::srgba(1.0, 1.0, 1.0, 0.8);

/// Shadow of every text and icon of the in-game HUD, which has no panel: the dark tint of the
/// panels at 60 percent, [`HUD_SHADOW_REACH`] physical pixel down and to the right of each glyph.
/// Its dark pixels beside each stroke are the backdrop of the text there. Over a sky of 0.8,
/// the brightest the tonemapper gave in the shots so far, `TEXT` and `ACCENT` keep 7.4 to 1 and
/// `PIN` 5.5 to 1; over a pure white sky `TEXT` keeps 5.4 to 1 and over black 20 to 1.
/// `TEXT_2` would keep only 3.7 to 1 over a white sky, so HUD text is `TEXT`. These numbers
/// mix in sRGB, as `ui::color_rig` does; mixed in linear light they are lower.
pub const HUD_SHADOW: Color = Color::srgba(0.025, 0.025, 0.025, 0.6);
/// Shadow of HUD text in `WARN` or `DANGER`: the same tint at 85 percent, since a light colour
/// gains little from a faint dark edge. Over a sky of 0.8 `WARN` keeps 7.3 to 1 and `DANGER`
/// 5.4 to 1; over a pure white sky 6.6 and 4.9 to 1. On [`HUD_SHADOW`] `DANGER` would keep 2.6.
pub const HUD_SHADOW_WARN: Color = Color::srgba(0.025, 0.025, 0.025, 0.85);
/// Physical pixels the HUD shadow lies down and to the right of its glyph per logical pixel of
/// the interface, rounded down: one at the 720 pixel reference and at 1080, two from 1440.
pub const HUD_SHADOW_REACH: f32 = 1.0;
/// Most physical pixels the HUD shadow ever lies from its glyph, at any window and scale.
pub const HUD_SHADOW_MOST: f32 = 2.0;
/// Fill of a hotbar slot that holds a tool: a very light dark tint, so the white silhouette of
/// the tool reads and the bar does not take the player out of the game.
pub const SLOT_FULL: Color = Color::srgba(0.025, 0.025, 0.025, 0.24);
/// Fill of a hotbar slot that holds nothing: half the tint of a full one.
pub const SLOT_EMPTY: Color = Color::srgba(0.025, 0.025, 0.025, 0.12);

/// Every translucent backdrop that lets the game show through.
pub const TRANSLUCENT: [Color; 13] = [
    SCRIM,
    PANEL,
    GLASS,
    GLASS_RAISED,
    HOVER,
    FOCUS,
    SELECT,
    PRESSED,
    PRIMARY,
    HUD_SHADOW,
    HUD_SHADOW_WARN,
    SLOT_FULL,
    SLOT_EMPTY,
];
