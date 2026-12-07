//! The material of the ground: the standard lit material, with the light of the place it shows.
//!
//! The lights of the scene are the lights at the camera. Ground seen from far stands under
//! another height of the star, so its shader swaps the light of the camera for the light of its
//! own place, by the rule of `render::daylight`. Under the camera the two are the same and the
//! ground is lit exactly as the standard material lights it.

use bevy::asset::{AssetEventSystems, RenderAssetUsages, embedded_asset};
use bevy::pbr::{ExtendedMaterial, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};

mod files;
mod frame;
mod layers;
mod load;
mod look;
mod mips;
mod season;
pub mod shelter;
mod solid;
mod stone;
#[cfg(test)]
mod tests_layers;
#[cfg(test)]
mod tests_matte;
#[cfg(test)]
mod tests_shelter;
#[cfg(test)]
mod tests_stone;
mod tune;

use super::blades::TurfUniform;
use super::props::PropAssets;
use super::sea::OFFING_TEXELS;
use crate::render::{CloudShade, PlaceLight, PlaceLit, PlaceUniform, SeasonLight, SeasonLit};

pub use layers::KindsUniform;
pub use look::{
    ATTRIBUTE_PARENT_COLOUR, ATTRIBUTE_PARENT_NORMAL, ATTRIBUTE_PARENT_POSITION, ATTRIBUTE_SHELTER,
    ATTRIBUTE_STRATA,
};
pub use season::season_map;
pub use solid::{Solid, SolidGround};
#[cfg(test)]
pub use stone::ATTRIBUTE_STONE_AT;
pub use stone::{ATTRIBUTE_STONE, Facets, NodeMaterial, StonesUniform, stoned};

/// Texel of the light texture that holds the wind gusts over the turf, after the open sea: how far the gusts
/// have drifted along the two chart axes in metres, wrapped to the period of the turf, and how strong they
/// blow. The `GUST_AT` of `turf.wesl`; the blades write it.
pub const GUST_AT: usize = PlaceUniform::FIELDS + CloudShade::TEXELS + OFFING_TEXELS;

/// The material every mesh of the world shares: terrain near and far, props, grass and buildings.
pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Daylit>;

/// What the ground shader adds to the standard material: the light of the planet under the camera.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Daylit {
    /// The star, the air and the planet the ground is lit by, and the light the scene carries:
    /// the block of [`PlaceUniform`], one field per texel. It is a texture and not a uniform
    /// because it changes every frame, and a texture is rewritten in place, while a changed
    /// material makes the renderer take up again every mesh that is drawn with it.
    #[texture(100, filterable = false)]
    pub place: Handle<Image>,
    /// The look of the turf of the planet, which carpets the open ground of its living planets.
    #[uniform(101)]
    pub turf: TurfUniform,
    /// The season of the planet under the camera: the block of `SeasonUniform`, one field per texel, in
    /// a texture for the same reason as the light of the place.
    #[texture(102, filterable = false)]
    pub season: Handle<Image>,
    /// The albedo of the ground materials, one layer each, which only a terrain mesh reads. Nothing
    /// until the arrays are built, after the start: see `ground/load.rs`.
    #[texture(110, dimension = "2d_array")]
    #[sampler(111)]
    pub albedo: Option<Handle<Image>>,
    /// The normal, roughness and height of the ground materials, one layer each.
    #[texture(112, dimension = "2d_array")]
    pub pack: Option<Handle<Image>>,
    /// The planet frame the ground materials are laid in, four texels: see `ground/frame.rs`.
    #[texture(113, filterable = false)]
    pub frame: Option<Handle<Image>>,
    /// The mean colour and the repeat of each ground material, and whether the arrays are bound.
    #[uniform(114)]
    pub kinds: KindsUniform,
    /// The minerals the surface of a stone reads, see `ground/stone.wesl`.
    #[uniform(115)]
    pub stones: StonesUniform,
}

/// Returns the bytes of the texels that hold `place`, in the order `place_from` of
/// `daylight.wesl` reads them.
pub fn texels(place: &PlaceUniform) -> [u8; PlaceUniform::BYTES] {
    let mut bytes = [0; PlaceUniform::BYTES];
    let numbers = place
        .fields()
        .into_iter()
        .flat_map(|field| field.to_array());
    for (slot, number) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(numbers) {
        *slot = number.to_le_bytes();
    }
    bytes
}

/// Builds the texture that carries the light block to the ground shader, all zero: no light of
/// a place and no cloud shadow, so the ground is lit as the standard material lights it. After
/// the fields of the block it holds the patch of cloud shadow, then the look of the open sea, which the
/// sea writes, then the gusts over the turf at [`GUST_AT`], which the blades write.
pub fn place_map() -> Image {
    let size = Extent3d {
        width: (GUST_AT + 1) as u32,
        height: 1,
        depth_or_array_layers: 1,
    };
    Image::new(
        size,
        TextureDimension::D2,
        vec![0; PlaceUniform::BYTES + 16 * (CloudShade::TEXELS + OFFING_TEXELS + 1)],
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    )
}

