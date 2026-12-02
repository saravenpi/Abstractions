//! The gallery of the kit, in a dev build only: every component in every state on one scrolling
//! page, once over a dark scene and once over a bright one. F9 opens it from any menu. Use it to
//! judge a change of the theme or of a component at a glance, and to try the keyboard and the
//! pointer on each control.

mod buttons;
mod controls;
mod surfaces;

use bevy::input::common_conditions::input_just_pressed;
use bevy::input_focus::{AutoFocus, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::{Menu, Nav, Trail};
use crate::ui::{
    Cancels, Icon, Question, Role, Skin, back, button, column, dialog, glass, hints, legend, page,
    page_body, page_foot, page_head, page_status, page_title, scroll_area, sections, text, theme,
};

/// The key that opens the gallery from a menu.
const OPEN: KeyCode = KeyCode::F9;

/// The keys of the page, shown in its footer after Back.
const HINTS: [(&str, &str); 3] = [
    ("Choose", "Up Down"),
    ("Change a value", "Left Right"),
    ("Use", "Enter"),
];

/// Marks the button of the gallery that opens a dialog.
#[derive(Component, Debug, Clone, Copy)]
struct Asks;

/// Marks a pane of the gallery: the same components over one scene.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Pane {
    /// Whether the scene behind the pane is bright.
    pub bright: bool,
}

/// A line of small things side by side, wrapping where the pane ends.
pub(super) fn strip() -> impl Bundle {
    Node {
        width: percent(100),
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        row_gap: px(theme::S2),
        ..default()
    }
}

/// The veil of a pane: its name over its panel, padded as a screen pads its edge.
fn veil() -> impl Bundle {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S3),
        padding: UiRect::all(px(theme::S4)),
        ..default()
    }
}

/// One pane: the components on a glass panel, over the veil every screen has, over a scene that
/// is white when `bright` and black otherwise. The two are the extremes a panel is ever seen on.
fn pane(bright: bool) -> impl Bundle {
    let (scene, name) = match bright {
        true => (theme::TEXT, "Over a bright scene"),
        false => (theme::INK, "Over a dark scene"),
    };
    let ground = column(percent(100), 0.0);
    let all = children![
        buttons::buttons(),
        buttons::states(),
        controls::controls(),
        controls::fields(),
        surfaces::surfaces(),
        surfaces::feedback(),
    ];
    let panel = (glass(), children![(sections(), all)]);
    let said = text(name, Role::Small, theme::TEXT_2);
    let veiled = (
        veil(),
        BackgroundColor(theme::SCRIM),
        children![said, panel],
    );
    (
        Pane { bright },
        ground,
        BackgroundColor(scene),
        children![veiled],
    )
}

/// Spawns the gallery: the button that opens a dialog, the two panes in one scrolling column,
/// and Back in the footer.
fn spawn(mut commands: Commands) {
    let head = page_head(children![
        page_title("Kit gallery"),
        page_status("Dev build")
    ]);
    let panes = scroll_area(children![pane(false), pane(true)]);
    let asks = button(0, Icon::Info, "Open a dialog", Skin::Glass);
    let top = (strip(), children![(asks, Asks, AutoFocus)]);
    let body = (page_body(FlexDirection::Column), children![top, panes]);
    let foot = page_foot(children![
        (back("Back"), Nav::Back, Cancels),
        legend(hints(&HINTS))
    ]);
    commands.spawn((DespawnOnExit(Menu::Gallery), page(head, body, foot)));
}

/// Opens the gallery from the menu that is open, one level deeper.
fn open(menu: Res<State<Menu>>, mut trail: ResMut<Trail>, mut next: ResMut<NextState<Menu>>) {
    let here = *menu.get();
    if !matches!(here, Menu::None | Menu::Gallery) {
        trail.0.push(here);
        next.set(Menu::Gallery);
    }
}

/// Opens a dialog when the button that asks is activated. The focus goes back to the button.
fn ask(
    event: On<Activate>,
    askers: Query<(), With<Asks>>,
    focus: Res<InputFocus>,
    mut commands: Commands,
) {
    if !askers.contains(event.entity) {
        return;
    }
    let question = Question {
        title: "Delete this world?",
        reason: "Its 12 hours of play are lost. This cannot be undone.",
        confirm: "Delete",
        danger: true,
    };
    let opener = focus.get().or(Some(event.entity));
    commands.spawn((DespawnOnExit(Menu::Gallery), dialog(question, opener)));
}

/// Registers the gallery and the key that opens it.
pub(super) fn plugin(app: &mut App) {
    app.add_observer(ask)
        .add_systems(OnEnter(Menu::Gallery), spawn)
        .add_systems(Update, open.run_if(input_just_pressed(OPEN)));
}
