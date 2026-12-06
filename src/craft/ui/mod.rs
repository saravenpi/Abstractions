//! The pack and the workshop: one screen over the blurred game, opened on its key on foot.
//!
//! - Three tabs, Pack, Craft and Recipes, show one pane at a time; the inventory key opens the
//!   Pack tab, and the right mouse button at a station opens Craft.
//! - The Pack tab lists what the robot carries under Tools, Arms, Armour and Materials, each row
//!   with a short fact: a count, rounds, defense or condition.
//! - The Craft tab lists only what can be made where the robot stands: by hand away from a
//!   station, everything at one. Every tool and weapon is a recipe of the catalogue, as anything
//!   else: a shelf whose list alone scrolls, beside a panel whose actions stay in view.
//! - The Recipes tab is the guide: every recipe known and the goals, with where each is made and
//!   Track, never Make.
//! - The hotbar runs under every tab, so a made tool is seen going into its slot.
//! - [`hotbar`] draws the six slots at the bottom of the game while the screen is closed.
//! - Every tool has one icon, drawn from its parts and kept as an image, in all these places;
//!   every material has the icon of what it is.
//!
//! - The Pack tab shows the robot itself, turning slowly, and a drag on it turns it by hand
//!   (`spin`), with the armor slots beside the parts they cover and its health, shield and
//!   armor under it; the grid of the pack stands apart.
//! - The mouse picks an item up onto the pointer and puts it down, or drags it, between the grid,
//!   the hotbar, the armor slots and the backpack slot ([`drag`], `hold`, `send`).
//!
//! Every action is a button; its key, where it has one, runs the same deed with no cap shown, and
//! the line at the bottom names at most three gestures no button shows.

mod bag;
mod bar_view;
mod bench;
mod catalog_panel;
mod catalog_result;
mod catalog_ui;
pub mod chest_page;
mod click;
mod deeds;
mod deeds_drag;
mod deeds_grid;
mod doll;
pub mod drag;
mod figure;
mod fit_sheet;
mod gate;
mod glyph;
pub mod grid;
mod grid_detail;
mod guide;
pub mod here;
mod hold;
pub mod hotbar;
mod keep;
mod keys;
pub mod legend;
mod lines;
mod link;
mod load;
pub mod models;
mod models_geom;
mod open;
mod paint;
mod point;
pub mod render3d;
mod rounds;
mod scene;
mod search;
pub mod seen;
mod send;
mod sheet;
mod shelf;
pub mod slots;
mod spin;
mod stock;
mod stock_rows;
mod tiles;
mod tune;
mod turn;
mod view;
mod view_tabs;
mod worn;

#[cfg(test)]
pub(crate) mod rig;
#[cfg(test)]
mod tests_bag;
#[cfg(test)]
mod tests_blocks;
#[cfg(test)]
mod tests_catalog;
#[cfg(test)]
mod tests_catalog_fit;
#[cfg(test)]
mod tests_chest_page;
#[cfg(test)]
mod tests_drag;
#[cfg(test)]
mod tests_drop;
#[cfg(test)]
mod tests_fit;
#[cfg(test)]
mod tests_gate;
#[cfg(test)]
mod tests_guide;
#[cfg(test)]
mod tests_hold;
#[cfg(test)]
mod tests_hotbar;
#[cfg(test)]
mod tests_hotbar_icon;
#[cfg(test)]
mod tests_icons;
#[cfg(test)]
mod tests_keep;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_letters;
#[cfg(test)]
mod tests_lines;
#[cfg(test)]
mod tests_load;
#[cfg(test)]
mod tests_places;
#[cfg(test)]
mod tests_preview3d;
#[cfg(test)]
mod tests_result;
#[cfg(test)]
mod tests_rounds;
#[cfg(test)]
mod tests_scene;
#[cfg(test)]
mod tests_send;
#[cfg(test)]
mod tests_spin;
#[cfg(test)]
mod tests_stat_fit;
#[cfg(test)]
mod tests_tabs;
#[cfg(test)]
mod tests_turn;

pub use bench::{Bench, Pane};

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

/// Registers the open screen: its keys and the mouse on its cells first, then its drawing when
/// what it shows changes, and the clicks on its buttons.
fn screen(app: &mut App) {
    let changed = resource_changed::<Bench>
        .or_else(resource_changed::<Pack>)
        .or_else(resource_exists_and_changed::<crate::craft::chest::Near>);
    let moved = resource_changed::<Bench>.or_else(resource_changed::<Pack>);
    let opened = in_state(Workshop::Open);
    let acted = on_message::<drag::Pointed>;
    let pointed = point::pointed.run_if(opened.clone().and_then(acted));
    let free = opened.clone().and_then(not(crate::ui::typing));
    app.add_systems(OnEnter(Workshop::Open), open::enter)
        .add_systems(OnExit(Workshop::Open), send::forget)
        .add_observer(click::on_activate)
        .add_observer(search::typed)
        .add_systems(
            Update,
            (
                crate::screens::playing
                    .pipe(open::toggle)
                    .run_if(crate::craft::ground::grounded)
                    .run_if(not(crate::ui::typing)),
                search::leave.run_if(opened.clone().and_then(crate::ui::typing)),
                (keys::step, keys::act).run_if(free),
                send::let_go.run_if(opened.clone()).after(drag::hover),
                pointed.after(drag::track),
                (paint::draw, paint::show_tab).run_if(opened.clone().and_then(changed)),
                keep::restyle.run_if(opened.clone().and_then(moved)),
                (figure::stats, view::fit_list).run_if(opened),
            )
                .chain()
                .run_if(in_state(crate::screens::Screen::Gameplay).or_else(shown)),
        );
}

/// Registers the mouse on the cells of the pack screen and of the chest screen: the cell under
/// the pointer and the drag while either is open, and the picture that follows the pointer.
fn dragging(app: &mut App) {
    let pointing = || shown.or_else(crate::craft::chest::shown);
    app.init_resource::<drag::Drag>()
        .init_resource::<drag::Over>()
        .add_message::<drag::Pointed>()
        .add_systems(OnExit(Workshop::Open), drag::release)
        .add_systems(
            OnExit(crate::craft::chest::ChestScreen::Open),
            drag::release,
        )
        .add_systems(
            Update,
            (
                drag::hover.run_if(pointing()),
                drag::track.run_if(pointing()),
                drag::ghost.run_if(drag::showing),
            )
                .chain(),
        );
}

/// Registers the pack screen, the hotbar, tool bitmaps, and 3D isometric item previews. A preview
/// is painted in the frame its slot is drawn, so a slot drawn again never shows without its picture.
pub(crate) fn plugin(app: &mut App) {
    app.init_state::<Workshop>().init_resource::<Bench>();
    app.init_resource::<turn::Turn>();
    app.add_systems(
        Update,
        (
            turn::start.run_if(resource_changed::<Bench>),
            turn::spin.run_if(turn::turning),
            render3d::paint_previews
                .run_if(any_with_component::<render3d::Preview3d>)
                .after(hotbar::fill)
                .after(keep::restyle),
        ),
    );
    dragging(app);
    screen(app);
    doll::plugin(app);
    hotbar::plugin(app);
}
