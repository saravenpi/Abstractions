//! The nodes of the hurt layer, spawned once with the HUD and hidden until a blow: the red edge
//! under everything, the arcs of the blows over it, and the lines of the crack of a broken shield
//! across the four corners. They are effects over the picture, not chrome: no fill, no radius and
//! no text, so nothing here casts the HUD shadow.

use bevy::prelude::*;

use super::super::context::Element;
use super::super::fade::gate;
use super::tune::{CRACK_WIDTH, SLOTS};
use crate::ui::theme;

/// Marks the root of the hurt layer, which covers the screen.
#[derive(Component)]
pub struct Layer;

/// Marks the node of an arc, by its slot.
#[derive(Component)]
pub struct Wedge(pub usize);

/// Marks the red edge of the screen.
#[derive(Component)]
pub struct Veil;

/// Marks a line of the crack of a broken shield.
#[derive(Component)]
pub struct Crack;

/// Where an arc sits along its gradient, in percent of its radius, and the share of its opacity
/// it shows there: whole at the edge of the screen, soft by a third of the way, clear at its end.
pub const ARC_STOPS: [(f32, f32); 3] = [(0.0, 1.0), (35.0, 0.45), (100.0, 0.0)];

/// Where the red edge sits along its gradient from the centre of the screen to its corners, in
/// percent, and the share of its opacity it shows there: clear over the middle of the screen.
pub const VEIL_STOPS: [(f32, f32); 4] = [(0.0, 0.0), (55.0, 0.0), (80.0, 0.5), (100.0, 1.0)];

/// The crack across the top left corner, as the points of one broken line in logical pixels from
/// that corner. The other corners mirror it.
const CRACK: [Vec2; 5] = [
    Vec2::new(0.0, 112.0),
    Vec2::new(28.0, 92.0),
    Vec2::new(44.0, 60.0),
    Vec2::new(80.0, 40.0),
    Vec2::new(96.0, 0.0),
];

/// Lines of the crack in one corner.
const SEGMENTS: usize = CRACK.len() - 1;

/// Returns a clear radial gradient of `shape` at the centre of the node, with a stop at each
/// place of `stops`. The drawing changes its colours, its place and its size in place.
fn glow(shape: RadialGradientShape, stops: &[(f32, f32)]) -> BackgroundGradient {
    let clear = theme::DANGER.with_alpha(0.0);
    let stops = stops
        .iter()
        .map(|(at, _)| ColorStop::percent(clear, *at))
        .collect();
    BackgroundGradient::from(RadialGradient::new(UiPosition::CENTER, shape, stops))
}

/// Returns a node that covers the screen, hidden.
fn cover() -> (Node, Pickable, Visibility) {
    let node = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (node, Pickable::IGNORE, Visibility::Hidden)
}

/// Returns the line `at` of the crack: the corner it lies in is `at / SEGMENTS`, the first bit
/// of which mirrors it to the right and the second to the bottom.
fn crack(at: usize) -> impl Bundle {
    let (corner, line) = (at / SEGMENTS, at % SEGMENTS);
    let (from, to) = (CRACK[line], CRACK[line + 1]);
    let (mid, way) = ((from + to) / 2.0, to - from);
    let length = way.length();
    let (right, bottom) = (corner & 1 == 1, corner & 2 == 2);
    let turn = way.y.atan2(way.x) * [1.0, -1.0][usize::from(right != bottom)];
    let (across, down) = (px(mid.x - length / 2.0), px(mid.y - CRACK_WIDTH / 2.0));
    let node = Node {
        position_type: PositionType::Absolute,
        width: px(length),
        height: px(CRACK_WIDTH),
        left: [across, Val::Auto][usize::from(right)],
        right: [Val::Auto, across][usize::from(right)],
        top: [down, Val::Auto][usize::from(bottom)],
        bottom: [Val::Auto, down][usize::from(bottom)],
        ..default()
    };
    let turned = UiTransform::from_rotation(Rot2::radians(turn));
    (Crack, node, turned, BackgroundColor(Color::NONE))
}

/// Returns the hurt layer: a hidden cover of the screen holding the red edge, the [`SLOTS`] arcs
/// and the crack, gated to the contexts where the robot can be struck.
pub fn layer() -> impl Bundle {
    let veil = (
        Veil,
        cover(),
        glow(RadialGradientShape::FarthestCorner, &VEIL_STOPS),
    );
    let arc = |slot: usize| {
        let shape = RadialGradientShape::Circle(Val::Vh(0.0));
        (Wedge(slot), cover(), glow(shape, &ARC_STOPS))
    };
    let lines = (0..4 * SEGMENTS).map(|at| (crack(at), Pickable::IGNORE, Visibility::Hidden));
    (
        Layer,
        gate(Element::Hurt),
        cover(),
        Children::spawn((
            Spawn(veil),
            SpawnIter((0..SLOTS).map(arc)),
            SpawnIter(lines),
        )),
    )
}
