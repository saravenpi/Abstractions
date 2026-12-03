//! The look of a row in the 3D view: a round ball in the tone of a place visited or not, larger
//! under the pointer and larger still when selected, and a name whose selection fill is a pill.
//! The rows of a level fade as the zoom carries the camera out of it.

use bevy::prelude::*;

use crate::computer::{Line, Tab, Target, spot};
use crate::ui::{Role, theme};

/// How many times larger the selected ball is drawn than a ball under the pointer.
pub const CHOSEN: f32 = 1.5;

/// Returns `node` with the round ends of a pill.
fn pill(node: Node) -> Node {
    Node {
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..node
    }
}

/// Returns the node of a ball `radius` pixels in radius at the chart point `point`.
pub fn round(point: Vec2, radius: f32) -> Node {
    pill(spot(point, Vec2::splat(-radius), Vec2::splat(2.0 * radius)))
}

/// Returns the node of the name beside a ball `radius` pixels in radius at `point`, padded so
/// the fill of the selection rounds off around the words.
pub fn tag(point: Vec2, radius: f32) -> Node {
    let corner = Vec2::new(radius, -0.5 * Role::Small.line());
    pill(Node {
        width: auto(),
        height: auto(),
        padding: UiRect::horizontal(px(theme::S1)),
        ..spot(point, corner, Vec2::ZERO)
    })
}

/// Returns the colour of a row, `shown` of it seen: a place the player has been to in the
/// primary text colour, any other in the secondary one. The place a chart is of never fades:
/// it is a row of the level around too.
pub fn tone(line: &Line, tab: Tab, shown: f32) -> Color {
    let tint = [theme::TEXT_2, theme::TEXT][usize::from(line.visited)];
    let own = matches!(
        (tab, line.target),
        (Tab::System, Target::Star(_)) | (Tab::Galaxy, Target::Galaxy(_))
    );
    tint.with_alpha(tint.alpha() * [shown, 1.0][usize::from(own)])
}
