//! The player's ship: a Newtonian rigid body that takes off, flies, warps and lands.
//!
//! The flight itself is pure 64-bit math on [`Ship`]. The systems read the helm, step the ship
//! at a fixed rate, keep the render anchor on it while the player is seated and publish
//! [`ShipTelemetry`], [`ShipEvent`] and [`Hatch`] for the rest of the game. A save asks
//! [`Logbook`] for the record of the ship.

mod assist;
mod atmo;
mod berth;
mod board;
mod body;
mod brace;
pub mod cargo;
mod churn;
mod clear;
pub mod cockpit;
mod cruise;
mod deck;
mod drag;
mod drive;
mod events;
mod exhaust;
mod flight;
mod frames;
mod fx;
mod gear;
mod glow;
mod headlight;
mod heat;
mod helm;
mod hold;
mod hull;
mod hull_cast;
mod landing;
mod legs;
mod lift;
mod mesh;
mod moons;
mod mooring;
mod orbit;
mod orbital;
mod pilot;
mod place;
mod rest;
mod restore;
mod route;
mod save;
mod shake;
mod sim;
mod sky;
mod solid;
mod sound;
mod spawn;
mod steer;
mod strike;
mod telemetry;
mod tones;
mod transit;
mod tune;
mod view;
mod wake;
mod warp;
mod wells;

#[cfg(test)]
mod tests;

pub use board::{BoardGrant, Fleet, Hatch, SwapShip, near_hatch, piloting};
pub use body::{Beside, Ship, ShipState};
pub use cruise::top_speed;
pub use drag::{SEA_DENSITY, density};
pub use events::{Impact, ShipEvent};
pub use gear::reach;
pub use glow::{Engine, level_of};
pub use helm::Helm;
pub use hull_cast::OtherHull;
pub use legs::Leg;
pub use mesh::{Looks, dress};
pub use orbital::{Note, Orbital, Reading, Regime};
pub use pilot::{Autopilot, Phase};
pub use save::Logbook;
pub use sim::Pace;
pub use spawn::airframe;
pub use telemetry::{ShipTelemetry, WarpState};
pub use view::{HULL_RADIUS, SEAT, seated};
pub use warp::{CRUISE_CAP, GALAXY_CAP, JUMP_CAP, JUMP_DISTANCE, RAMP, SPOOL_TIME, Warp};

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::home::Base;
use crate::render::{HeatSet, Warm};
use crate::saves::unplayed;
use crate::screens::{Screen, in_control, playing};
use crate::space::FrameSet;
use crate::view::ViewSet;
use crate::world::SpawnPoint;

/// The stages of the ship systems, in this order in `Update`, while playing with a ship.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShipSet {
    /// The helm, boarding and the autopilot.
    Input,
    /// Frame changes, the warp drive and the fixed flight steps.
    Flight,
    /// The planet the world streams, the render anchor, the pose of the ship and the seat the
    /// camera rig follows.
    Place,
    /// Instruments, route status, engine glow and the save record.
    Report,
    /// Post-update anchor mooring, ship placement and target follow before frame sync.
    Moor,
}

/// Puts every flight resource back to its start, for a new ship.
fn reset(commands: &mut Commands) {
    commands.insert_resource(helm::Helm::default());
    commands.insert_resource(sky::Skies::default());
    commands.insert_resource(sim::Pace::default());
    commands.insert_resource(Autopilot::default());
    commands.insert_resource(Orbital::default());
    commands.insert_resource(ShipTelemetry::default());
    commands.insert_resource(Hatch::default());
    commands.insert_resource(Fleet::default());
    commands.insert_resource(shake::Buffet::default());
}

