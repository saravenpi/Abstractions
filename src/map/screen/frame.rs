//! The frame of the map screen: a bar of tabs over three columns, the list of the level, the
//! square map and the detail panel, and one line of keys under them. Each part is spawned
//! empty here and filled by its own module. All three panels are opaque enough to read on
//! any game picture behind them: the thin rings and names of a diagram need the dark as much
//! as the facts do.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::PrimaryWindow;

use super::desk::Scope;
use super::diagram::diagram_layer;
use super::keys::Facts;
use super::legend::{pages, roam};
use super::measure::{BAR, DETAIL, GAP, KEYS, LIST, REFERENCE, measure};
use super::search::search_box;
use crate::computer::Computer;
use crate::map::ruler::scale;
use crate::map::{caption, coords, pin_layer, planet_layer, veil};
use crate::ui::{
    Blurred, KeyWords, Overlay, Role, column, label, scroll_area, spacer, text, theme,
};

/// Marks the root of the map screen.
#[derive(Component)]
pub struct Screen;

/// Marks the row of the three columns.
#[derive(Component)]
pub struct Columns;

/// Marks the panel of the map, which says whether the pointer is over the map.
#[derive(Component)]
pub struct Area;

/// Marks the square map, which says where the pointer is on it.
#[derive(Component)]
pub struct Field;

/// Marks the bar the tabs are written in.
#[derive(Component)]
pub struct TabsBar;

/// Marks the column the entries of the list are written in.
#[derive(Component)]
pub struct ListBody;

/// Marks the name of the thing selected.
#[derive(Component)]
pub struct Title;

/// Marks the line under the name of the thing selected.
#[derive(Component)]
pub struct Subtitle;

/// Marks the column the facts of the thing selected are written in.
#[derive(Component)]
pub struct FactsBody;

/// Marks the row the buttons of the detail panel are written in.
#[derive(Component)]
pub struct DeedsBox;

/// Marks the sentence under the buttons of the detail panel.
#[derive(Component)]
pub struct Sentence;

/// Marks the line the keys of the level are written in.
#[derive(Component)]
pub struct LegendBox;

/// Returns the node of a panel `width` pixels wide: a column padded as a panel, rounded as
/// one, that keeps its width.
fn panel(width: f32) -> Node {
    Node {
        width: px(width),
        height: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S3),
        padding: UiRect::all(px(theme::S4)),
        border_radius: BorderRadius::all(px(theme::RADIUS_L)),
        ..default()
    }
}

/// The list of the level: the search over the entries, which scroll.
fn list() -> impl Bundle {
    let body = (ListBody, column(percent(100), 0.0));
    (
        panel(LIST),
        BackgroundColor(theme::PANEL),
        children![search_box(), scroll_area(children![body])],
    )
}

/// The square map: the diagram of a chart, the flat map of a planet and its markers, cut at
/// its edge, under the veil that fades one level into the next.
fn field() -> impl Bundle {
    let side = px(measure(REFERENCE).map);
    let node = Node {
        width: side,
        height: side,
        flex_shrink: 0.0,
        overflow: Overflow::clip(),
        ..default()
    };
    let layers = children![planet_layer(), diagram_layer(), pin_layer(), veil()];
    (Field, RelativeCursorPosition::default(), node, layers)
}

/// The panel of the map: the square map and, under it, one line that says what is under the
/// pointer and the scale, then the keys that move the map. Nothing is written over the
/// picture.
fn area() -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        row_gap: px(theme::S2),
        ..panel(measure(REFERENCE).area)
    };
    let line = Node {
        width: percent(100),
        height: px(Role::Small.line()),
        column_gap: px(theme::S3),
        overflow: Overflow::clip(),
        ..default()
    };
    let status = (line, children![caption(), coords(), spacer(), scale()]);
    (
        Area,
        RelativeCursorPosition::default(),
        node,
        BackgroundColor(theme::PANEL),
        children![field(), status, roam()],
    )
}

/// The detail panel: the name of the thing selected as its title, one line under it, its
/// facts, which scroll, the keys that scroll them while there is more to read, and its
/// buttons over the sentence that says what Go does.
fn detail() -> impl Bundle {
    let facts = (FactsBody, column(percent(100), theme::S2));
    let facts = (Facts, children![facts]);
    let title = (Title, text("", Role::Heading, theme::TEXT));
    let under = (Subtitle, text("", Role::Small, theme::TEXT));
    let wrap = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S2),
        row_gap: px(theme::S2),
        ..default()
    };
    let deeds = (DeedsBox, wrap);
    let sentence = (Sentence, KeyWords::words("", theme::TEXT));
    (
        panel(DETAIL),
        BackgroundColor(theme::PANEL),
        children![title, under, scroll_area(facts), pages(), deeds, sentence],
    )
}

/// Returns a band of the screen `height` pixels high whose parts stand `gap` pixels apart.
fn band(height: f32, gap: f32) -> Node {
    Node {
        height: px(height),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

/// Spawns the screen over the whole window, each part empty.
pub(super) fn spawn(mut commands: Commands) {
    let root = Node {
        position_type: PositionType::Absolute,
        width: vw(100),
        height: vh(100),
        flex_direction: FlexDirection::Column,
        row_gap: px(GAP),
        padding: UiRect::all(px(theme::EDGE)),
        ..default()
    };
    let columns = band(measure(REFERENCE).height, GAP);
    let keys = (LegendBox, band(KEYS, 0.0));
    commands.spawn((
        DespawnOnExit(Computer::Open),
        (Screen, Overlay, root),
        BackgroundColor(theme::SCRIM),
        Blurred,
        children![
            (TabsBar, band(BAR, theme::S2)),
            (Columns, columns, children![list(), area(), detail()]),
            (keys, children![label("", Role::Small, theme::TEXT)]),
        ],
    ));
}

/// The nodes the window sizes: the columns, the panel of the map and the square map.
type Sized<'w, 's> = (
    Query<'w, 's, &'static mut Node, (With<Columns>, Without<Area>, Without<Field>)>,
    Query<'w, 's, &'static mut Node, (With<Area>, Without<Field>)>,
    Query<'w, 's, &'static mut Node, With<Field>>,
);

/// Sizes the columns and the square map for the window, when the window or the interface
/// scale changed or the screen was just spawned. The window is measured in logical pixels of
/// the interface: its size over the interface scale. Without a window, as in a test, the
/// reference one is assumed.
pub(super) fn fit(
    windows: Query<&Window, With<PrimaryWindow>>,
    fresh: Query<(), Added<Screen>>,
    scale: Option<Res<UiScale>>,
    (mut columns, mut areas, mut fields): Sized,
    (mut scope, mut last): (ResMut<Scope>, Local<Option<Vec2>>),
) {
    let scale = scale.map_or(1.0, |scale| scale.0).max(f32::EPSILON);
    let size = |window: &Window| Vec2::new(window.width(), window.height()) / scale;
    let now = windows.iter().next().map_or(REFERENCE, size);
    if *last == Some(now) && fresh.is_empty() {
        return;
    }
    *last = Some(now);
    let fit = measure(now);
    for mut node in &mut columns {
        node.height = px(fit.height);
    }
    for mut node in &mut areas {
        node.width = px(fit.area);
    }
    for mut node in &mut fields {
        (node.width, node.height) = (px(fit.map), px(fit.map));
    }
    scope.side = fit.map;
}
