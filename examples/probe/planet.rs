//! The stages of the seamless planet: a descent from two radii to a standing eye, with a pair of
//! consecutive frames at each step so a pop of the ground shows as a difference the motion does not
//! explain, and the watch: with `PROBE_WATCH` set, one `WATCH` line a frame with the real time of the
//! frame, the time of the streaming chain, the meshes added and their bytes, the pipelines in the
//! render cache, and how far the morph of the terrain nodes jumped, read from their `MeshTag`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use abstractions::render::Vantage;
use avian3d::prelude::RigidBody;
use bevy::material::descriptor::PipelineDescriptor;
use bevy::mesh::MeshTag;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp};

use super::*;

/// Pipelines in the render cache, written by the render world each frame.
static PIPELINES: AtomicUsize = AtomicUsize::new(0);

/// Radii over the ground the descent starts at.
const ORBIT: f64 = 2.0;

/// Metres over the ground the descent ends at.
const STAND: f64 = 2.0;

/// Frames of the fall at the flight pace: two minutes of the game.
const FALL: u32 = 1200;

/// Frames between two frame pairs of the descent.
const PAIR_EVERY: u32 = 10;

/// Frames the ship is held at the top for the ground under it to settle.
const TOP_SETTLE: u32 = 120;

/// A morph weight closer than this to its ends counts as resting on them.
const REST: f32 = 0.02;

/// What the watch keeps between frames.
#[derive(Resource, Default)]
pub struct Watch {
    /// The morph weight of each terrain node last frame, whether it was drawn, and whether it is a
    /// detail chunk.
    last: HashMap<Entity, (f32, bool, bool)>,
    /// Meshes added since the last line and their bytes.
    added: (u32, u64),
    /// Frames watched.
    frame: u32,
}

/// What the morph of the terrain did in one frame.
#[derive(Default)]
struct Moved {
    /// Largest change of the weight of a node drawn in both frames.
    jump: f32,
    /// Nodes that appeared or vanished away from both ends of their morph.
    pops: u32,
    /// Largest distance from the nearer end of a node that appeared or vanished.
    worst: f32,
}

/// Registers the watch and the pipeline count when `PROBE_WATCH` is set.
pub fn watch_plugin(app: &mut App) {
    if std::env::var("PROBE_WATCH").is_err() {
        return;
    }
    app.init_resource::<Watch>();
    app.add_systems(Last, (added_meshes, watch_line.before(measure)).chain());
    app.sub_app_mut(RenderApp)
        .add_systems(Render, count_pipelines);
}

/// Notes the pipelines in the render cache, and writes a `PIPELINE` line with the label and the
/// sorted vertex shader defs of each one added since the last frame, so a variant first drawn in
/// play can be named and warmed.
fn count_pipelines(cache: Res<PipelineCache>, mut seen: Local<usize>) {
    for cached in cache.pipelines().skip(*seen) {
        let PipelineDescriptor::RenderPipelineDescriptor(drawn) = &cached.descriptor else {
            continue;
        };
        let mut defs: Vec<String> = drawn
            .vertex
            .shader_defs
            .iter()
            .map(|d| format!("{d:?}"))
            .collect();
        defs.sort();
        eprintln!(
            "PIPELINE {} {}",
            drawn.label.as_deref().unwrap_or("-"),
            defs.join(" ")
        );
    }
    *seen = cache.pipelines().count();
    PIPELINES.store(*seen, Ordering::Relaxed);
}

/// Counts the meshes added this frame and their bytes, read before a render-only mesh hands its
/// data to the render world.
fn added_meshes(
    mut events: MessageReader<AssetEvent<Mesh>>,
    meshes: Res<Assets<Mesh>>,
    mut watch: ResMut<Watch>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = event else {
            continue;
        };
        let Some(mesh) = meshes.get(*id) else {
            continue;
        };
        let vertices = mesh.count_vertices() as u64 * mesh.get_vertex_size();
        let indices = mesh
            .try_indices_option()
            .ok()
            .flatten()
            .map_or(0, |i| i.len() as u64 * 4);
        watch.added.0 += 1;
        watch.added.1 += vertices + indices;
    }
}

/// The terrain meshes that carry a morph: their tag, whether they are drawn, and whether they are a
/// detail chunk, the only terrain with a body.
type Tagged<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MeshTag,
        &'static InheritedVisibility,
        Has<RigidBody>,
        &'static GlobalTransform,
    ),
>;

/// Returns how the morph of the terrain nodes moved since the last frame, and keeps this frame.
fn moved(watch: &mut Watch, nodes: &Tagged, eye: Vec3) -> Moved {
    let mut out = Moved::default();
    let mut now = HashMap::with_capacity(watch.last.len());
    for (entity, tag, seen, chunk, at) in nodes {
        let weight = tag.value as f32 / 255.0;
        let drawn = seen.get();
        let km = at.translation().distance(eye) / 1000.0;
        match (watch.last.remove(&entity), drawn) {
            (Some((was, true, _)), true) => out.jump = out.jump.max((weight - was).abs()),
            (Some((was, true, _)), false) => out.edge(was, chunk, ("hid", km)),
            (Some((_, false, _)) | None, true) => out.edge(weight, chunk, ("shown", km)),
            _ => {}
        }
        now.insert(entity, (weight, drawn, chunk));
    }
    for (was, _, chunk) in watch.last.values().filter(|(_, drawn, _)| *drawn) {
        out.edge(*was, *chunk, ("untagged", 0.0));
    }
    watch.last = now;
    out
}

