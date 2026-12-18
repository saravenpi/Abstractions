//! Tests of the model override helpers: disk check and red-to-orange accent tint shifting.

use bevy::asset::AssetPlugin;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{asset_exists, empty_mesh, gltf_ready, shift_red_to_orange, shift_red_to_orange_rgba};

/// Red accent pixels shift toward warm orange while grey, white, dark hull, blue and already
/// orange pixels remain untouched.
#[test]
fn red_accents_shift_to_warm_orange() {
    let mut pixels = [
        255, 0, 0, 255, 180, 20, 20, 200, 128, 128, 128, 255, 255, 255, 255, 255, 24, 26, 30, 255,
        30, 90, 220, 255, 255, 140, 20, 255,
    ];
    shift_red_to_orange_rgba(&mut pixels);
    assert_eq!(&pixels[0..4], &[255, 107, 0, 255]);
    assert_eq!(pixels[4], 180);
    assert!(pixels[5] > 55 && pixels[5] < 80, "got green {}", pixels[5]);
    assert_eq!((pixels[6], pixels[7]), (20, 200));
    assert_eq!(&pixels[8..12], &[128, 128, 128, 255]);
    assert_eq!(&pixels[12..16], &[255, 255, 255, 255]);
    assert_eq!(&pixels[16..20], &[24, 26, 30, 255]);
    assert_eq!(&pixels[20..24], &[30, 90, 220, 255]);
    assert_eq!(&pixels[24..28], &[255, 140, 20, 255]);
}

/// Material tint shifting warms red `StandardMaterial`s and leaves neutral hull materials intact.
#[test]
fn material_shift_preserves_neutral_hull_tones() {
    let mut red = StandardMaterial {
        base_color: Color::srgba(0.95, 0.05, 0.05, 0.8),
        emissive: LinearRgba::rgb(2.0, 0.02, 0.02),
        ..default()
    };
    shift_red_to_orange(&mut red);
    let base = red.base_color.to_srgba();
    assert!((base.red - 0.95).abs() < 1e-4 && (base.alpha - 0.8).abs() < 1e-4);
    assert!(base.green > 0.30 && base.green < 0.45, "got {}", base.green);
    assert!(red.emissive.green > red.emissive.blue * 3.0);

    let hull = StandardMaterial {
        base_color: Color::srgb(0.82, 0.82, 0.80),
        ..default()
    };
    let mut shifted_hull = hull.clone();
    shift_red_to_orange(&mut shifted_hull);
    assert_eq!(shifted_hull.base_color, hull.base_color);
}

/// Missing `.glb` files report false so callers never ask the asset server to load them.
#[test]
fn missing_asset_path_returns_false() {
    assert!(!asset_exists("models/nonexistent-override-test.glb"));
}

/// The glTF run condition returns false in headless apps without `GltfPlugin`.
#[test]
fn gltf_ready_false_without_gltf_plugin() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    let ready = app.world_mut().run_system_once(gltf_ready).unwrap();
    assert!(!ready);
}

/// The blank override mesh carries position, normal and UV attributes for PBR prepass validation.
#[test]
fn empty_mesh_has_prepass_attributes() {
    let mesh = empty_mesh();
    assert!(mesh.attribute(Mesh::ATTRIBUTE_POSITION).is_some());
    assert!(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
    assert!(mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some());
    assert_eq!(mesh.count_vertices(), 3);
}
