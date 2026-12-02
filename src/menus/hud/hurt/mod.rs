//! The hurt layer: what the HUD shows when the robot of this machine is struck, under the
//! crosshair and every HUD text.
//!
//! - An arc at the edge of the screen points where each blow came from: the bearing of the
//!   attacker around the robot, counted from the way the camera looks, or the normal of the blow
//!   when the attacker is unknown. Up to [`tune::SLOTS`] show at once and each fades out over
//!   [`tune::LIFE`] seconds. A heavier blow draws a larger, stronger arc. Harm taken is the
//!   danger red; a blocked or parried blow is white and dim; a dodged blow shows nothing.
//! - A heavy or crushing blow that took integrity reddens the edges of the screen for a moment,
//!   by the share it took, at most twice a second. Under [`tune::LOW`] the edges stay faintly
//!   red and breathe slowly until the robot is mended.
//! - A shield that breaks cracks white across the four corners.
//!
//! The red is meaning, not decoration: it says harm. The "Hit indicators" setting scales or
//! removes everything; with the flashes reduced no pulse covers the screen and the arcs stay.
//! The nodes are spawned once and hidden, and nothing runs while nothing shows.

mod aim;
mod draw;
mod felt;
mod hear;
mod manner;
mod mark;
mod nodes;
#[cfg(test)]
mod rig;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_edge;
#[cfg(test)]
mod tests_felt;
#[cfg(test)]
mod tests_hear;
mod tune;

pub use nodes::layer;

use bevy::prelude::*;

use super::Step;
use super::context::{Element, Where};
use crate::combat::Hit;
use crate::condition::{Condition, Shield};
use crate::screens::Screen;
use felt::Felt;

/// Run condition: the layer means something where the player is.
fn wanted(now: Res<Where>) -> bool {
    now.has(Element::Hurt)
}

/// Clears what the layer showed in the world before.
fn reset(mut commands: Commands) {
    commands.insert_resource(Felt::default());
}

/// Registers the layer: it hears the blows and the shield and draws while the player controls
/// the game where the robot can be struck, before the fade of the HUD.
pub(super) fn plugin(app: &mut App) {
    let struck = on_message::<Hit>.or_else(resource_changed::<Condition>);
    app.add_message::<Hit>()
        .init_resource::<Felt>()
        .add_systems(OnEnter(Screen::Gameplay), reset)
        .add_systems(
            Update,
            (
                hear::hear.run_if(struck),
                hear::shield.run_if(resource_exists_and_changed::<Shield>),
                draw::draw.run_if(draw::busy),
            )
                .chain()
                .run_if(wanted)
                .in_set(Step::Playing),
        );
}
