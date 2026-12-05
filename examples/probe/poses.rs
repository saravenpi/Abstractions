//! The poses: every body of the zoo makes each move it can, side by side in a row, frozen at the
//! counter-move, the peak of the wind-up, contact, the overshoot and the settle, on flat ground and on
//! a 25 degree slope rising ahead of it. It does not tour the game.
//!
//! Selected with `PROBE_STAGES=poses`. The seed is `SMOKE_SEED`, default the zoo's. `POSES_MOST` caps
//! the species shown (default 8, spread from the smallest to the largest). With `SMOKE_DIR` set it
//! saves `poses-<species>-<ground>-<phase>.png` there for every species, ground and phase, then exits.
//!
//! Look for: the head dipping or the weight going forward before the wind-up loads, the tail and the
//! neck trailing the body and swinging past at the overshoot, a spin turned part way at contact with
//! the tail behind, a rear standing on its hind legs with one forefoot down, a slam flat on the
//! ground, and no part in the ground on the slope.

use std::path::PathBuf;
use std::time::Duration;

use abstractions::fauna::mesh::{Covers, fine_mesh};
use abstractions::fauna::motion::{Detail, Drive, Motion};
use abstractions::fauna::{Attacking, Broken, Move, moved};
use abstractions::life::body::Body;
use abstractions::life::body::fine::wear;
use abstractions::life::{self, Guild, Species};
use abstractions::universe::Universe;
use bevy::light::GlobalAmbientLight;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;

use super::zoo::DEFAULT_SEED;

/// The parts of the posed copies: where each is, and whether it is shown.
type Parts<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (With<PosePart>, Without<Camera3d>),
>;

/// Seconds per frame of the motion.
const DT: f32 = 1.0 / 60.0;

/// Rise of the slope per metre: 25 degrees.
const SLOPE: f32 = 0.466_307_66;

/// Metres between the flat ground and the slope, along x.
const APART: f32 = 400.0;

/// Metres between two species, along x.
const ROWS: f32 = 40.0;

/// The phases a move is frozen at.
const PHASES: [&str; 5] = ["counter", "peak", "contact", "overshoot", "settle"];

/// The grounds: flat and the slope.
const GROUNDS: [&str; 2] = ["flat", "slope"];

/// Frames a shot waits for the parts to be drawn before it is taken, and after.
const WAIT: (u32, u32) = (20, 30);

/// One body making one move on one ground.
struct Actor {
    /// Index of its species.
    species: usize,
    /// Its move.
    mv: Move,
    /// 0 on flat ground, 1 on the slope.
    ground: usize,
    /// Where it stands.
    at: Vec3,
    /// One entity per part, none for a part with no mesh.
    parts: Vec<Option<Entity>>,
}

/// The poses and where the shots are.
#[derive(Resource)]
struct Poses {
    /// The species shown.
    species: Vec<Species>,
    /// Gravity of the home planet.
    gravity: f32,
    /// Every copy.
    copies: Vec<Actor>,
    /// The shot under way: species, ground and phase in one count.
    shot: usize,
    /// Frames since it began.
    frame: u32,
    /// Folder for the shots.
    dir: Option<PathBuf>,
}

/// Marks a part of a copy.
#[derive(Component)]
struct PosePart;

/// Returns the height of ground `ground` under `p`.
fn height(ground: usize, p: Vec2) -> f32 {
    if ground == 0 { 0.0 } else { -SLOPE * p.y }
}

/// Returns up to `most` animal species of the home planet of `seed`, from the smallest to the
/// largest, and the gravity there.
fn chosen(seed: u64, most: usize) -> (Vec<Species>, f32) {
    let universe = Universe::new(seed);
    let id = universe.home();
    let planet = universe.planet(id);
    let star = universe.system(id.star).star;
    let gravity = life::World::of(&planet, &star).gravity;
    let mut all: Vec<Species> = life::of(&planet, &star)
        .map(|l| {
            l.species
                .into_iter()
                .filter(|s| s.role.guild != Guild::Producer && !s.body.parts.is_empty())
                .collect()
        })
        .unwrap_or_default();
    all.sort_by(|a, b| a.body.length.total_cmp(&b.body.length));
    let step = (all.len() as f32 / most.max(1) as f32).max(1.0);
    let picked = (0..most)
        .map(|i| (i as f32 * step) as usize)
        .filter(|&i| i < all.len());
    let mut seen = Vec::new();
    for i in picked {
        if !seen.contains(&i) {
            seen.push(i);
        }
    }
    (seen.into_iter().map(|i| all[i].clone()).collect(), gravity)
}

