//! The pack and the workshop: one screen over the blurred game, opened on its key on foot.
//!
//! - Two tabs, Pack and Workshop, show one pane at a time; the inventory key opens the Pack tab.
//! - The Pack tab lists what the robot carries, grouped by kind, each row with its
//!   mass and the wear of a tool.
//! - The Workshop tab asks for an intent and shows the solver's three proposals as
//!   tool cards: its icon, the one reason that matters, what it takes from the pack, and its
//!   numbers as bars. Make takes the focused one.
//! - The hotbar runs under both tabs, so a made tool is seen going into its slot.
//! - [`hotbar`] draws the six slots at the bottom of the game while the screen is closed.
//! - Every tool has one icon, drawn from its parts and kept as an image, in all these places;
//!   every material has the icon of what it is.
//!
//! Every action is a button with its key; the keys and the pointer run the same deeds.

mod bench;
mod cards;
mod catalog_panel;
mod catalog_ui;
mod click;
mod deeds;
mod deeds_grid;
mod detail;
mod gate;
mod glyph;
mod grid;
mod grid_detail;
mod here;
pub mod hotbar;
mod intent;
mod keys;
mod kind;
mod lines;
mod make;
pub mod models;
mod models_geom;
mod offer;
mod open;
mod paint;
mod raster;
mod reason;
pub mod render3d;
#[cfg(test)]
mod rows;
mod scene;
mod sheet;
pub mod slots;
mod tiles;
mod tune;
mod view;

#[cfg(test)]
mod tests_detail;
#[cfg(test)]
mod tests_drop;
#[cfg(test)]
mod tests_fit;
#[cfg(test)]
mod tests_gate;
#[cfg(test)]
mod tests_hotbar;
#[cfg(test)]
mod tests_icons;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_lines;
#[cfg(test)]
mod tests_offer;
#[cfg(test)]
mod tests_parts;
#[cfg(test)]
mod tests_places;
#[cfg(test)]
mod tests_preview3d;

pub use bench::{Bench, Pane};
pub use kind::material_icon;

use bevy::prelude::*;

use crate::craft::pack::Pack;

/// Whether the pack screen is open. The game keeps running under it.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Workshop {
    /// The screen is hidden.
    #[default]
    Closed,
    /// The screen is shown.
    Open,
}

/// Run condition: the pack screen is open.
pub fn shown(state: Option<Res<State<Workshop>>>) -> bool {
    state.is_some_and(|state| *state.get() == Workshop::Open)
}

/// Registers the open screen: its keys first, then its drawing when what it shows changes, and the
/// clicks on its buttons.
fn screen(app: &mut App) {
    let changed = resource_changed::<Bench>
        .or_else(resource_changed::<Pack>)
        .or_else(resource_exists_and_changed::<crate::craft::chest::Near>);
    app.add_systems(OnEnter(Workshop::Open), open::enter)
        .add_observer(click::on_activate)
        .add_systems(
            Update,
            (
                crate::screens::playing.pipe(open::toggle),
                (keys::step, keys::act, click::on_right_click).run_if(in_state(Workshop::Open)),
                (paint::draw, paint::show_tab).run_if(in_state(Workshop::Open).and_then(changed)),
            )
                .chain()
                .run_if(in_state(crate::screens::Screen::Gameplay).or_else(shown)),
        );
}

/// Registers the pack screen, the hotbar, tool bitmaps, and 3D isometric item previews.
pub(crate) fn plugin(app: &mut App) {
    app.init_state::<Workshop>().init_resource::<Bench>();
    app.add_systems(
        Update,
        (
            glyph::paint.run_if(any_with_component::<glyph::Picture>),
            render3d::paint_previews.run_if(any_with_component::<render3d::Preview3d>),
        ),
    );
    screen(app);
    hotbar::plugin(app);
}
