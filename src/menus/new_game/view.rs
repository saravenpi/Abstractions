//! Layout of the new world menu, on the page skeleton every menu shares: the title, the two
//! fields and Create, then Back first in the footer.

use bevy::input_focus::AutoFocus;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::{Action, Kind, NewWorld};
use crate::menus::slots::Slot;
use crate::menus::{Menu, Nav};
use crate::ui::{
    Cancels, Filled, Icon, Look, Role, Tone, back, caps, column, hints, item, legend, link, page,
    page_body, page_foot, page_head, page_title, text, theme,
};

/// Key hints shown in the footer, after Back.
const HINTS: [(&str, &str); 2] = [("Switch fields", "Tab or arrows"), ("Create", "Enter")];

/// Width of a text field in pixels, six columns of the grid: wide enough for the longest name
/// and seed.
const FIELD_WIDTH: f32 = theme::span(6);

/// Field label with a small gap below it.
fn field_name(content: &str) -> impl Bundle {
    (
        caps(content),
        Node {
            margin: UiRect::bottom(px(theme::GAP_XS)),
            ..default()
        },
    )
}

/// Filled row that holds one text field. It takes focus but does not press like a button.
fn field(kind: Kind, slot: usize) -> impl Bundle {
    (
        Node {
            width: px(FIELD_WIDTH),
            max_width: percent(100),
            height: px(theme::GAP_XL),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::horizontal(px(theme::GAP_S)),
            margin: UiRect::bottom(px(theme::GAP_L)),
            overflow: Overflow::clip(),
            ..default()
        },
        Look::default(),
        Filled,
        Hovered::default(),
        BackgroundColor(Color::NONE),
        TabIndex(0),
        Slot(slot),
        kind,
    )
}

/// The typed text of a field.
fn field_text(kind: Kind) -> impl Bundle {
    (
        text("", Role::Body, theme::TEXT),
        TextLayout::no_wrap(),
        kind,
    )
}

/// The Create item, the primary action of the page.
fn create() -> impl Bundle {
    (
        column(px(theme::MENU_WIDTH), 0.0),
        children![(
            item(Icon::Check, "Create", Tone::Accent),
            Action::Create,
            Slot(2)
        )],
    )
}

/// The column of the two fields and Create.
fn form() -> impl Bundle {
    (
        column(px(FIELD_WIDTH), 0.0),
        children![
            field_name("Name"),
            (
                field(Kind::Name, 0),
                AutoFocus,
                children![field_text(Kind::Name)]
            ),
            field_name("Seed"),
            (
                field(Kind::Seed, 1),
                children![
                    field_text(Kind::Seed),
                    (
                        link(0, Icon::Shuffle, "Random", Tone::Muted),
                        Action::Random
                    )
                ]
            ),
            create(),
        ],
    )
}

/// Spawns the menu and resets the typed text.
pub(super) fn spawn(mut commands: Commands, mut input: ResMut<NewWorld>) {
    *input = NewWorld::default();
    let head = page_head(children![page_title("New world")]);
    let body = (page_body(FlexDirection::Column), children![form()]);
    let foot = page_foot(children![
        (back("Back"), Nav::Back, Cancels, Slot(3)),
        legend(hints(&HINTS))
    ]);
    commands.spawn((DespawnOnExit(Menu::NewGame), page(head, body, foot)));
}