/// Returns the copies of `species`: each move each can make, in a row along -z, on both grounds.
fn copies(species: &[Species]) -> Vec<Actor> {
    let mut out = Vec::new();
    for (i, s) in species.iter().enumerate() {
        let moves = Move::CODES
            .into_iter()
            .filter(|mv| mv.can(s, Broken::default()));
        let gap = 3.0 * s.body.length.max(0.5);
        for (j, mv) in moves.enumerate() {
            for ground in 0..GROUNDS.len() {
                let x = i as f32 * ROWS + ground as f32 * APART;
                let z = -(j as f32) * gap;
                let at = Vec3::new(x, height(ground, Vec2::new(x, z)), z);
                out.push(Actor {
                    species: i,
                    mv,
                    ground,
                    at,
                    parts: Vec::new(),
                });
            }
        }
    }
    out
}

/// Opens the poses of `SMOKE_SEED`.
pub fn run() -> AppExit {
    let seed = std::env::var("SMOKE_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_SEED);
    let most = std::env::var("POSES_MOST")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8);
    let dir = std::env::var("SMOKE_DIR").ok().map(PathBuf::from);
    if let Some(d) = &dir
        && let Err(e) = std::fs::create_dir_all(d)
    {
        eprintln!("cannot make {}: {e}", d.display());
        return AppExit::error();
    }
    let (species, gravity) = chosen(seed, most);
    let copies = copies(&species);
    println!(
        "poses of seed {seed}: {} species, {} copies",
        species.len(),
        copies.len()
    );
    let poses = Poses {
        species,
        gravity,
        copies,
        shot: 0,
        frame: 0,
        dir,
    };
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(poses)
        .insert_resource(ClearColor(Color::srgb(0.62, 0.72, 0.82)))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            DT,
        )))
        .add_systems(Startup, setup)
        .add_systems(Update, shoot)
        .run()
}

