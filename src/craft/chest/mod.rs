//! Placeable shared chests, flickering torches, workbenches, the hold of the ship, and the
//! dual-grid chest storage overlay.

mod breaking;
pub mod codec;
pub mod fit_in;
mod gather;
pub mod haul;
pub mod hold;
mod open;
mod place;
mod prop_mesh;
mod save;
mod show;
mod stack;
mod station;
pub mod stock;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_break;
#[cfg(test)]
mod tests_drag;
#[cfg(test)]
mod tests_haul;
#[cfg(test)]
mod tests_hold;
#[cfg(test)]
mod tests_keep;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_refuse;
#[cfg(test)]
mod tests_stack;
#[cfg(test)]
mod tests_station;
mod ui;
mod ui_detail;
mod ui_drag;
mod ui_guard;
mod ui_hold;
mod ui_keep;
mod ui_keys;
mod ui_move;
mod ui_ops;
mod ui_point;

use std::time::Duration;

pub use breaking::{break_placed, spill};
pub use place::PropPlaced;
pub use station::{Near, bench_tris};

use abstractions_net::chest::{Chests, PlacedProp};
use abstractions_net::wire::ChestAct;
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use crate::craft::ui::drag::{self, Pointed};
use crate::saves::ActiveWorld;
use crate::screens::in_control;
use crate::space::{Anchor, on_foot};

/// Interval in seconds between proximity sync sweeps for placed chests and torches.
const SYNC_STEP: f32 = 0.25;

/// Whether the dual-grid chest storage overlay is open.
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChestScreen {
    /// No chest overlay is open.
    #[default]
    Closed,
    /// A placed chest overlay is open.
    Open,
}

/// Run condition: true while the chest storage overlay is open.
pub fn shown(state: Option<Res<State<ChestScreen>>>) -> bool {
    state.is_some_and(|state| *state.get() == ChestScreen::Open)
}

/// Slot address inside either the open chest (`0..24`) or the player's pack (`0..30`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChestCursor {
    /// Slot index `0..24` inside the currently open chest.
    Chest(usize),
    /// Slot index `0..30` inside [`crate::craft::pack::Pack::grid`].
    Pack(usize),
}

/// World-wide placed chests and torches, plus pending client actions for multiplayer sessions.
#[derive(Resource, Default, Debug)]
pub struct ChestWorld {
    /// Authoritative local or server-replicated placed props.
    pub chests: Chests,
    /// True while connected to a server that owns chest authority.
    pub remote: bool,
    /// Outgoing actions queued for the network layer to send and drain.
    pub asks: Vec<ChestAct>,
    /// Props this player broke, taken out of the world and not put in the pack yet.
    pub broken: Vec<PlacedProp>,
}

impl ChestWorld {
    /// Applies `act` locally when offline, or queues it in [`Self::asks`] when [`Self::remote`].
    pub fn emit(&mut self, act: ChestAct) {
        if self.remote {
            self.asks.push(act);
            return;
        }
        match act {
            ChestAct::Place {
                body,
                dir,
                yaw,
                kind,
            } => {
                let _ = self.chests.place(body, dir, yaw, kind);
            }
            ChestAct::Break { id } => self.broke(id, true),
            ChestAct::SetSlot { id, slot, item } => {
                let _ = self.chests.set_slot(id, slot, item);
            }
            ChestAct::Sort { id } => {
                let _ = self.chests.sort_slots(id, stack::cap);
            }
        }
    }
}

impl ChestWorld {
    /// Takes the prop `id` out of the world once its break is settled, here or by the server. When
    /// `mine`, this player broke it: the prop waits in [`Self::broken`] to go into its pack.
    pub fn broke(&mut self, id: u64, mine: bool) {
        if let Some(prop) = self.chests.remove(id)
            && mine
        {
            self.broken.push(prop);
        }
    }
}

/// Run condition: a prop this player broke waits to go into the pack.
fn unspilled(world: Res<ChestWorld>) -> bool {
    !world.broken.is_empty()
}

