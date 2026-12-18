//! Unit tests for aerospace base prop declarations and AABB normalization math.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::habitat::{SIZE, THICK};
use super::models::{FitProp, PROPS, PropSite, fit_props, fit_transform};
use super::paint::HULL;
use super::soup::Soup;

/// `fit_transform` scales uniformly to `target_height`, centres X/Z and grounds bottom Y on `0.0`.
#[test]
fn fit_transform_scales_and_grounds_bottom_to_zero() {
    let min = Vec3::new(1.0, 2.0, -3.0);
    let max = Vec3::new(3.0, 6.0, -1.0);
    let xf = fit_transform(min, max, 0.8);
    assert!((xf.scale - Vec3::splat(0.2)).length() < 1e-5);
    let lo = xf.transform_point(min);
    let hi = xf.transform_point(max);
    assert!(lo.y.abs() < 1e-5, "bottom y was {}", lo.y);
    assert!((hi.y - 0.8).abs() < 1e-5, "top y was {}", hi.y);
    assert!((lo.x + hi.x).abs() < 1e-5, "x not centred: {lo}..{hi}");
    assert!((lo.z + hi.z).abs() < 1e-5, "z not centred: {lo}..{hi}");
}

/// `fit_transform` handles bounds starting below `y = 0` and degenerate zero-height bounds safely.
#[test]
fn fit_transform_handles_negative_y_and_zero_height() {
    let xf = fit_transform(Vec3::new(-0.5, -1.5, -0.5), Vec3::new(0.5, 0.5, 0.5), 1.0);
    assert!((xf.scale - Vec3::splat(0.5)).length() < 1e-5);
    assert!((xf.translation.y - 0.75).abs() < 1e-5);
    let flat = fit_transform(Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0), 0.5);
    assert!(flat.scale.is_finite() && flat.translation.is_finite());
}

/// Every entry in `PROPS` has a valid path under `models/base/`, positive height, and interior
/// positions inside the habitat walls.
#[test]
fn props_table_has_valid_paths_and_bounds() {
    let inner_x = SIZE.x * 0.5 - THICK.0;
    let inner_z = SIZE.z * 0.5 - THICK.0;
    for prop in PROPS {
        assert!(prop.path.starts_with("models/base/"), "{}", prop.path);
        assert!(prop.target_height > 0.0 && prop.yaw_deg.is_finite());
        assert!(Vec3::from(prop.pos).is_finite());
        if prop.site == PropSite::Inside {
            assert!(prop.pos[0].abs() < inner_x, "{} out in X", prop.path);
            assert!(
                (0.0..SIZE.y).contains(&prop.pos[1]),
                "{} out in Y",
                prop.path
            );
            assert!(prop.pos[2].abs() < inner_z, "{} out in Z", prop.path);
        }
    }
    let count = |p: &str| PROPS.iter().filter(|prop| prop.path == p).count();
    assert_eq!(count("models/base/crew_lock_bag.glb"), 2);
    assert_eq!(count("models/base/oxygen_tank.glb"), 2);
    assert_eq!(count("models/base/crate.glb"), 2);
}

/// `fit_props` computes the combined child mesh AABB, applies `fit_transform` and removes `FitProp`.
#[test]
fn fit_props_normalizes_spawned_child_meshes_and_removes_marker() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Assets<Mesh>>();
    let mut soup = Soup::default();
    soup.slab(Vec3::new(1.0, 2.0, 0.0), Vec3::new(3.0, 6.0, 2.0), HULL);
    let mesh = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(soup.into_mesh());
    let root = app
        .world_mut()
        .spawn((
            WorldAssetRoot::default(),
            FitProp {
                target_height: 1.0,
                grounded: true,
            },
            Transform::IDENTITY,
        ))
        .with_child((
            Transform::from_translation(Vec3::new(0.0, 1.0, 0.0)),
            Mesh3d(mesh),
        ))
        .id();
    app.world_mut().run_system_once(fit_props).unwrap();
    let entity = app.world().entity(root);
    assert!(!entity.contains::<FitProp>());
    let xf = entity.get::<Transform>().expect("transform");
    assert!((xf.scale - Vec3::splat(0.25)).length() < 1e-4);
    assert!((xf.translation.y + 0.75).abs() < 1e-4);
}
