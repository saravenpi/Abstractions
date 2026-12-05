//! The map: one screen that shows the ground under the player and, a level at a time, out to
//! the whole universe.
//!
//! - [`explored`] keeps the ground each body has had uncovered and shares it on a server.
//! - [`raster`] paints the flat coloured picture of a body, clear where nobody has been.
//! - [`screen`] is the interface: a list on the left, one flat map in the middle and the
//!   details of the selected thing on the right, on four levels with a tab each.
//! - The levels: the flat map of a planet, then the charts of the board computer for a
//!   system, a galaxy and the universe, one at a time, each fading into the next.
//! - The markers: the player, friends, pins, home and the ship, each drawn as its icon.
//! - The pins: [`Places`] keeps up to eight. The pin key drops one at the feet or removes the
//!   one within ten metres, and a right click on the ground of the map drops one there.

pub mod explored;
pub mod palette;
pub mod raster;

mod action;
mod caption;
mod deeds;
#[cfg(test)]
mod deeds_tests;
mod fade;
mod geo;
#[cfg(test)]
mod geo_tests;
mod glance;
mod here;
mod known;
mod level;
mod link;
mod me;
mod nav;
mod pins;
mod pins_draw;
mod pins_join;
mod places;
mod planet;
#[cfg(test)]
pub mod rig;
mod roam;
mod ruler;
#[cfg(test)]
mod rules_tests;
pub mod screen;
mod sight;
mod spots;
mod surface;
#[cfg(test)]
mod tests;
mod typing;
#[cfg(test)]
mod typing_tests;

pub use caption::{caption, coords};
pub use deeds::{Button, Offer, offer};
pub use fade::veil;
pub use geo::{coords as place_words, from_chart, lat_lon, to_chart};
pub use level::{Level, charting, on_planet};
pub use link::{WaypointChanged, from_wire, marks_of, marks_text, to_wire};
pub use nav::Place;
pub use pins::pin_layer;
pub use places::Places;
pub use planet::planet_layer;
pub use screen::{Desk, Pick, Scope};
pub use surface::Surface;
pub use typing::not_typing;

use bevy::prelude::*;

use crate::computer::Computer;
use crate::menus::MarkerSet;
use crate::net::{Link, Receive};
use crate::screens::{in_control, playing};

/// Run condition: the map screen is open.
fn open(state: Option<Res<State<Computer>>>) -> bool {
    state.is_some_and(|state| *state.get() == Computer::Open)
}

/// The systems of the flat map of a planet: the pointer, the wheel, the keys and the lens.
fn planet_systems() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    (
        surface::widen,
        glance::aim,
        glance::press,
        glance::drop_click,
        glance::pick,
        glance::wheel,
        glance::zoom.run_if(not_typing),
        glance::recentre.run_if(not_typing),
        glance::coast,
        glance::pan.run_if(not_typing),
        surface::ease,
        surface::slide,
    )
        .chain()
        .run_if(on_planet)
}

/// Registers the systems of the open screen: the flat map of a planet, the markers, the
/// words under the map and the fade.
fn shown(app: &mut App) {
    let shown = (
        surface::enter.run_if(resource_changed::<Level>),
        planet_systems(),
        (pins::collect, pins_draw::draw),
        (planet::show, planet::picture, planet::veil, planet::say),
        (caption::caption_text, caption::coords_text),
        (fade::fade, ruler::ruler),
    );
    let after = (MarkerSet::Show, crate::computer::Input);
    app.add_systems(OnEnter(Computer::Open), level::open)
        .add_systems(
            Update,
            shown.chain().after(after.0).after(after.1).run_if(open),
        );
}

/// Registers what the map keeps between frames.
fn resources(app: &mut App) {
    app.init_resource::<Level>()
        .init_resource::<Surface>()
        .init_resource::<pins::Pins>()
        .init_resource::<Places>()
        .add_message::<WaypointChanged>();
}

/// The keys of the map outside its screen: the pin key, the name of a pin and the Go key. The
/// name reads its keys before the screen does, so the key that starts or ends it is not also a
/// key of the map.
fn keys(app: &mut App) {
    app.add_systems(
        Update,
        (
            places::drop_key.run_if(playing.and_then(not_typing)),
            places::name_keys
                .before(crate::computer::Input)
                .run_if(open),
            action::go.run_if(in_control.and_then(not_typing)),
        ),
    );
}

/// Registers the map.
pub(super) fn plugin(app: &mut App) {
    let parts = (
        explored::plugin,
        raster::plugin,
        places::plugin,
        shown,
        screen::plugin,
    );
    resources(app);
    keys(app);
    app.add_plugins(parts)
        .add_systems(
            Update,
            (
                (places::load, places::store).chain(),
                places::fill.in_set(MarkerSet::Fill),
                places::settled(),
                places::arrive.run_if(playing).run_if(places::leading),
                places::announce,
            ),
        )
        .add_systems(
            Update,
            (
                link::receive.after(Receive),
                link::send.after(places::announce),
            )
                .run_if(resource_exists::<Link>),
        );
}
