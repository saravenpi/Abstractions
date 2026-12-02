//! The layer of the 3D view of space over the map: fixed pools of hidden nodes, spawned with
//! the map and moved as the camera moves, so turning the view spawns nothing. From the back:
//! the points of the orbits, the points of the course, the balls, the markers and the names.

use bevy::prelude::*;

use super::orbit::Orbit;
use super::tune::{BALLS, COURSE, LABELS, MARKS, POINT, RING_POINTS, RINGS};
use crate::computer::ChartLayer;
use crate::map::level::Level;
use crate::map::pins::PinLayer;
use crate::map::pins::{GLYPH_SIZE, NAME_GAP};
use crate::ui::{Icon, Role, picture, text, theme};

/// Returns the colour of the points of an orbit: faint, behind the balls.
pub fn faint() -> Color {
    theme::TEXT_2.with_alpha(0.4)
}

/// Marks the layer of the 3D view, hidden while the map shows a flat chart or a planet.
#[derive(Component)]
pub struct SpaceLayer;

/// The ball of the row with this index: a star, a planet, a moon or a galaxy.
#[derive(Component, Debug, Clone, Copy)]
pub struct Ball(pub usize);

/// One point of an orbit: the orbit is this index divided by the points of an orbit.
#[derive(Component, Debug, Clone, Copy)]
pub struct RingDot(pub usize);

/// One point of the course, counted from the ship.
#[derive(Component, Debug, Clone, Copy)]
pub struct CourseDot(pub usize);

/// One marker: the ship at 0, then the markers of the game in their order. The node sits on
/// the point of the marker; its icon and its name hang from it.
#[derive(Component, Debug, Clone, Copy)]
pub struct Mark(pub usize);

/// The icon of the marker of the same index.
#[derive(Component, Debug, Clone, Copy)]
pub struct MarkIcon(pub usize);

/// The name of the marker of the same index, to the right of its icon.
#[derive(Component, Debug, Clone, Copy)]
pub struct MarkName(pub usize);

/// One name, of the row it is given each time the names are laid out.
#[derive(Component, Debug, Clone, Copy)]
pub struct Label(pub usize);

/// Returns a node that covers the map, shown or hidden.
fn cover(display: Display) -> Node {
    Node {
        display,
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

/// Returns a hidden node placed from the map.
fn hidden() -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        ..default()
    }
}

/// One hidden square of a pool in `color`: a ball, or a point of an orbit or of the course.
fn square(part: impl Component, color: Color) -> impl Bundle {
    let side = Node {
        width: px(POINT),
        height: px(POINT),
        ..hidden()
    };
    (part, side, BackgroundColor(color))
}

/// One hidden marker: its icon centred on its point and its name to the right.
fn mark(index: usize) -> impl Bundle {
    let at = |left: f32, top: f32| Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        ..default()
    };
    let half = -0.5 * GLYPH_SIZE;
    let icon = (
        MarkIcon(index),
        Node {
            width: px(GLYPH_SIZE),
            height: px(GLYPH_SIZE),
            ..at(half, half)
        },
        picture(Icon::ShipParked, theme::TEXT, GLYPH_SIZE),
    );
    let words = text("", Role::Small, theme::TEXT_2);
    let name = (
        MarkName(index),
        at(NAME_GAP, -0.5 * Role::Small.line()),
        words,
        TextLayout::no_wrap(),
    );
    (Mark(index), hidden(), children![icon, name])
}

/// One hidden name of a row, on a fill that only the selected row shows.
fn label(index: usize) -> impl Bundle {
    let words = text("", Role::Small, theme::TEXT);
    let fill = BackgroundColor(Color::NONE);
    (Label(index), hidden(), words, fill, TextLayout::no_wrap())
}

/// The layer of the 3D view over the whole map, with its pools of hidden nodes.
pub fn space_layer() -> impl Bundle {
    let rings = (0..RINGS * RING_POINTS).map(|index| square(RingDot(index), faint()));
    let course = (0..COURSE).map(|index| square(CourseDot(index), theme::ACCENT));
    let balls = (0..BALLS).map(|index| square(Ball(index), theme::TEXT));
    let pools = children![
        (cover(Display::Flex), Children::spawn(SpawnIter(rings))),
        (cover(Display::Flex), Children::spawn(SpawnIter(course))),
        (cover(Display::Flex), Children::spawn(SpawnIter(balls))),
        (
            cover(Display::Flex),
            Children::spawn(SpawnIter((0..MARKS).map(mark)))
        ),
        (
            cover(Display::Flex),
            Children::spawn(SpawnIter((0..LABELS).map(label)))
        ),
    ];
    (SpaceLayer, cover(Display::None), pools)
}

/// The layers one of which shows a chart: the 3D view, or the flat chart under its markers.
type Layers<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, Has<SpaceLayer>, Has<ChartLayer>),
    Or<(With<SpaceLayer>, With<ChartLayer>, With<PinLayer>)>,
>;

/// Shows the 3D view in place of the flat chart and of its markers while it is on, and the
/// markers alone over the flat map of a planet.
pub fn show(level: Res<Level>, orbit: Res<Orbit>, mut layers: Layers) {
    let chart = *level == Level::Chart;
    for (mut node, space, flat) in &mut layers {
        let on = match (space, flat) {
            (true, _) => chart && orbit.on,
            (_, true) => chart && !orbit.on,
            _ => !(chart && orbit.on),
        };
        let display = [Display::None, Display::Flex][usize::from(on)];
        if node.display != display {
            node.display = display;
        }
    }
}
