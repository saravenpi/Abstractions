//! Optional CC0 PBR texture arrays for the home base finishes, loaded off the main thread.
//!
//! Reads four albedo and pack PNG pairs (`clad`, `metal`, `grate`, `deck`) from `assets/home/` when
//! present, builds mipmaps with linear-light averaging, and binds them onto every [`HullMaterial`].

use std::path::{Path, PathBuf};

use bevy::asset::{AssetEventSystems, RenderAssetUsages};
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};
use bevy::shader::Shader;
use bevy::tasks::{
    AsyncComputeTaskPool, Task, TaskPool, block_on, futures_lite::future::poll_once,
};

#[cfg(test)]
use super::super::paint::Finish;
use super::{HullLayers, HullMaterial};

/// Texture filename prefixes in layer order: Clad (0), Metal (1), Grate (2), Deck (3).
const PREFIXES: [&str; 4] = ["clad", "metal", "grate", "deck"];

/// Repeat size in metres for each textured finish layer.
const REPEATS: [f32; 4] = [2.0, 1.0, 1.0, 2.0];

/// Maximum anisotropic samples for hull material textures.
const ANISOTROPY: u16 = 16;

/// Loaded PBR texture arrays and per-layer mean linear colours for the home base hull.
#[derive(Resource, Clone, Debug)]
pub struct HomeTextures {
    /// Albedo array for Clad (0), Metal (1), Grate (2), Deck (3), in sRGB.
    pub albedo: Handle<Image>,
    /// Pack array (tangent normal RG, roughness B, height/AO A), linear.
    pub pack: Handle<Image>,
    /// Mean linear colour (`xyz`) and repeat size in metres (`w`) for each layer.
    pub means: [Vec4; 4],
}

/// Decoded texture arrays and mean colours built off the main thread: `(albedo, pack, means)`.
type BuiltArrays = (Image, Image, [Vec4; 4]);

/// Background task building the home base texture arrays.
#[derive(Resource)]
struct LoadingTextures(Task<Option<BuiltArrays>>);

/// Returns the texture array layer index for `finish`, or `None` for procedural-only finishes.
#[cfg(test)]
pub fn layer_index(finish: Finish) -> Option<usize> {
    match finish {
        Finish::Clad => Some(0),
        Finish::Metal => Some(1),
        Finish::Grate => Some(2),
        Finish::Deck => Some(3),
        _ => None,
    }
}

/// Finds the `assets/home` directory containing all four albedo and pack PNG pairs.
fn resolve_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    let candidates = [
        Some(PathBuf::from("assets/home")),
        exe_dir.as_ref().map(|d| d.join("assets/home")),
        exe_dir
            .as_ref()
            .and_then(|d| d.parent())
            .map(|d| d.join("Resources/assets/home")),
        option_env!("CARGO_MANIFEST_DIR").map(|d| Path::new(d).join("assets/home")),
    ];
    candidates.into_iter().flatten().find(|dir| {
        PREFIXES.iter().all(|name| {
            dir.join(format!("{name}-albedo.png")).is_file()
                && dir.join(format!("{name}-pack.png")).is_file()
        })
    })
}

/// Builds the full mipmap chain for a square RGBA8 texture of `side`, averaging sRGB colour as light
/// when `lut` is provided.
fn mip_chain(level: Vec<u8>, side: u32, lut: Option<&[f32; 256]>) -> Vec<u8> {
    let mut s = side as usize;
    let (mut all, mut cur) = (level.clone(), level);
    while s > 1 {
        let half = s / 2;
        let mut next = vec![0_u8; half * half * 4];
        for (px, out) in next.chunks_exact_mut(4).enumerate() {
            let (x, y) = (px % half, px / half);
            let at = |dx: usize, dy: usize, c: usize| cur[((2 * y + dy) * s + 2 * x + dx) * 4 + c];
            let four = |c: usize| [at(0, 0, c), at(1, 0, c), at(0, 1, c), at(1, 1, c)];
            let avg =
                |c: usize| ((four(c).iter().map(|&b| u32::from(b)).sum::<u32>() + 2) / 4) as u8;
            if let Some(table) = lut {
                let ch =
                    |c: usize| four(c).iter().map(|&b| table[usize::from(b)]).sum::<f32>() * 0.25;
                let rgb = Srgba::from(LinearRgba::rgb(ch(0), ch(1), ch(2))).to_u8_array_no_alpha();
                out.copy_from_slice(&[rgb[0], rgb[1], rgb[2], avg(3)]);
            } else {
                out.copy_from_slice(&[avg(0), avg(1), avg(2), avg(3)]);
            }
        }
        all.extend_from_slice(&next);
        (cur, s) = (next, half);
    }
    all
}