/// Currently inspected chest and selected slot cursor while [`ChestScreen::Open`].
#[derive(Resource, Default, Debug)]
pub struct OpenChest {
    /// World id of the open chest prop, if any.
    pub id: Option<u64>,
    /// Selected slot awaiting a second click to swap or merge.
    pub selected: Option<ChestCursor>,
}

/// Registers the stations: the sweep that finds the one aimed at, whenever the aim changes and
/// now and then besides, and the right mouse button that opens the workshop screen there. Also puts
/// the props this player broke in the pack, whoever settled the break, and keeps which hold is
/// whose ship.
fn stations(app: &mut App) {
    let sweep = on_timer(Duration::from_secs_f32(SYNC_STEP));
    let standing = in_control.and_then(on_foot).and_then(station::at_station);
    let aimed = resource_exists_and_changed::<crate::player::Aimed>;
    app.add_observer(station::aimable);
    app.init_resource::<Near>()
        .init_resource::<hold::Holds>()
        .add_systems(
            Update,
            (
                station::sense
                    .run_if(sweep.or_else(aimed))
                    .run_if(resource_exists::<crate::player::Aimed>),
                station::offer.run_if(standing),
            )
                .chain()
                .before(open::aim_and_open),
        );
    let landed = on_message::<crate::craft::pack::Foraged>;
    app.add_message::<crate::craft::pack::Forage>()
        .add_message::<crate::craft::pack::Foraged>()
        .add_systems(Update, breaking::smash.run_if(landed))
        .add_systems(Update, breaking::settle.run_if(unspilled));
}

/// Registers the mouse on the cells of the chest screen and the keys of its actions: what a click
/// or a drop did there is run once the drag told it, Quick Stack and Sort on their keys, all
/// before the screen is drawn again.
fn mouse(app: &mut App) {
    let acted = in_state(ChestScreen::Open).and_then(on_message::<Pointed>);
    let pointed = ui_point::pointed.after(drag::track).before(ui::paint);
    let keyed = in_state(ChestScreen::Open).and_then(ui_keys::asked);
    let keys = ui_keys::keys.after(open::close).before(ui::paint);
    app.add_systems(Update, (pointed.run_if(acted), keys.run_if(keyed)));
}

/// Registers the drawing of the placed props near the robot and the flicker of torches, after the
/// chest screen is painted and before the props are saved.
fn props(app: &mut App) {
    let sweep = on_timer(Duration::from_secs_f32(SYNC_STEP));
    app.add_systems(
        Update,
        (
            show::sync
                .run_if(sweep.or_else(resource_changed::<ChestWorld>))
                .run_if(resource_exists::<Anchor>)
                .run_if(resource_exists::<Assets<Mesh>>)
                .run_if(resource_exists::<Assets<StandardMaterial>>),
            show::flicker.run_if(any_with_component::<show::TorchFlame>),
        )
            .chain()
            .after(ui::paint)
            .before(save::store),
    );
}

/// Registers placed chests, flickering torches, dual-grid storage UI, and save hooks.
pub fn plugin(app: &mut App) {
    stations(app);
    let prop_near = in_control
        .and_then(on_foot)
        .and_then(any_with_component::<show::PropEntity>);
    let open = in_state(ChestScreen::Open);
    app.init_state::<ChestScreen>()
        .init_resource::<ChestWorld>()
        .init_resource::<OpenChest>()
        .add_message::<PropPlaced>()
        .add_systems(OnEnter(ChestScreen::Open), ui::spawn)
        .add_systems(OnExit(ChestScreen::Open), open::clear)
        .add_observer(ui_keys::on_activate)
        .add_systems(
            Update,
            (
                save::load.run_if(resource_added::<ActiveWorld>),
                place::place.run_if(in_control.and_then(on_foot)),
                breaking::break_prop.run_if(prop_near.clone()),
                open::aim_and_open.run_if(prop_near),
                (open::close, crate::craft::ui::chest_page::fit).run_if(open.clone()),
                (ui::paint, ui_keep::restyle)
                    .chain()
                    .run_if(open.and_then(ui_keep::dirty))
                    .before(crate::craft::ui::render3d::paint_previews),
                save::store.run_if(resource_changed::<ChestWorld>),
            )
                .chain(),
        );
    mouse(app);
    props(app);
}