/// Writes the light of the planet under the camera into the texture of the ground material,
/// in place, whenever it changed, and the patch of cloud shadow after it whenever it was worked
/// out again.
pub fn light(
    (place, shade): (Res<PlaceLight>, Res<CloudShade>),
    assets: Option<Res<PropAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut copied: Local<u32>,
) {
    let Some(assets) = assets else {
        return;
    };
    let bytes = texels(&place.0);
    let fresh = *copied != shade.revision;
    let same = |image: &Image| {
        let data = image.data.as_deref();
        !fresh && data.and_then(|data| data.get(..PlaceUniform::BYTES)) == Some(&bytes[..])
    };
    if images.get(&assets.place).is_none_or(same) {
        return;
    }
    let Some(mut image) = images.get_mut(&assets.place) else {
        return;
    };
    if let Some(data) = image.data.as_mut() {
        let (head, tail) = data.split_at_mut(PlaceUniform::BYTES);
        head.copy_from_slice(&bytes);
        if fresh {
            shade.write(tail);
            *copied = shade.revision;
        }
    }
}

/// Embeds the shaders, registers the material and its warm-up, and lights it once the camera is
/// tracked, before the frame's asset changes are sent to the renderer. Every shader of the material is
/// embedded before the material plugin, which may ask for its vertex stages at once: asked first, a
/// stage is not found, and the ground draws with none.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "ground.wesl");
    app.add_plugins((look::plugin, load::plugin));
    if app
        .world()
        .contains_resource::<Assets<bevy::shader::Shader>>()
    {
        bevy::shader::load_shader_library!(app, "turf.wesl");
    }
    app.add_plugins(MaterialPlugin::<GroundMaterial>::default())
        .add_plugins(MaterialPlugin::<NodeMaterial>::default())
        .init_resource::<PlaceLight>()
        .init_resource::<CloudShade>()
        .init_resource::<SeasonLight>()
        .add_systems(
            PostUpdate,
            (
                light.after(PlaceLit),
                season::follow
                    .after(SeasonLit)
                    .run_if(resource_exists::<PropAssets>),
            )
                .before(AssetEventSystems),
        );
    crate::render::warm_material::<GroundMaterial>(app);
    crate::render::warm_material::<NodeMaterial>(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the numbers the texture of the ground material of `app` holds, and whether the
    /// material still is the standard one with its lookup and its finish.
    fn ground(app: &App) -> (Vec<f32>, bool) {
        let assets = app.world().resource::<PropAssets>();
        let materials = app.world().resource::<Assets<GroundMaterial>>();
        let images = app.world().resource::<Assets<Image>>();
        let material = materials
            .get(&assets.material)
            .expect("the ground material");
        let map = images.get(&material.extension.place).expect("its light");
        let bytes = map.data.as_deref().unwrap_or_default().as_chunks::<4>().0;
        let base = &material.base;
        let kept = base.base_color_texture.is_some()
            && (base.perceptual_roughness, base.reflectance) == (0.95, 0.05);
        let numbers: Vec<f32> = bytes.iter().map(|b| f32::from_le_bytes(*b)).collect();
        (numbers[..4 * PlaceUniform::FIELDS].to_vec(), kept)
    }

    /// The ground starts with no light of a place, so it is the standard material, and its
    /// texture takes the light of the planet as soon as there is one, field by field in the
    /// order of the block, with the lookup and the finish of the material kept.
    #[test]
    fn the_ground_takes_the_light_of_the_planet() {
        let mut app = App::new();
        let mut materials = Assets::<GroundMaterial>::default();
        let mut images = Assets::<Image>::default();
        app.insert_resource(PropAssets::new(&mut materials, &mut images))
            .insert_resource(materials)
            .insert_resource(images)
            .init_resource::<PlaceLight>()
            .init_resource::<CloudShade>()
            .add_systems(Update, light);
        app.update();
        assert_eq!(ground(&app), (vec![0.0; 4 * PlaceUniform::FIELDS], true));
        let lit = PlaceUniform {
            centre: Vec4::new(0.0, -6000.0, 0.0, 6000.0),
            air: Vec4::new(4000.0, 60.0, 1.0, 0.0),
            eye_sky: Vec4::new(1.0, 2.0, 3.0, 4.0),
            ..default()
        };
        app.world_mut().resource_mut::<PlaceLight>().0 = lit;
        app.update();
        let (numbers, kept) = ground(&app);
        let fields: Vec<f32> = lit.fields().iter().flat_map(Vec4::to_array).collect();
        assert!(kept && numbers == fields);
        assert_eq!(numbers[12..16], [4000.0, 60.0, 1.0, 0.0]);
        assert_eq!(numbers[24..28], [1.0, 2.0, 3.0, 4.0]);
    }
}