/// Registers the flight resources and the ship messages.
fn resources(app: &mut App) {
    crate::player::interacting(app);
    app.add_observer(board::aimable)
        .init_resource::<helm::Helm>()
        .init_resource::<sky::Skies>()
        .init_resource::<sim::Pace>()
        .init_resource::<Autopilot>()
        .init_resource::<Orbital>()
        .init_resource::<ShipTelemetry>()
        .init_resource::<Hatch>()
        .init_resource::<Fleet>()
        .init_resource::<shake::Buffet>()
        .init_resource::<crate::view::ViewPrefs>()
        .add_message::<ShipEvent>()
        .add_message::<Impact>();
}

/// Registers the systems that read the pilot and fly the ship. A passenger flies nothing: the
/// headlight, the autopilot, the drive and the flight steps wait while the player rides, and the
/// frame changes go on, on the copy the session moves. The hold weighs on the flight steps.
fn flight(app: &mut App) {
    let input = (
        board::reseat.run_if(seated),
        in_control.pipe(helm::read),
        in_control.pipe(headlight::switch).run_if(piloting),
        in_control.pipe(board::board),
        route::halt.run_if(route::halting.and_then(piloting)),
        route::fly.run_if(piloting),
        orbital::watch.run_if(seated.and_then(piloting)),
    );
    let fly = (
        sim::survey,
        drive::drive.run_if(piloting),
        orbital::carry.run_if(orbital::cruising.and_then(piloting)),
        sim::simulate.run_if(not(orbital::cruising).and_then(piloting)),
    );
    app.add_systems(
        Update,
        (
            input.chain().in_set(ShipSet::Input),
            fly.chain().in_set(ShipSet::Flight),
        ),
    );
    cargo::plugin(app);
}

/// Registers the systems that place the ship and report on it.
fn display(app: &mut App) {
    let place = (
        place::track,
        place::moor.run_if(place::aloft),
        place::pose,
        view::carry.run_if(seated),
    );
    let gauges = (
        telemetry::update,
        fx::feed,
        churn::feed,
        heat::offer.run_if(heat::hot),
    );
    let report = (
        gauges.chain(),
        legs::fold,
        (route::report, route::finish, route::prefetch::write).chain(),
        (glow::throttle, glow::glow).chain(),
    );
    let placed = (
        place.chain().in_set(ShipSet::Place),
        report.in_set(ShipSet::Report),
    );
    let late = (place::moor, place::pose, view::carry.run_if(seated)).chain();
    let playing_ship = playing.and_then(any_with_component::<Ship>);
    app.add_systems(Update, placed)
        .configure_sets(Update, ViewSet::Rig.after(ShipSet::Place))
        .add_systems(
            PostUpdate,
            (
                late.in_set(ShipSet::Moor)
                    .before(FrameSet::Sync)
                    .run_if(playing_ship.clone()),
                heat::align
                    .after(TransformSystems::Propagate)
                    .before(HeatSet)
                    .run_if(playing_ship),
            ),
        );
}

/// Registers the ship resources, messages and systems. Calm water mirrors the ship.
pub(super) fn plugin(app: &mut App) {
    app.register_required_components::<Ship, crate::world::Reflected>();
    let stages = (
        ShipSet::Input,
        ShipSet::Flight,
        ShipSet::Place,
        ShipSet::Report,
    )
        .chain();
    resources(app);
    app.add_observer(route::on_engage)
        .add_observer(route::on_cancel)
        .add_observer(orbital::on_homeward)
        .configure_sets(
            Update,
            stages.run_if(playing).run_if(any_with_component::<Ship>),
        )
        .add_systems(Update, spawn::spawn.run_if(resource_added::<SpawnPoint>))
        .add_systems(Startup, spawn::warm.run_if(resource_exists::<Warm>));
    let founding = resource_exists::<Base>
        .and_then(unplayed)
        .and_then(in_state(Screen::Loading));
    app.add_systems(Update, spawn::berth_at_base.run_if(founding));
    flight(app);
    display(app);
    hull_cast::plugin(app);
    cockpit::plugin(app);
    exhaust::plugin(app);
    wake::plugin(app);
    brace::plugin(app);
    sound::plugin(app);
}
