//! Links every WESL shader of the game with Bevy's own resolver and with the shader libraries of Bevy, as
//! the pipeline cache does in play, so an import that does not resolve, a malformed `@if` or a shader that
//! does not parse fails here and not on a screen. No GPU is needed: the cache is given no device.

use std::path::Path;
use std::time::Duration;

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::settings::WgpuSettings;
use bevy::shader::{Shader, ShaderCache, ShaderCacheError, ShaderCacheSource, ShaderDefVal};
use bevy::ui_render::UiMaterialPlugin;
use bevy::window::ExitCondition;

/// A UI material of no use: its plugin loads the library UI material shaders import, as the backdrop
/// blur's does in the game.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Plain {}

impl UiMaterial for Plain {}

/// The defs every mesh material pipeline of Bevy gives its shaders, see `bevy_pbr::material`, and the fog
/// of the view, which the game camera always carries.
fn base() -> Vec<ShaderDefVal> {
    vec![
        ShaderDefVal::UInt("MATERIAL_BIND_GROUP".into(), 3),
        ShaderDefVal::Int("SCREEN_SPACE_SPECULAR_TRANSMISSION_BLUR_TAPS".into(), 4),
        "VERTEX_POSITIONS".into(),
        "VERTEX_NORMALS".into(),
        "DISTANCE_FOG".into(),
    ]
}

/// Shaders a view without fog draws, as the water mirror and the zoo of the probe draw the hides of
/// the animals: they link without the fog of the view too.
const UNFOGGED: [&str; 1] = ["fauna/cover/hide.wesl"];

/// The sets of defs the shader `name` is linked with: the base, the layouts of a terrain mesh as the
/// ground material sees them, plain, turfed and morphing, the layouts of a stone, merged with the props or
/// a mineral node, and the prepass, and the base without fog for
/// the shaders a view without fog draws.
fn sets(name: &str) -> Vec<Vec<ShaderDefVal>> {
    let with = |more: &[&'static str]| {
        let mut defs = base();
        defs.extend(more.iter().map(|def| ShaderDefVal::from(*def)));
        defs
    };
    let plain = ["VERTEX_COLORS", "GROUND_STRATA", "GROUND_SHELTER"];
    let fog = ShaderDefVal::from("DISTANCE_FOG");
    let clear: Vec<ShaderDefVal> = base().into_iter().filter(|def| *def != fog).collect();
    let unfogged = UNFOGGED.contains(&name).then_some(clear);
    let mut sets = vec![
        base(),
        with(&plain),
        with(&[&plain[..], &["VERTEX_UVS_A", "VERTEX_UVS_B"]].concat()),
        with(&[&plain[..], &["GROUND_PARENT"]].concat()),
        with(&["VERTEX_UVS_A", "GROUND_STONE"]),
        with(&["VERTEX_UVS_A", "VERTEX_COLORS", "GROUND_STONE"]),
        with(&[
            "PREPASS_PIPELINE",
            "DEPTH_PREPASS",
            "NORMAL_PREPASS_OR_DEFERRED_PREPASS",
            "VERTEX_COLORS",
            "GROUND_PARENT",
        ]),
    ];
    sets.extend(unfogged);
    sets
}

/// Returns an app with the plugins of Bevy and no renderer, finished as [`App::run`] finishes it, since
/// some plugins load a shader library only then, once every shader library they load is in
/// [`Assets<Shader>`].
fn app() -> App {
    let render = RenderPlugin {
        render_creation: WgpuSettings {
            backends: None,
            ..default()
        }
        .into(),
        ..default()
    };
    let window = WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..default()
    };
    let plugins = DefaultPlugins.set(render).set(window);
    let mut app = App::new();
    app.add_plugins(
        plugins
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .disable::<bevy::audio::AudioPlugin>(),
    );
    app.add_plugins(UiMaterialPlugin::<Plain>::default());
    app.finish();
    app.cleanup();
    settle(&mut app);
    app
}