/// Decodes one square power-of-two RGBA8 PNG and computes its mean linear RGB when `lut` is provided.
fn decode_layer(path: &Path, srgb: bool, lut: Option<&[f32; 256]>) -> Option<(u32, Vec<u8>, Vec3)> {
    let bytes = std::fs::read(path).ok()?;
    let (kind, formats) = (ImageType::Extension("png"), CompressedImageFormats::NONE);
    let usage = RenderAssetUsages::default();
    let img = Image::from_buffer(&bytes, kind, formats, srgb, ImageSampler::Default, usage).ok()?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || w != h || !w.is_power_of_two() {
        return None;
    }
    let texels = img.data.filter(|d| d.len() == (w * h * 4) as usize)?;
    let mean = lut.map_or(Vec3::ZERO, |table| {
        let (mut r, mut g, mut b) = (0.0_f64, 0.0_f64, 0.0_f64);
        for px in texels.chunks_exact(4) {
            r += f64::from(table[usize::from(px[0])]);
            g += f64::from(table[usize::from(px[1])]);
            b += f64::from(table[usize::from(px[2])]);
        }
        let count = (w * h) as f64;
        Vec3::new((r / count) as f32, (g / count) as f32, (b / count) as f32)
    });
    Some((w, texels, mean))
}

/// Builds a four-layer 2D texture array with mipmaps for `kind` (`"albedo"` or `"pack"`).
fn build_array(dir: &Path, kind: &str, srgb: bool) -> Option<(Image, [Vec4; 4])> {
    let lut =
        srgb.then(|| std::array::from_fn(|i| LinearRgba::from(Srgba::rgb_u8(i as u8, 0, 0)).red));
    let (mut side, mut data, mut means) = (0_u32, Vec::new(), [Vec4::ZERO; 4]);
    for (i, p) in PREFIXES.iter().enumerate() {
        let (w, px, m) = decode_layer(&dir.join(format!("{p}-{kind}.png")), srgb, lut.as_ref())?;
        (side == 0 || side == w).then_some(())?;
        (side, means[i]) = (w, m.extend(REPEATS[i]));
        data.extend(mip_chain(px, side, lut.as_ref()));
    }
    let fmt = [TextureFormat::Rgba8Unorm, TextureFormat::Rgba8UnormSrgb][usize::from(srgb)];
    let size = Extent3d {
        width: side,
        height: side,
        depth_or_array_layers: 4,
    };
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mut img = Image::new_uninit(size, TextureDimension::D2, fmt, usage);
    img.data = Some(data);
    img.texture_descriptor.mip_level_count = side.max(1).ilog2() + 1;
    let mut view = TextureViewDescriptor::default();
    view.dimension = Some(TextureViewDimension::D2Array);
    img.texture_view_descriptor = Some(view);
    let mut samp = ImageSamplerDescriptor::linear();
    samp.set_address_mode(ImageAddressMode::Repeat);
    samp.set_anisotropic_filter(ANISOTROPY);
    img.sampler = ImageSampler::Descriptor(samp);
    Some((img, means))
}

/// Polls the background texture task and inserts [`HomeTextures`] once ready.
fn poll(
    mut commands: Commands,
    mut loading: ResMut<LoadingTextures>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(built) = block_on(poll_once(&mut loading.0)) else {
        return;
    };
    commands.remove_resource::<LoadingTextures>();
    let Some((albedo, pack, means)) = built else {
        return;
    };
    commands.insert_resource(HomeTextures {
        albedo: images.add(albedo),
        pack: images.add(pack),
        means,
    });
}

/// Binds [`HomeTextures`] onto every [`HullMaterial`] that does not yet carry them.
pub(super) fn bind(
    textures: Res<HomeTextures>,
    mut materials: ResMut<Assets<HullMaterial>>,
    mut stale: Local<Vec<AssetId<HullMaterial>>>,
) {
    stale.extend(
        materials
            .iter()
            .filter(|(_, mat)| mat.extension.albedo.as_ref() != Some(&textures.albedo))
            .map(|(id, _)| id),
    );
    let layers = HullLayers {
        means: textures.means,
        live: Vec4::X,
    };
    for id in stale.drain(..) {
        if let Some(mut mat) = materials.get_mut(id) {
            mat.extension.albedo = Some(textures.albedo.clone());
            mat.extension.pack = Some(textures.pack.clone());
            mat.extension.layers = layers;
        }
    }
}

/// Starts asynchronous loading of home base textures when a renderer is present and binds them once ready.
pub(super) fn plugin(app: &mut App) {
    if !app.world().contains_resource::<Assets<Shader>>() {
        return;
    }
    let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
    let task = pool.spawn(async {
        let dir = resolve_dir()?;
        let (albedo, means) = build_array(&dir, "albedo", true)?;
        let (pack, _) = build_array(&dir, "pack", false)?;
        Some((albedo, pack, means))
    });
    app.insert_resource(LoadingTextures(task))
        .add_systems(Update, poll.run_if(resource_exists::<LoadingTextures>))
        .add_systems(
            PostUpdate,
            bind.run_if(
                resource_exists::<HomeTextures>
                    .and_then(resource_exists::<Assets<HullMaterial>>)
                    .and_then(
                        resource_added::<HomeTextures>
                            .or_else(on_message::<AssetEvent<HullMaterial>>),
                    ),
            )
            .before(AssetEventSystems),
        );
}
