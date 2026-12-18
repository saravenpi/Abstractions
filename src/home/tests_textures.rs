//! Tests of the optional home base PBR textures: finish-to-layer mapping, default un-textured
//! specialization, and binding loaded textures onto hull materials.

use bevy::prelude::*;

use super::super::paint::Finish;
use super::textures::{HomeTextures, bind, layer_index};
use super::{Hull, HullKey, HullLayers, HullMaterial, hull};

/// Clad, Metal, Grate and Deck map to layers 0..4 while all other finishes stay procedural.
#[test]
fn layer_index_maps_textured_finishes() {
    assert_eq!(layer_index(Finish::Clad), Some(0));
    assert_eq!(layer_index(Finish::Metal), Some(1));
    assert_eq!(layer_index(Finish::Grate), Some(2));
    assert_eq!(layer_index(Finish::Deck), Some(3));
    for finish in [
        Finish::Paint,
        Finish::Cell,
        Finish::Rubber,
        Finish::Fabric,
        Finish::Wood,
        Finish::Plant,
        Finish::Soil,
    ] {
        assert_eq!(
            layer_index(finish),
            None,
            "{finish:?} must remain procedural"
        );
    }
}

/// Default hull materials keep no texture handles and specialize without `HOME_TEXTURES`.
#[test]
fn hull_defaults_to_untextured_key() {
    let mat = hull(Vec4::new(0.2, 0.3, 0.4, 1.0));
    assert!(mat.extension.albedo.is_none());
    assert!(mat.extension.pack.is_none());
    assert_eq!(mat.extension.layers, HullLayers::default());
    assert!(!HullKey::from(&mat.extension).textured);
    let mut images = Assets::<Image>::default();
    let active = Hull {
        dust: Vec4::ZERO,
        albedo: Some(images.add(Image::default())),
        pack: Some(images.add(Image::default())),
        layers: HullLayers {
            means: [Vec4::ONE; 4],
            live: Vec4::X,
        },
    };
    assert!(HullKey::from(&active).textured);
}

/// Binding [`HomeTextures`] sets the texture handles, layer means and active flag on existing materials.
#[test]
fn bind_populates_existing_hull_materials() {
    let mut app = App::new();
    let mut images = Assets::<Image>::default();
    let albedo = images.add(Image::default());
    let pack = images.add(Image::default());
    let means = [Vec4::new(0.5, 0.5, 0.5, 2.0); 4];
    let mut materials = Assets::<HullMaterial>::default();
    let handle = materials.add(hull(Vec4::ONE));
    app.insert_resource(materials)
        .insert_resource(HomeTextures {
            albedo: albedo.clone(),
            pack: pack.clone(),
            means,
        })
        .add_systems(Update, bind);
    app.update();
    let materials = app.world().resource::<Assets<HullMaterial>>();
    let bound = materials.get(&handle).expect("hull material exists");
    assert_eq!(bound.extension.albedo, Some(albedo));
    assert_eq!(bound.extension.pack, Some(pack));
    assert_eq!(bound.extension.layers.means, means);
    assert!(bound.extension.layers.live.x > 0.5);
    assert!(HullKey::from(&bound.extension).textured);
}
