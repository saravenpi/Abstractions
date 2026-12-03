//! Drawing the hurt layer: each frame something shows, the state ages and its nodes take their
//! colours and places in place, with nothing allocated. A node with nothing to show is hidden.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::aim::{across, edge};
use super::felt::Felt;
use super::hear::{Saved, manner};
use super::manner::{Manner, peril};
use super::nodes::{ARC_STOPS, Crack, Layer, VEIL_STOPS, Veil, Wedge};
use super::tune::{LOW, RADIUS, STRETCH};
use crate::condition::Condition;
use crate::ui::theme;

/// Width over height of a screen whose layer is not laid out yet.
const WIDE: f32 = 16.0 / 9.0;

/// The red edge, with its fill and whether it shows.
type Veils<'w, 's> = Query<
    'w,
    's,
    (&'static mut BackgroundGradient, &'static mut Visibility),
    (With<Veil>, Without<Wedge>),
>;

/// The lines of the crack, with their fill and whether they show.
type Cracks<'w, 's> = Query<
    'w,
    's,
    (&'static mut BackgroundColor, &'static mut Visibility),
    (With<Crack>, Without<Wedge>, Without<Veil>),
>;

/// The nodes of the layer.
#[derive(SystemParam)]
pub struct Nodes<'w, 's> {
    /// The root, for the shape of the screen.
    layers: Query<'w, 's, &'static ComputedNode, With<Layer>>,
    /// The arcs, by slot.
    arcs: Query<
        'w,
        's,
        (
            &'static Wedge,
            &'static mut BackgroundGradient,
            &'static mut Visibility,
        ),
        Without<Veil>,
    >,
    /// The red edge.
    veils: Veils<'w, 's>,
    /// The lines of the crack.
    cracks: Cracks<'w, 's>,
}

/// Returns whether a node at `alpha` shows.
fn shown(alpha: f32) -> Visibility {
    [Visibility::Hidden, Visibility::Inherited][usize::from(alpha > 0.0)]
}

/// Sets the stops of `fill`, a radial gradient, to `color` at `alpha` times the share of each of
/// `shares`, and returns the gradient to place it.
fn tint<'a>(
    fill: &'a mut BackgroundGradient,
    color: Color,
    alpha: f32,
    shares: &[(f32, f32)],
) -> Option<&'a mut RadialGradient> {
    let Some(Gradient::Radial(glow)) = fill.0.first_mut() else {
        return None;
    };
    for (stop, (_, share)) in glow.stops.iter_mut().zip(shares) {
        stop.color = color.with_alpha(alpha * share);
    }
    Some(glow)
}

/// Places and colours every arc from its mark on a screen `aspect` wide for its height.
fn arcs(felt: &Felt, manner: Manner, aspect: f32, nodes: &mut Nodes) {
    for (Wedge(slot), mut fill, mut seen) in &mut nodes.arcs {
        let mark = felt.marks.get(*slot).copied().flatten();
        let alpha = mark.map_or(0.0, |mark| mark.alpha() * manner.strength);
        seen.set_if_neq(shown(alpha));
        let Some(mark) = mark.filter(|_| alpha > 0.0) else {
            continue;
        };
        let Some(glow) = tint(&mut fill, mark.colour(), alpha, &ARC_STOPS) else {
            continue;
        };
        let anchor = edge(mark.bearing, aspect);
        let deep = RADIUS[mark.weight as usize];
        let long = deep * STRETCH;
        let (x, y) = [(deep, long), (long, deep)][usize::from(across(anchor))];
        glow.position = UiPosition::anchor(anchor);
        glow.shape = RadialGradientShape::Ellipse(Val::Vh(x), Val::Vh(y));
    }
}

/// Colours the red edge at `alpha` and the lines of the crack at `cracked`.
fn edges(alpha: f32, cracked: f32, nodes: &mut Nodes) {
    for (mut fill, mut seen) in &mut nodes.veils {
        seen.set_if_neq(shown(alpha));
        if alpha > 0.0 {
            tint(&mut fill, theme::DANGER, alpha, &VEIL_STOPS);
        }
    }
    let line = theme::TEXT.with_alpha(cracked);
    for (mut fill, mut seen) in &mut nodes.cracks {
        seen.set_if_neq(shown(cracked));
        fill.set_if_neq(BackgroundColor(line));
    }
}

/// Ages what the layer shows by the frame and draws it.
pub fn draw(
    (time, condition, saved): (Res<Time>, Res<Condition>, Saved),
    mut felt: ResMut<Felt>,
    mut nodes: Nodes,
) {
    let manner = manner(&saved);
    felt.step(time.delta_secs(), peril(&condition), manner);
    let size = nodes
        .layers
        .iter()
        .next()
        .map_or(Vec2::ZERO, ComputedNode::size);
    let aspect = [WIDE, size.x / size.y.max(1.0)][usize::from(size.min_element() > 0.0)];
    arcs(&felt, manner, aspect, &mut nodes);
    edges(felt.edge(manner), felt.cracked(manner), &mut nodes);
}

/// Run condition: something shows or is still to clear, or the robot is low enough for its edge
/// to come, with the indicators on.
pub fn busy(felt: Res<Felt>, condition: Res<Condition>, saved: Saved) -> bool {
    let low = peril(&condition) < LOW && manner(&saved).strength > 0.0;
    felt.busy() || low
}
