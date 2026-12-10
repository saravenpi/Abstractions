//! The map screen: one flat map with a list of what it shows on its left and the details of
//! the one thing selected on its right.
//!
//! - Four levels, one tab each: the surface of a world, its system, the stars of its galaxy
//!   and the galaxies ([`levels`], [`tabs`]). Opening a place goes in, Back comes out.
//! - Every level is flat and seen from above with north up. A chart is a [`diagram`] that
//!   only pans and zooms; a surface is the flat map of the planet.
//! - One thing is selected at a time ([`Desk`]): a row of the list ([`entries`], [`list`]) or
//!   a body of the map, which light each other. Selecting one by a click focuses the map on
//!   it ([`focus`]). The detail panel ([`sheet`], [`detail`]) shows its facts and its
//!   actions ([`offers`]) as buttons. Its facts turn by pages of whole rows ([`paging`]).
//! - The pointer and the keys do the same things through one [`actions::Doer`]. Only three keys
//!   show, on the quiet line under the map ([`legend`]): the rest are in Options, Controls.

pub mod actions;
mod acts;
mod cover;
pub mod desk;
mod detail;
pub mod diagram;
pub mod entries;
mod faces;
mod focus;
pub mod frame;
mod keys;
mod legend;
pub mod levels;
mod list;
pub mod measure;
pub mod offers;
mod paging;
mod reset;
mod search;
pub mod sheet;
mod source;
mod tabs;
mod tell;

pub use desk::{Desk, Pick, Scope};
pub use diagram::ChartLayer;
pub use frame::{Area, Field};

use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_widgets::Activate;

use self::actions::Doer;
use self::list::EntryButton;
use self::offers::Act;
use self::search::SearchBox;
use self::tabs::TabButton;
use crate::computer::{Computer, Input, Typing};
use crate::map::level::{Level, charting};
use crate::map::not_typing;
use crate::menus::MarkerSet;

/// The parts of a button of the screen that say what it does.
type Role = (
    Option<&'static Act>,
    Option<&'static EntryButton>,
    Option<&'static TabButton>,
    Has<SearchBox>,
);

/// Runs a button of the screen: an action of the detail panel, a row of the list, which
/// selects its entry and focuses the map on it as a click on its body does, a tab or the
/// search box.
fn on_activate(event: On<Activate>, roles: Query<Role>, mut doer: Doer) {
    let Ok((act, entry, tab, search)) = roles.get(event.entity) else {
        return;
    };
    if let Some(act) = act {
        doer.run(*act);
    }
    if let Some(EntryButton(entry)) = entry {
        doer.select(*entry);
        doer.focus();
    }
    if let Some(place) = tab.and_then(|TabButton(index)| doer.nav.tabs()[*index]) {
        doer.nav.show(place);
    }
    if search && doer.typing.is_off() {
        *doer.typing = Typing::Search;
    }
}

/// Starts the screen afresh as it opens: nothing is selected but the row of a chart, the
/// diagram is seen whole and there is no level to go back to.
fn fresh(level: Res<Level>, mut desk: ResMut<Desk>, mut scope: ResMut<Scope>) {
    *desk = Desk {
        pick: [Pick::None, Pick::Row][usize::from(*level == Level::Chart)],
        ..default()
    };
    scope.reset();
}

/// Keeps the selection true to the pins and the level, see [`Doer::settle`].
fn settle(mut doer: Doer) {
    doer.settle();
}

/// The systems that read the pointer and the keys, in the order they act. The search reads
/// every key first; the keys of the map run only while nothing is typed.
fn input() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    let chart = (
        diagram::place,
        diagram::pointer::aim,
        diagram::pointer::press,
        diagram::pointer::view,
        diagram::pointer::view_keys.run_if(not_typing),
        focus::glide,
    );
    (
        search::type_filter,
        keys::keys.run_if(not_typing),
        paging::turn.run_if(not_typing),
        chart.chain().run_if(charting),
        settle,
        list::hover,
    )
        .chain()
}

/// The systems that write the screen from its state.
fn output() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    let chart = (diagram::frame, diagram::draw::draw);
    (
        frame::fit,
        cover::lay,
        reset::gate,
        tabs::write,
        search::show_search,
        list::write,
        list::show,
        keys::rewind,
        detail::write,
        legend::write,
        chart.chain().run_if(charting),
    )
        .chain()
}

/// Hides the rows of the facts cut by the edge of their view, after the layout and before
/// the visibility is passed down.
fn clipped() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    paging::clip
        .after(UiSystems::Layout)
        .before(VisibilitySystems::VisibilityPropagate)
}

/// Run condition: the map screen is open.
fn open(state: Option<Res<State<Computer>>>) -> bool {
    state.is_some_and(|state| *state.get() == Computer::Open)
}

/// Registers the map screen.
pub(super) fn plugin(app: &mut App) {
    let read = input().in_set(Input).after(MarkerSet::Show);
    let written = output().after(Input).after(MarkerSet::Show);
    app.init_resource::<Desk>()
        .init_resource::<Scope>()
        .add_observer(on_activate)
        .add_observer(reset::reset)
        .add_systems(
            OnEnter(Computer::Open),
            (frame::spawn, fresh.after(crate::map::level::open)),
        )
        .add_systems(OnExit(Computer::Open), search::stop_typing)
        .add_systems(Update, (read, written).run_if(open))
        .add_systems(PostUpdate, clipped().run_if(open));
}

#[cfg(test)]
mod press_rig;
#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
