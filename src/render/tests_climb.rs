//! Tests of what drew black tiles and green flashes while climbing in 0.18.0.
//!
//! Metal and Vulkan give NaN for the power of a negative number, and one NaN pixel in the HDR image is
//! spread by bloom into black squares and turns the tone mapping a wrong colour. And Bevy 0.20 never
//! picks a pipeline for a newly shown mesh whose upload a per-frame byte cap put off to a later frame:
//! it skips it without queueing it again, so a streamed node stayed undrawn until its mesh changed.

use std::fs;
use std::path::Path;

use bevy::asset::uuid::Uuid;
use bevy::prelude::*;

use super::fresh::Fresh;
use super::tune::FRESH_FRAMES;

/// Returns every shader file under `dir`, with its text.
fn shaders(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir)
        .expect("the source folder reads")
        .flatten()
    {
        let path = entry.path();
        let shader = matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("wesl" | "wgsl")
        );
        if path.is_dir() {
            shaders(&path, found);
        } else if shader {
            let text = fs::read_to_string(&path).expect("a shader reads");
            found.push((path.display().to_string(), text));
        }
    }
}

/// Returns the names `x` of every `pow(1.0 - x, ...)` in `text`.
fn complements(text: &str) -> Vec<&str> {
    text.split("pow(1.0 - ")
        .skip(1)
        .filter_map(|rest| rest.split(',').next())
        .collect()
}

/// Returns whether `text` binds `name` to a value held in 0 to 1.
fn held(text: &str, name: &str) -> bool {
    ["saturate(", "clamp("].iter().any(|bound| {
        text.contains(&format!("let {name} = {bound}"))
            || text.contains(&format!("var {name} = {bound}"))
    })
}

/// Every `pow(1.0 - x, ...)` of every shader reads an `x` held in 0 to 1, so rounding past one at a
/// mesh tip or a view straight down never raises a negative number to a power.
#[test]
fn no_shader_raises_a_negative_to_a_power() {
    let mut found = Vec::new();
    shaders(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    let loose: Vec<String> = found
        .iter()
        .flat_map(|(path, text)| {
            complements(text)
                .into_iter()
                .filter(|name| !held(text, name))
                .map(move |name| format!("{path}: pow(1.0 - {name}, ...)"))
        })
        .collect();
    assert!(!found.is_empty());
    assert!(loose.is_empty(), "{}", loose.join("\n"));
}

/// Returns the tick a fresh mesh was last marked changed at after each of `frames` updates of `app`.
fn touched(app: &mut App, mesh: Entity, frames: u8) -> Vec<u32> {
    (0..frames)
        .map(|_| {
            app.update();
            let mesh = app.world().entity(mesh).get_ref::<Mesh3d>();
            mesh.map_or(0, |m| m.last_changed().get())
        })
        .collect()
}

/// A new mesh is marked changed on each of its first [`FRESH_FRAMES`] frames, so a mesh whose upload
/// the byte cap put off is specialised once it is uploaded, and left alone after them.
#[test]
fn a_new_mesh_is_touched_until_an_upload_put_off_is_done() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, super::fresh::plugin));
    let mesh = app.world_mut().spawn(Mesh3d(Handle::default())).id();
    let ticks = touched(&mut app, mesh, FRESH_FRAMES);
    assert!(ticks.windows(2).all(|pair| pair[1] > pair[0]), "{ticks:?}");
    assert!(app.world().get::<Fresh>(mesh).is_none());
    let after = touched(&mut app, mesh, 2);
    assert_eq!(after[0], after[1]);
}

/// A mesh given a new `Mesh3d` in place of its last, as a chunk changing its level of detail, is
/// marked fresh again.
#[test]
fn a_mesh_swapped_in_place_is_fresh_again() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, super::fresh::plugin));
    let mesh = app.world_mut().spawn(Mesh3d(Handle::default())).id();
    touched(&mut app, mesh, FRESH_FRAMES + 1);
    assert!(app.world().get::<Fresh>(mesh).is_none());
    app.world_mut()
        .entity_mut(mesh)
        .insert(Mesh3d(Handle::default()));
    app.world_mut().flush();
    let left = app.world().get::<Fresh>(mesh).map(|fresh| fresh.0);
    assert_eq!(left, Some(FRESH_FRAMES));
}

/// A still mesh whose asset is edited in place is marked changed in that frame, so Bevy reads the new
/// place of its vertices instead of drawing stray triangles from the old one, and a mesh holding
/// another asset is left alone.
#[test]
fn an_edited_mesh_asset_marks_its_mesh_changed() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, super::fresh::plugin));
    let handle = Handle::<Mesh>::default();
    let id = handle.id();
    let edited = app.world_mut().spawn(Mesh3d(handle)).id();
    let other = Handle::<Mesh>::from(Uuid::from_u128(1));
    let other = app.world_mut().spawn(Mesh3d(other)).id();
    let before = touched(&mut app, edited, FRESH_FRAMES + 1)[usize::from(FRESH_FRAMES)];
    let still = touched(&mut app, other, 1)[0];
    app.world_mut()
        .write_message(AssetEvent::<Mesh>::Modified { id });
    let after = touched(&mut app, edited, 1)[0];
    assert!(after > before, "{before} then {after}");
    assert_eq!(touched(&mut app, other, 1)[0], still);
}