impl Moved {
    /// Counts a node or chunk that appeared or vanished drawn at `weight`, and names it in a `POP` line
    /// with how it went and its distance in kilometres from the camera.
    fn edge(&mut self, weight: f32, chunk: bool, (how, km): (&str, f32)) {
        let off = weight.min(1.0 - weight);
        if off > REST {
            self.pops += 1;
            self.worst = self.worst.max(off);
            eprintln!(
                "POP {} {how} {weight:.3} km {km:.1}",
                ["node", "chunk"][usize::from(chunk)]
            );
        }
    }
}

/// Writes the `WATCH` line of the frame.
fn watch_line(
    mut watch: ResMut<Watch>,
    (start, meter, tour): (Res<FrameStart>, Res<Meter>, Res<Tour>),
    vantage: Option<Res<Vantage>>,
    nodes: Tagged,
    camera: Query<&GlobalTransform, With<abstractions::render::GameCamera>>,
) {
    let ms = start.0.elapsed().as_secs_f32() * 1000.0;
    let stream: f32 = meter.costs.iter().map(|c| c.total).sum();
    let eye = camera
        .iter()
        .next()
        .map_or(Vec3::ZERO, GlobalTransform::translation);
    let moved = moved(&mut watch, &nodes, eye);
    let (count, bytes) = std::mem::take(&mut watch.added);
    watch.frame += 1;
    let name = STAGES.get(tour.stage).map_or("end", |s| s.0);
    let altitude = vantage.map_or(0.0, |v| v.altitude);
    eprintln!(
        "WATCH {name} f{} alt {altitude:.0} ms {ms:.1} stream {stream:.1} meshes {count} kb {} pipes {} \
         jump {:.3} pops {} worst {:.3}",
        watch.frame,
        bytes / 1024,
        PIPELINES.load(Ordering::Relaxed),
        moved.jump,
        moved.pops,
        moved.worst
    );
}

/// Falls the ship from [`ORBIT`] radii over the ground to [`STAND`] metres over it at an even pace
/// of the log of the height, looking down from high and to the horizon near the ground, and shoots
/// two consecutive frames every [`PAIR_EVERY`] frames. It boards by itself, as the dive does.
pub fn descent(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    let Some(frame) = seated(world, notes, frame) else {
        return card_wait(frame);
    };
    let at = player_at(world);
    let up = at.normalize();
    let radius = world.resource::<Planet>().globe.radius();
    if frame == 1 {
        world.resource_mut::<abstractions::screens::HideHud>().0 = true;
        pace(world, FLIGHT);
        let toward = landward(world, up);
        world.insert_resource(Floor(at.length() - radius, toward));
    }
    let (floor, toward) = world
        .get_resource::<Floor>()
        .map_or((0.0, up), |f| (f.0, f.1));
    let step = frame.saturating_sub(TOP_SETTLE);
    if step > FALL {
        return Act::Next;
    }
    let t = f64::from(step) / f64::from(FALL);
    let high = floor + ((ORBIT * radius).ln() * (1.0 - t) + STAND.ln() * t).exp();
    hover(world, up, high, (toward, 0.35 + 1.15 * (1.0 - t)));
    if frame >= TOP_SETTLE && step % PAIR_EVERY < 2 {
        let side = ["a", "b"][(step % PAIR_EVERY) as usize];
        eprintln!(
            "PROBE descent {:03}{side} {high:.0} m over the sea",
            step / PAIR_EVERY
        );
        shot(world, &format!("descent-{:03}{side}", step / PAIR_EVERY));
    }
    Act::Wait
}

/// Planet height of the floor of the ship at the start of the descent, in metres over the sea, and
/// the bearing it looks along.
#[derive(Resource)]
struct Floor(f64, DVec3);

/// Metres from the start the bearings are sampled at to find the land.
const LOOK_OUT: f64 = 3000.0;

/// Returns the horizontal bearing from the point over unit direction `up` toward the highest ground
/// [`LOOK_OUT`] metres away, of 16 bearings: the base stands on a shore, and a stage that looks at the
/// sea shows no terrain.
pub fn landward(world: &World, up: DVec3) -> DVec3 {
    let globe = &world.resource::<Planet>().globe;
    let east = up.cross(DVec3::Y).normalize_or(DVec3::X);
    let north = up.cross(east);
    let bearing = |k: u32| {
        let turn = f64::from(k) * std::f64::consts::TAU / 16.0;
        east * turn.cos() + north * turn.sin()
    };
    let height = |k: u32| globe.height((up * globe.radius() + bearing(k) * LOOK_OUT).normalize());
    let best = (0..16).max_by(|a, b| height(*a).total_cmp(&height(*b)));
    bearing(best.unwrap_or(0))
}