/// Updates `app` until the count of [`Assets<Shader>`] has held above zero for 50 updates 2 ms apart, the
/// loads running on other threads, or 5000 updates have passed.
fn settle(app: &mut App) {
    let (mut count, mut still) = (0, 0);
    for _ in 0..5000 {
        app.update();
        let now = app.world().resource::<Assets<Shader>>().len();
        still = if now == count && now > 0 {
            still + 1
        } else {
            0
        };
        count = now;
        if still == 50 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A shader of the game with an entry point: its handle and its path under `src`.
type Entry = (Handle<Shader>, String);

/// Adds every `.wesl` file under `dir` to `shaders` at the embedded path the game loads it from, and those
/// with an entry point to `found`.
fn add_game(shaders: &mut Assets<Shader>, dir: &Path, found: &mut Vec<Entry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            add_game(shaders, &path, found);
            continue;
        }
        let Ok(source) = std::fs::read_to_string(&path) else {
            continue;
        };
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let Some(name) = path.strip_prefix(&src).ok().and_then(Path::to_str) else {
            continue;
        };
        if path.extension().is_some_and(|ext| ext == "wesl") {
            let path = format!("embedded://abstractions/{name}");
            let entry = ["@vertex", "@fragment", "@compute"]
                .iter()
                .any(|stage| source.contains(stage));
            let handle = shaders.add(Shader::from_wesl(source, path));
            found.extend(entry.then(|| (handle, name.to_string())));
        }
    }
}

/// Every WESL shader of the game with an entry point links, with each set of defs, against the shader
/// libraries of Bevy and of the game.
#[test]
fn every_shader_links() {
    let mut app = app();
    let mut entries = Vec::new();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    add_game(
        &mut app.world_mut().resource_mut::<Assets<Shader>>(),
        &src,
        &mut entries,
    );
    let mut cache = ShaderCache::<String, ()>::new((), |_, source, _| match source {
        ShaderCacheSource::Wgsl(wgsl) => Ok(wgsl),
        ShaderCacheSource::SpirV(_) => Err(ShaderCacheError::CreateShaderModule("spir-v".into())),
    });
    for (id, shader) in app.world().resource::<Assets<Shader>>().iter() {
        cache.set_shader(id, shader.clone());
    }
    assert!(entries.len() > 10, "found {} shaders", entries.len());
    let mut failed = Vec::new();
    for (handle, name) in &entries {
        for defs in sets(name) {
            if let Err(error) = cache.get(0, handle.id(), &defs) {
                failed.push(format!("{name} with {defs:?}: {error}"));
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} failed:\n{}",
        failed.len(),
        failed.join("\n\n")
    );
}

/// Adds to `found` the path under `src` of every `.wesl` file under `dir` that imports `module`.
fn importers(dir: &Path, module: &str, found: &mut Vec<String>) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for path in std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
    {
        if path.is_dir() {
            importers(&path, module, found);
        } else if path.extension().is_some_and(|ext| ext == "wesl")
            && std::fs::read_to_string(&path).is_ok_and(|source| source.contains(module))
            && let Some(name) = path.strip_prefix(&src).ok().and_then(Path::to_str)
        {
            found.push(name.to_string());
        }
    }
}

/// The shared module of small helpers reaches every shader that used to hold its own copy, so
/// [`every_shader_links`] links each of them, and every entry point among them, through it.
#[test]
fn the_common_module_reaches_its_importers() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert!(src.join("render/common.wesl").is_file());
    let mut found = Vec::new();
    importers(&src, "package::render::common::", &mut found);
    for wanted in [
        "render/daylight.wesl",
        "render/cloud_field.wesl",
        "render/season.wesl",
        "render/sky.wesl",
        "render/starfield.wesl",
        "render/rings.wesl",
        "render/bodies.wesl",
        "render/murk/murk.wesl",
        "world/sea/water.wesl",
    ] {
        assert!(
            found.iter().any(|name| name == wanted),
            "{wanted} in {found:?}"
        );
    }
}
