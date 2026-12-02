//! The reticle: four ticks around the crosshair while a tool is drawn, closing in and lit when an
//! animal is within its reach; a hit mark at the four corners after a blow, bright for a clean one
//! and dim for a glance. Both are drawn at the size and in the colour of the crosshair options.
//! The names and health of animals over their heads are [`super::foe`]. A swing that meets
//! nothing shows nothing: its whoosh says it.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use super::context::Element;
use super::fade::gate;
use crate::avatar::strike::{Mark, Outcome, Sight};
use crate::player::Squared;
use crate::settings::{Crosshair, CrosshairColour, Persistent, Settings};
use crate::ui::crosshair::{Painted, Part, centre, drawn, edge, tone};

/// The settings, or nothing in a rig that has none.
type Saved<'w> = Option<Res<'w, Persistent<Settings>>>;

/// The pieces of the reticle over the world: not those of the preview on the settings page.
type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static Part,
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut Outline,
    ),
    Without<Painted>,
>;

/// Returns the crosshair options of `saved`, the defaults in a rig without settings.
fn look(saved: &Saved) -> Crosshair {
    saved
        .as_ref()
        .map_or_else(Crosshair::default, |settings| settings.gameplay.crosshair)
}

/// Returns the reticle: a point at the centre of the screen holding the ticks, hidden, and the
/// corners of the hit mark, clear. [`aim`] and [`strike`] give them their size and colour.
pub(super) fn layer() -> impl Bundle {
    let piece = |part: Part| (part, drawn(part, Crosshair::default(), false));
    let hide = |(part, (node, fill, line)): (Part, (Node, BackgroundColor, Outline))| {
        let node = Node {
            display: Display::None,
            ..node
        };
        (part, node, fill, line)
    };
    let clear = |(part, (node, _, line)): (Part, (Node, BackgroundColor, Outline))| {
        (part, node, BackgroundColor(Color::NONE), line)
    };
    let ticks = (0..4).map(Part::Tick).map(piece).map(hide);
    let corners = (0..4).map(Part::Corner).map(piece).map(clear);
    (
        gate(Element::Reticle),
        centre(),
        Pickable::IGNORE,
        Children::spawn((SpawnIter(ticks), SpawnIter(corners))),
    )
}

/// Shows the ticks while a tool is drawn, closed in and lit when an animal is within its reach.
pub(super) fn aim((sight, squared): (Res<Sight>, Res<Squared>), saved: Saved, mut pieces: Pieces) {
    let look = look(&saved);
    let display = [Display::None, Display::Flex][usize::from(squared.drawn)];
    for (part, mut node, mut back, mut line) in &mut pieces {
        if !matches!(part, Part::Tick(_)) {
            continue;
        }
        let (place, fill, edged) = drawn(*part, look, sight.reach);
        node.set_if_neq(Node { display, ..place });
        back.set_if_neq(fill);
        line.set_if_neq(edged);
    }
}

/// Returns the colour of the hit mark of a blow that came to `outcome` on a crosshair in
/// `colour`, faded to `left` of it.
pub fn marked(colour: CrosshairColour, outcome: Outcome, left: f32) -> Color {
    let whole = match outcome {
        Outcome::Clean | Outcome::Stopped => tone(colour, true),
        Outcome::Deflected => tone(colour, false),
        Outcome::Miss => Color::NONE,
    };
    whole.with_alpha(whole.alpha() * left.clamp(0.0, 1.0))
}

/// Shows the hit mark of the last blow at the corners.
pub(super) fn strike(mark: Res<Mark>, saved: Saved, mut pieces: Pieces) {
    let look = look(&saved);
    let fill = mark
        .shown()
        .map_or(Color::NONE, |(o, left)| marked(look.colour, o, left));
    for (part, mut node, mut back, mut line) in &mut pieces {
        if !matches!(part, Part::Corner(_)) {
            continue;
        }
        node.set_if_neq(drawn(*part, look, false).0);
        back.set_if_neq(BackgroundColor(fill));
        line.set_if_neq(edge(look.colour, fill));
    }
}

/// Registers the reticle: its ticks and its marks follow the sight, the blows and the crosshair
/// options while the player controls the game.
pub(super) fn plugin(app: &mut App) {
    let aimed =
        resource_exists_and_changed::<Sight>.or_else(resource_exists_and_changed::<Squared>);
    let chosen = resource_exists_and_changed::<Persistent<Settings>>;
    app.init_resource::<Sight>()
        .init_resource::<Mark>()
        .init_resource::<Squared>()
        .add_systems(
            Update,
            (
                aim.run_if(aimed.or_else(chosen)),
                strike.run_if(resource_exists_and_changed::<Mark>.or_else(chosen)),
            )
                .in_set(super::Step::Playing),
        );
}
