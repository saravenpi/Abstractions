//! Surface texture tests: the six faces of a ball become six layers with every mipmap, a body of
//! a few pixels reads the mean colour of its surface from the last of them and no relief, and the
//! texture memory of each level is what the report states: about 128 MiB for each of the two
//! textures of the finest level.

use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureViewDimension};
use bevy::tasks::{AsyncComputeTaskPool, TaskPool};

use super::bake::{Surface, UPLOAD_WAIT, finish};
use super::material::BodyMaterial;
use super::surface::{Kind, bytes, halve, image, layer, mips};
use super::tests_bake::worlds;
use crate::universe::Universe;
use crate::world::Globe;
use crate::world::globe::Face;
use crate::world::globe::far::{Map, SIDES, Tally, ball, face};

/// Returns the linear colour and sea share the bytes of one texel stand for.
fn decode(texel: &[u8]) -> Vec4 {
    let colour = |byte: u8| Srgba::gamma_function(f32::from(byte) / 255.0);
    Vec4::new(
        colour(texel[0]),
        colour(texel[1]),
        colour(texel[2]),
        f32::from(texel[3]) / 255.0,
    )
}

/// Returns the bytes of the texture `kind` of the six `maps`, layer after layer, each followed by its
/// mipmaps, as the bake lays them out.
fn layers(maps: &[Map], kind: Kind) -> Vec<u8> {
    maps.iter().flat_map(|map| layer(map, kind)).collect()
}

/// Returns the six faces of the home planet of seed 7 at the coarsest level.
fn home() -> (Arc<Globe>, Vec<Map>) {
    let universe = Universe::new(7);
    let globe = Arc::new(Globe::of(&universe.planet(universe.home())));
    let maps = Face::ALL
        .map(|at| face(&globe, at, SIDES[0]))
        .into_iter()
        .collect();
    (globe, maps)
}

/// A texture of faces of 64 texels holds seven levels per layer, down to one texel, and takes a
/// third more than its first level; a level of 1024 texels takes about 32 MiB, and the finest, of
/// 2048, about 128 MiB.
#[test]
fn the_texture_holds_every_mipmap() {
    assert_eq!((mips(64), mips(1024), mips(1)), (7, 11, 1));
    assert_eq!(bytes(64), 6 * 4 * (4096 + 1024 + 256 + 64 + 16 + 4 + 1));
    assert!(bytes(SIDES[2]) < 33 << 20 && bytes(SIDES[2]) > 31 << 20);
    assert!(bytes(SIDES[3]) < 129 << 20 && bytes(SIDES[3]) > 127 << 20);
    let flat = vec![Vec4::splat(0.5); 16];
    assert_eq!(halve(&flat, 4), vec![Vec4::splat(0.5); 4]);
    let ramp: Vec<Vec4> = (0..4).map(|k| Vec4::splat(k as f32)).collect();
    assert_eq!(halve(&ramp, 2), vec![Vec4::splat(1.5)]);
}

/// The six faces of a ball become a texture of six layers read as an array, with all its
/// mipmaps, and as many bytes as the texture holds.
#[test]
fn a_ball_becomes_a_layered_texture() {
    let (_, maps) = home();
    let texture = image(layers(&maps, Kind::Colour), 64, Kind::Colour);
    let size = texture.texture_descriptor.size;
    assert_eq!(
        (size.width, size.height, size.depth_or_array_layers),
        (64, 64, 6)
    );
    assert_eq!(texture.texture_descriptor.mip_level_count, 7);
    let view = texture
        .texture_view_descriptor
        .as_ref()
        .and_then(|view| view.dimension);
    assert_eq!(view, Some(TextureViewDimension::D2Array));
    assert_eq!(texture.data.as_ref().map(Vec::len), Some(bytes(64)));
}

/// A body of a few pixels reads the last mipmap of its six layers, which keeps the mean colour
/// and the sea of its whole surface within a few hundredths.
#[test]
fn a_dot_keeps_the_mean_colour() {
    let (globe, maps) = home();
    let tallies: Vec<Tally> = maps.iter().map(Tally::from).collect();
    let dot = ball(&globe, &tallies);
    let data = layers(&maps, Kind::Colour);
    let layer = data.len() / 6;
    let last = (0..6).map(|k| decode(&data[(k + 1) * layer - 4..(k + 1) * layer]));
    let seen = last.sum::<Vec4>() / 6.0;
    let off = (seen.truncate() - dot.mean).abs().max_element();
    assert!(off < 0.03, "{seen} against {}", dot.mean);
    assert!(
        (seen.w - dot.sea).abs() < 0.05,
        "{} against {}",
        seen.w,
        dot.sea
    );
    assert!(dot.mean.max_element() > 0.01, "{}", dot.mean);
}

/// The relief of a ball is a texture of six layers of plain numbers, as large as the colour, and
/// a dot reads almost no lean from its last mipmap, the slopes of a whole face cancelling out, and
/// most of the open sky.
#[test]
fn a_dot_shows_no_relief() {
    let (_, maps) = home();
    let relief = image(layers(&maps, Kind::Relief), 64, Kind::Relief);
    assert_eq!(relief.texture_descriptor.format, TextureFormat::Rgba8Unorm);
    assert_eq!(relief.data.as_ref().map(Vec::len), Some(bytes(64)));
    let data = layers(&maps, Kind::Relief);
    let layer = data.len() / 6;
    for k in 0..6 {
        let last = &data[(k + 1) * layer - 4..(k + 1) * layer];
        let lean = last[..3]
            .iter()
            .map(|b| (f32::from(*b) / 255.0 * 2.0 - 1.0).abs());
        assert!(lean.fold(0.0, f32::max) < 0.05, "face {k}: {last:?}");
        assert!(last[3] > 178, "face {k}: {last:?}");
    }
}

/// Newly baked textures wait `UPLOAD_WAIT` frames in `Surface::staged` before binding onto the
/// material, so the upload budget finishes transferring them first.
#[test]
fn finished_textures_wait_upload_frames_before_binding() {
    AsyncComputeTaskPool::get_or_init(TaskPool::new);
    let (home, _) = worlds();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<BodyMaterial>()
        .add_systems(Update, finish);
    let mut mats = app.world_mut().resource_mut::<Assets<BodyMaterial>>();
    let handle = mats.add(BodyMaterial::planet(&home));
    let baking = Surface::start(&home).unwrap();
    let baked = (baking, MeshMaterial3d(handle.clone()));
    let entity = app.world_mut().spawn(baked).id();
    while app.world().get::<Surface>(entity).unwrap().staged.is_none() {
        app.update();
        std::thread::sleep(Duration::from_millis(10));
    }
    let has_surf = |a: &App| {
        a.world()
            .resource::<Assets<BodyMaterial>>()
            .get(&handle)
            .unwrap()
            .surface
            .is_some()
    };
    for _ in 0..=UPLOAD_WAIT {
        assert!(!has_surf(&app));
        app.update();
    }
    assert!(has_surf(&app) && app.world().get::<Surface>(entity).unwrap().held[0].is_some());
}
