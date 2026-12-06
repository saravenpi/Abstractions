//! The light of the place on the hides of the animals: the hide shader reads the texture the ground
//! material reads, the light of the planet under the camera and the shadows of the clouds, and lights
//! each fragment by the light of its own place through `lit_by_place` of `render/daylight.wesl`. So an
//! animal under a cloud is in its shadow and one in the sun beside it is not, whatever stands over the
//! camera.
//!
//! A hide is made before the world has its ground material, and outside the game, as in the zoo of the
//! probe, there is none: until then it reads [`UNLIT`], a texture of zeros, which the shader takes as
//! no place, and is lit by the lights of the scene alone.

use bevy::asset::{AssetEventSystems, RenderAssetUsages};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::pelt::{HideMaterial, TuftMaterial};
use crate::world::PropAssets;

/// A texture of zeros in place of the light of a place, so a hide drawn before or outside a world is
/// lit as the standard material lights it.
pub const UNLIT: Handle<Image> = bevy::asset::uuid_handle!("3c8e51d2-7a94-4b0f-8e26-d15f9a7c4b38");

/// Returns one texel of four 32 bit zeros.
pub(super) fn unlit() -> Image {
    Image::new_fill(
        Extent3d::default(),
        TextureDimension::D2,
        &[0; 16],
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    )
}

/// Points every hide and every shell of fur at the light texture of the ground material, once there
/// is one: when it is made, and whenever a hide material is added. A material that already reads it is
/// left alone, so nothing is taken up again by the renderer.
pub(super) fn light(
    props: Res<PropAssets>,
    (mut hides, mut tufts): (ResMut<Assets<HideMaterial>>, ResMut<Assets<TuftMaterial>>),
    mut stale_hides: Local<Vec<AssetId<HideMaterial>>>,
    mut stale_tufts: Local<Vec<AssetId<TuftMaterial>>>,
) {
    let place = &props.place;
    stale_hides.extend(
        hides
            .iter()
            .filter(|(_, own)| own.extension.place != *place)
            .map(|(id, _)| id),
    );
    for id in stale_hides.drain(..) {
        if let Some(mut own) = hides.get_mut(id) {
            own.extension.place = place.clone();
        }
    }
    stale_tufts.extend(
        tufts
            .iter()
            .filter(|(_, own)| own.extension.place != *place)
            .map(|(id, _)| id),
    );
    for id in stale_tufts.drain(..) {
        if let Some(mut own) = tufts.get_mut(id) {
            own.extension.place = place.clone();
        }
    }
}

/// Puts [`UNLIT`] in the images where there are images, and points the hides at the light of the place
/// whenever the ground material or a hide material is new.
pub(super) fn plugin(app: &mut App) {
    if let Some(mut images) = app.world_mut().get_resource_mut::<Assets<Image>>() {
        let _ = images.insert(&UNLIT, unlit());
    }
    app.add_systems(
        PostUpdate,
        light
            .run_if(
                resource_exists::<PropAssets>
                    .and_then(resource_exists::<Assets<HideMaterial>>)
                    .and_then(
                        resource_changed::<PropAssets>
                            .or_else(on_message::<AssetEvent<HideMaterial>>)
                            .or_else(on_message::<AssetEvent<TuftMaterial>>),
                    ),
            )
            .before(AssetEventSystems),
    );
}
