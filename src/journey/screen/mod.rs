//! The journey screen: the achievement tree drawn as a tree over the blurred game, with a card
//! for the selected node, the count of each branch and the current quest step.
//!
//! - [`layout`] works out where each node stands, from the data.
//! - [`shape`] holds the shape of a node tile and of the card, one function each.
//! - [`canvas`] draws the picture: the links and the nodes.
//! - [`card`] and [`side`] write the card beside the picture and the counts over it.
//! - [`paint`] draws all of it again when it changes, and slides the picture.
//! - [`page`] spawns the page: its title, the picture, the card and the key legend.
//! - [`open`] opens and closes the screen; [`hands`] reads its keys and the pointer.

pub mod canvas;
pub mod card;
pub mod hands;
pub mod layout;
pub mod open;
pub mod page;
pub mod paint;
pub mod shape;
pub mod side;

#[cfg(test)]
mod tests_layout;
#[cfg(test)]
mod tests_screen;
#[cfg(test)]
mod tests_shape;

use bevy::prelude::*;

use super::progress::Progress;

/// Whether the journey screen is open. The game keeps running under it.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Journey {
    /// The screen is hidden.
    #[default]
    Closed,
    /// The screen is shown.
    Open,
}

/// Run condition: the journey screen is open.
pub fn shown(state: Option<Res<State<Journey>>>) -> bool {
    state.is_some_and(|state| *state.get() == Journey::Open)
}

/// What the open screen shows: the selected node and the zoom. A change redraws the picture.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    /// The index of the selected node in the tree.
    pub selected: usize,
    /// The zoom, as an index of [`layout::ZOOMS`].
    pub zoom: usize,
}

impl Default for View {
    fn default() -> Self {
        Self {
            selected: 0,
            zoom: layout::USUAL,
        }
    }
}

impl View {
    /// Returns the zoom as a factor.
    pub fn factor(&self) -> f32 {
        layout::ZOOMS[self.zoom.min(layout::ZOOMS.len() - 1)]
    }
}

/// The point of the picture, in pixels at zoom 1, that stands in the middle of its frame.
/// A change slides the picture without redrawing it.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Pan(pub Vec2);

/// Registers the journey screen.
pub(super) fn plugin(app: &mut App) {
    let redraw = resource_changed::<View>.or_else(resource_changed::<Progress>);
    let open = (
        hands::select,
        hands::zoom,
        hands::acts,
        hands::moves,
        hands::pointer,
        paint::redraw.run_if(redraw),
        paint::slide.run_if(resource_changed::<Pan>),
    );
    let toggle = crate::screens::playing.pipe(open::toggle);
    app.init_state::<Journey>()
        .init_resource::<View>()
        .init_resource::<Pan>()
        .add_systems(OnEnter(Journey::Open), open::enter)
        .add_observer(hands::pick)
        .add_systems(PostUpdate, open::free.run_if(shown))
        .add_systems(
            Update,
            (
                toggle.run_if(in_state(crate::screens::Screen::Gameplay).or_else(shown)),
                open.chain().run_if(in_state(Journey::Open)),
            ),
        );
}
