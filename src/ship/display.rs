//! Places the ship and reports on it: the systems that set its pose and feed the gauges, the route
//! and the engine glow, and the late systems that moor it and align the heat after propagation.

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use super::{Ship, ShipSet, churn, fx, glow, heat, legs, place, route, seated, telemetry, view};
use crate::render::HeatSet;
use crate::screens::playing;
use crate::space::FrameSet;
use crate::view::ViewSet;

/// Registers the systems that place the ship and report on it.
pub(super) fn display(app: &mut App) {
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
    app.add_systems(Update, placed)
        .configure_sets(Update, ViewSet::Rig.after(ShipSet::Place));
    late_systems(app);
}

/// Registers the systems that moor the ship after the flight and align the heat with it once the
/// transforms have propagated.
fn late_systems(app: &mut App) {
    let late = (place::moor, place::pose, view::carry.run_if(seated)).chain();
    let playing_ship = playing.and_then(any_with_component::<Ship>);
    app.add_systems(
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