/// Spawns both grounds, the light, the camera and one entity per drawn part of every copy.
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut materials, mut images): (ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>),
    mut poses: ResMut<Poses>,
) {
    let soil = materials.add(Color::srgb(0.35, 0.4, 0.33));
    let plane = meshes.add(Plane3d::default().mesh().size(380.0, 2000.0));
    commands.spawn((
        Mesh3d(plane.clone()),
        MeshMaterial3d(soil.clone()),
        Transform::from_xyz(160.0, 0.0, -900.0),
    ));
    let middle = Vec3::new(APART + 160.0, height(1, Vec2::new(0.0, -900.0)), -900.0);
    commands.spawn((
        Mesh3d(plane),
        MeshMaterial3d(soil),
        Transform::from_translation(middle).with_rotation(Quat::from_rotation_x(SLOPE.atan())),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-4.0, 10.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight {
        brightness: 400.0,
        ..default()
    });
    commands.spawn((Camera3d::default(), Transform::default()));
    let mut covers = Covers::default();
    let poses = &mut *poses;
    for copy in &mut poses.copies {
        let s = &poses.species[copy.species];
        copy.parts = (0..s.body.parts.len())
            .map(|part| {
                let mesh = meshes.add(fine_mesh(s, part)?);
                let skin = covers.paint(wear(s, part)?, (&mut *images, &mut *materials));
                Some(
                    commands
                        .spawn((
                            Mesh3d(mesh),
                            MeshMaterial3d(skin),
                            PosePart,
                            Visibility::Hidden,
                        ))
                        .id(),
                )
            })
            .collect();
    }
}

/// Returns the seconds into `a` of each phase: early in the counter-move, the end of the wind-up and
/// its hold, contact, the peak of the overshoot, and well into the settle.
fn times(a: &Attacking) -> [f32; 5] {
    let peak = a.wind + a.hold;
    let contact = peak + a.active;
    [
        0.15 * a.wind,
        peak - DT,
        contact,
        contact + 0.07,
        contact + 0.6 * a.recover,
    ]
}

/// Returns the pose of `body` standing at `at` on `ground`, `t` seconds into `mv`, after standing at
/// ease for a second and a half: every part's transform.
fn frozen(
    body: &Body,
    (mv, t): (Move, f32),
    (at, ground): (Vec3, usize),
    gravity: f32,
) -> Vec<Transform> {
    let mut m = Motion::new(body, at, Vec3::NEG_Z, 5);
    let drive = Drive {
        velocity: Vec3::ZERO,
        look: Some(at + Vec3::new(0.0, body.height, -2.0 - 3.0 * body.length)),
        gravity,
        excite: 1.0,
        detail: Detail::Full,
    };
    let floor = |p: Vec2| height(ground, p);
    for _ in 0..90 {
        m.step(body, &drive, &floor, DT);
    }
    let attack = Attacking::of(mv, (body.length, false), (gravity, 1.0));
    let mut now = 0.0;
    while now <= t {
        m.brace = moved(&Attacking { t: now, ..attack }, body.length);
        m.step(body, &drive, &floor, DT);
        now += DT;
    }
    m.pose(body)
        .into_iter()
        .map(|(translation, rotation, scale)| Transform {
            translation,
            rotation,
            scale,
        })
        .collect()
}

/// Poses the copies of the shot under way, shows only them, frames them, saves the shot, and goes on
/// to the next, then exits.
fn shoot(
    mut commands: Commands,
    mut poses: ResMut<Poses>,
    mut parts: Parts,
    mut camera: Query<&mut Transform, (With<Camera3d>, Without<PosePart>)>,
    mut exit: MessageWriter<AppExit>,
) {
    let per = GROUNDS.len() * PHASES.len();
    let (species, rest) = (poses.shot / per, poses.shot % per);
    let (ground, phase) = (rest / PHASES.len(), rest % PHASES.len());
    if species >= poses.species.len() {
        exit.write(AppExit::Success);
        return;
    }
    poses.frame += 1;
    if poses.frame == 1 {
        let gravity = poses.gravity;
        let mut sum = Vec3::ZERO;
        let mut count = 0.0;
        for copy in &poses.copies {
            let shown = copy.species == species && copy.ground == ground;
            let body = &poses.species[copy.species].body;
            let pose = shown.then(|| {
                let t = times(&Attacking::of(
                    copy.mv,
                    (body.length, false),
                    (gravity, 1.0),
                ))[phase];
                frozen(body, (copy.mv, t), (copy.at, copy.ground), gravity)
            });
            if shown {
                sum += copy.at;
                count += 1.0;
            }
            for (i, entity) in copy.parts.iter().enumerate() {
                let Some(Ok((mut transform, mut seen))) = entity.map(|e| parts.get_mut(e)) else {
                    continue;
                };
                *seen = if shown {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if let Some(t) = pose.as_ref().and_then(|p| p.get(i)) {
                    *transform = *t;
                }
            }
        }
        let size = poses.species[species].body.length.max(0.5);
        let middle = sum / f32::max(count, 1.0) + Vec3::Y * 0.5 * size;
        let reach = (1.5 * count * size + 3.0 * size).max(4.0);
        for mut t in &mut camera {
            *t = Transform::from_translation(middle + Vec3::new(1.6 * reach, 0.6 * size, 0.0))
                .looking_at(middle, Vec3::Y);
        }
    }
    if poses.frame == WAIT.0
        && let Some(dir) = &poses.dir
    {
        let name = poses.species[species].name.replace(' ', "_");
        let path = dir.join(format!(
            "poses-{name}-{}-{}.png",
            GROUNDS[ground], PHASES[phase]
        ));
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if poses.frame >= WAIT.1 {
        poses.frame = 0;
        poses.shot += 1;
    }
}
