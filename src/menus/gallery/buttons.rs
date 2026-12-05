//! The buttons of the gallery: every skin live, then every state of every skin painted still,
//! since a pointer can only hold one button in one state at a time.

use bevy::prelude::*;

use super::strip;
use crate::ui::{
    Face, Icon, Look, Role, Skin, button, button_large, column, icon_button, ink_tone,
    pointer_button, section, surface, text, text_tone, theme,
};

/// The skins of a button, with the name each is shown under.
const SKINS: [(Skin, &str); 4] = [
    (Skin::Primary, "Primary"),
    (Skin::Glass, "Glass"),
    (Skin::Ghost, "Ghost"),
    (Skin::Danger, "Danger"),
];

/// The states painted still: the name, the look, whether the keyboard holds the button and
/// whether it is the chosen one of its group.
const STATES: [(&str, Look, bool, bool); 5] = [
    ("Rest", Look::Rest, false, false),
    ("Hover", Look::Active, false, false),
    ("Focus", Look::Active, true, false),
    ("Pressed", Look::Pressed, false, false),
    ("Selected", Look::Rest, false, true),
];

/// The live buttons of one skin: with a label, for the pointer only, and with a picture only.
fn live(skin: Skin, name: &'static str) -> impl Bundle {
    let all = children![
        button(0, Icon::Play, name, skin),
        pointer_button(Icon::Play, name, skin),
        icon_button(Icon::Close, "Close", skin),
    ];
    (strip(), all)
}

/// The live buttons: each skin on a line, then the large button of a screen.
pub(super) fn buttons() -> impl Bundle {
    let lines = Children::spawn((
        SpawnIter(SKINS.into_iter().map(|(skin, name)| live(skin, name))),
        Spawn(button_large(
            0,
            Icon::Play,
            "The main action",
            Skin::Primary,
        )),
    ));
    let body = (column(percent(100), theme::S2), lines);
    section(Icon::Play, "Buttons", body)
}

/// A still pill in the fill and the text colour of a state.
fn swatch(name: &'static str, fill: Color, ink: Color) -> impl Bundle {
    let node = Node {
        height: px(theme::ROW_HEIGHT),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let said = text(name, Role::Small, ink);
    (node, BackgroundColor(fill), children![said])
}

/// The fill and the text colour of `skin` in one of the [`STATES`], as the theme paints them.
fn painted(skin: Skin, (look, focused, selected): (Look, bool, bool)) -> (Color, Color) {
    let face = Face {
        look,
        selected,
        primary: skin.primary(),
        filled: skin.rests_on_glass(),
        focused,
    };
    let ink = match skin.primary() {
        true => ink_tone(skin.tone(), look),
        false => text_tone(skin.tone(), look, selected),
    };
    (surface(face), ink)
}

/// The states of one skin on a line, the disabled one last: no fill and the disabled text.
fn line(skin: Skin) -> impl Bundle {
    let still = STATES
        .into_iter()
        .map(move |(name, look, focused, selected)| {
            let (fill, ink) = painted(skin, (look, focused, selected));
            swatch(name, fill, ink)
        });
    let off = swatch("Disabled", Color::NONE, theme::TEXT_OFF);
    (strip(), Children::spawn((SpawnIter(still), Spawn(off))))
}

/// Every state of every skin, painted still.
pub(super) fn states() -> impl Bundle {
    let lines = SpawnIter(SKINS.into_iter().map(|(skin, _)| line(skin)));
    let body = (column(percent(100), theme::S2), Children::spawn(lines));
    section(Icon::Eye, "States of a button", body)
}
