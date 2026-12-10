//! The re-entry sheath and the vapour cone follow the propagated world pose of the ship: once the
//! ship has moved, the craft and the cone sit where it is, not where it was.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::render::{Craft, Heat, HeatSet};
use crate::ship::Ship;
use crate::ship::exhaust::Exhaust;
use crate::ship::wake::cone;
use crate::space::{Frame, Location, Travel};
use crate::universe::BodyId;

/// Returns the heat of a re-entry, whose craft sits 900 metres down the negative X axis.
fn craft_heat() -> Heat {
    let mut heat = Heat::default();
    heat.offer(
        crate::ship::heat::glow_for(0.05, 4_000.0, -800.0, Default::default()),
        Craft {
            centre: Vec3::new(-900.0, 0.0, 0.0),
            heading: Vec3::NEG_Z,
            radius: 4.5,
            roof: Vec3::Y,
        },
    );
    heat.craft.centre = Vec3::new(-900.0, 0.0, 0.0);
    heat
}

/// Adds the systems that align the craft with the ship and check that it stands at `moved`.
fn align_systems(app: &mut App, moved: Vec3) {
    let check = move |heat: Res<Heat>| {
        assert!((heat.craft.centre - moved).length() < 1e-4);
    };
    app.add_systems(
        PostUpdate,
        (
            crate::ship::heat::align
                .after(TransformSystems::Propagate)
                .before(HeatSet),
            check.in_set(HeatSet),
            cone::follow.after(TransformSystems::Propagate),
        ),
    );
}

/// Returns an app where a ship at rest stands at `moved`, with a re-entry heat and a vapour cone
/// that follow it.
fn pose_app(moved: Vec3) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin));
    let ship = app
        .world_mut()
        .spawn((
            Ship::at_rest(Frame::Surface(BodyId::default()), DVec3::Y, DQuat::IDENTITY),
            Exhaust::default(),
            Transform::from_translation(moved),
        ))
        .id();
    app.insert_resource(craft_heat());
    app.insert_resource(Location {
        body: BodyId::default(),
        travel: Travel::InShip,
    });
    app.world_mut().spawn((
        cone::Vapour { ship, shown: 0.6 },
        Transform::from_translation(Vec3::new(-900.0, 0.0, 0.0)),
    ));
    align_systems(&mut app, moved);
    app
}

/// Re-entry sheath and vapour cone lock to the ship's propagated world pose after moving.
#[test]
fn sheath_and_cone_follow_post_update_pose() {
    let moved = Vec3::new(420.0, 18.0, -75.0);
    let mut app = pose_app(moved);
    app.update();
    let aligned = app.world().resource::<Heat>();
    assert!(
        (aligned.craft.centre - moved).length() < 1e-4,
        "craft stayed at {:?}",
        aligned.craft.centre
    );
    let mut cones = app.world_mut().query::<(&cone::Vapour, &GlobalTransform)>();
    let (_, cone_pose) = cones.single(app.world()).expect("cone present");
    assert!(cone_pose.translation().distance(moved) < 20.0);
}
