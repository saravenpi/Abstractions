//! A cave and its minerals: the nearest cave to the robot is found through the cave planner, the robot
//! stands at its mouth until it streams in, then walks it: the mouth from outside, the tunnel, the
//! chamber, a crystal node from two sides, an ore node, a pick blow at the cave wall, which no dig
//! opens, and the cave at night from inside, from its mouth and from the ground over its chamber.
//! Shots `c01` to `c08`, with `PROBE play cave` lines on the caves around, the nodes by mineral and the
//! distances. `PROBE_CAVE=<n>` walks the cave after the `n` nearest ones instead of the nearest.

use std::collections::BTreeMap;

use abstractions::craft::Held;
use abstractions::craft::matter::Mineral;
use abstractions::ui::Toast;
use abstractions::world::Terrain;
use abstractions::world::caves::props::crystal;
use abstractions::world::caves::{CaveMineralNode, CavePlan, CaveRock, Cavern, caves_near};
use avian3d::prelude::{SpatialQuery, SpatialQueryFilter};

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "cave";

/// Metres around the robot the caves are looked for in, tried in turn.
const REACH: [f32; 4] = [400.0, 800.0, 1600.0, 3200.0];

/// Frames a pose is held before its shot: the meshes of the place stream in and the camera settles.
const SETTLE: u32 = 90;

/// Frames the night is held before its first shot: the exposure opens slowly.
const DUSK: u32 = 480;

/// Metres from the feet of the robot to its eyes.
const EYES: f64 = 1.6;

/// One mineral node of the cave, in the frame of the cave.
#[derive(Clone, Copy)]
struct Node {
    /// Its entity.
    entity: Entity,
    /// The middle of it.
    mid: Vec3,
    /// The unit way it grows, out of the wall.
    grow: Vec3,
    /// What it yields.
    mineral: Mineral,
}

/// The cave the stage walks, fixed on its first frame, and what it found there once streamed in.
#[derive(Resource, Clone)]
struct Walk {
    /// Its plan.
    plan: CavePlan,
    /// The universe time the stage began at, which it goes back to.
    day: f64,
    /// The crystal node it looks at.
    crystal: Option<Node>,
    /// The ore node it looks at.
    ore: Option<Node>,
}

/// Returns the plan of the cave the stage walks: of the caves within the first reach that holds one,
/// the nearest to the robot, or the one after `PROBE_CAVE` nearer ones. Logs every cave of that reach.
fn find(world: &mut World) -> Option<CavePlan> {
    let me = robot(world);
    let terrain = world.resource::<Terrain>().clone();
    let chart = terrain.locate(me);
    let skip: usize = std::env::var("PROBE_CAVE")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let far = |plan: &CavePlan| {
        let mouth = terrain.embed(plan.entry_xz.x, plan.entry_y, plan.entry_xz.y);
        mouth.distance(me)
    };
    for reach in REACH {
        let mut plans = caves_near(&terrain, Vec2::new(chart.x, chart.z), reach);
        plans.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for (k, plan) in plans.iter().enumerate() {
            let (kind, biome, mouth) = (plan.kind, plan.biome, plan.mouth);
            let facts = format!(
                "cave {k} within {reach} m: {:.0} m away, {kind:?}, {biome:?}, mouth {mouth:?}, {} rings, {} alcoves",
                far(plan),
                plan.main_spine.len(),
                plan.alcoves.len(),
            );
            say(STAGE, &facts);
        }
        if let Some(plan) = plans.into_iter().nth(skip) {
            return Some(plan);
        }
    }
    None
}

/// Returns the pose of the root of the cave of `plan` in the render frame, once it is streamed in.
fn root(world: &mut World, plan: &CavePlan) -> Option<GlobalTransform> {
    let mut caves = world.query::<(&Cavern, &GlobalTransform)>();
    let found = caves.iter(world).find(|(cave, _)| cave.0.id == plan.id);
    found.map(|(_, pose)| *pose)
}

/// Returns the planet position of place `local` of the cave of `plan`, by the pose of its root, or by
/// the frame of the planner at its entrance while it is not streamed in.
fn out(world: &mut World, plan: &CavePlan, local: Vec3) -> DVec3 {
    let anchor = *world.resource::<Anchor>();
    match root(world, plan) {
        Some(pose) => anchor.to_frame(pose.transform_point(local)),
        None => {
            let terrain = world.resource::<Terrain>();
            terrain.embed(plan.entry_xz.x, local.y, plan.entry_xz.y)
        }
    }
}

/// Returns the metres a ray from planet position `from` along `way` runs before it meets a solid
/// thing, within `reach`, and that thing: the robot and `skip` are not met.
fn ray(
    world: &mut World,
    (from, way): (DVec3, DVec3),
    reach: f32,
    skip: Option<Entity>,
) -> Option<(f32, Entity)> {
    let anchor = *world.resource::<Anchor>();
    let start = anchor.to_render(from);
    let dir = Dir3::new(anchor.to_render(from + way) - start).ok()?;
    let mut bodies = world.query_filtered::<Entity, With<Player>>();
    let mut left: Vec<Entity> = bodies.iter(world).collect();
    left.extend(skip);
    let found = world.run_system_once(move |space: SpatialQuery| {
        let filter = SpatialQueryFilter::default().with_excluded_entities(left.clone());
        space
            .cast_ray(start, dir, reach, true, &filter)
            .map(|hit| (hit.distance, hit.entity))
    });
    found.ok().flatten()
}

/// Returns the floor of the cave under planet position `at`, or `at` where no floor lies within 12 m.
fn floor(world: &mut World, at: DVec3) -> DVec3 {
    let up = at.normalize();
    match ray(world, (at, -up), 12.0, None) {
        Some((fall, _)) => at - up * f64::from(fall),
        None => at,
    }
}

/// Stands the robot at planet position `feet` with its eyes on planet position `at`.
fn gaze(world: &mut World, feet: DVec3, at: DVec3) {
    let up = feet.normalize();
    let line = (at - (feet + up * EYES)).normalize_or(up);
    stand(world, feet, at, line.dot(up).asin() as f32);
    let far = (at - feet).length();
    say(STAGE, &format!("stands {far:.1} m from what it looks at"));
}

/// Returns the mineral nodes of the cave of `plan`, in its frame.
fn nodes(world: &mut World, plan: &CavePlan) -> Vec<Node> {
    let Some(pose) = root(world, plan) else {
        return Vec::new();
    };
    let back = pose.affine().inverse();
    let mut found = world.query::<(Entity, &CaveMineralNode, &GlobalTransform, &ChildOf)>();
    let mut caves = world.query::<&Cavern>();
    let all: Vec<_> = found
        .iter(world)
        .map(|(entity, node, at, of)| (entity, *node, *at, of.parent()))
        .collect();
    let mine = all.into_iter().filter(|(.., parent)| {
        caves
            .get(world, *parent)
            .is_ok_and(|cave| cave.0.id == plan.id)
    });
    mine.filter_map(|(entity, node, at, _)| {
        let grow = back
            .transform_vector3(at.up().as_vec3())
            .normalize_or(Vec3::Y);
        let foot = back.transform_point3(at.translation());
        Some(Node {
            entity,
            mid: foot + grow * 0.5 * node.rock.scale,
            grow,
            mineral: node.rock.stone?,
        })
    })
    .collect()
}

/// Returns the node of `nodes`, glowing crystals when `clear` and dull ores when not, that is best to
/// look at: growing sideways out of a wall, and near the chamber of `plan`, an ore of a metal before a
/// common stone.
fn best(nodes: &[Node], plan: &CavePlan, clear: bool) -> Option<Node> {
    let common = |m: Mineral| matches!(m, Mineral::Basalt | Mineral::Flint | Mineral::Obsidian);
    let score = |node: &Node| {
        let dull = if common(node.mineral) { 200.0 } else { 0.0 };
        node.mid.distance(plan.chamber_center) + 12.0 * node.grow.y.abs() + dull
    };
    let kind = nodes.iter().filter(|node| crystal(node.mineral) == clear);
    kind.min_by(|a, b| score(a).total_cmp(&score(b))).copied()
}

/// Logs the nodes of the cave by mineral, and the two the stage looks at.
fn census(nodes: &[Node], walk: &Walk) {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for node in nodes {
        let glow = if crystal(node.mineral) {
            "crystal"
        } else {
            "ore"
        };
        *count
            .entry(format!("{:?} ({glow})", node.mineral))
            .or_insert(0) += 1;
    }
    say(STAGE, &format!("{} mineral nodes: {count:?}", nodes.len()));
    for (what, node) in [("crystal", walk.crystal), ("ore", walk.ore)] {
        let facts = node.map(|n| {
            let far = n.mid.distance(walk.plan.chamber_center);
            format!(
                "{:?}, {far:.1} m from the chamber centre, grows {:.2?}",
                n.mineral, n.grow
            )
        });
        say(STAGE, &format!("the {what} looked at: {facts:?}"));
    }
}

/// Returns the node of the main spine of `plan` nearest its chamber centre.
fn heart(plan: &CavePlan) -> usize {
    let far = |k: &usize| plan.main_spine[*k].pos.distance(plan.chamber_center);
    let all = 0..plan.main_spine.len();
    all.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0)
}

/// Returns the unit way along the floor, in the frame of the cave, from `node` to the open middle of
/// the cave of `plan`: the way it grows, bent toward the nearest ring centre.
fn open(plan: &CavePlan, node: &Node) -> Vec3 {
    let alcoves = plan.alcoves.iter().flat_map(|a| a.spine.iter());
    let rings = plan.main_spine.iter().chain(alcoves);
    let near = rings
        .map(|ring| ring.pos)
        .min_by(|a, b| a.distance(node.mid).total_cmp(&b.distance(node.mid)))
        .unwrap_or(plan.chamber_center);
    let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
    let way = flat(node.grow) + flat(near - node.mid).normalize_or_zero() * 0.6;
    way.normalize_or(Vec3::X)
}

/// Stands the robot on the floor of the cave `want` metres from `node`, the way `turn` radians around
/// from its open side, short of any wall between, looking at it.
fn face(world: &mut World, walk: &Walk, node: Node, (want, turn): (f32, f32)) {
    let way = Quat::from_rotation_y(turn) * open(&walk.plan, &node);
    let mid = out(world, &walk.plan, node.mid);
    let aim = out(world, &walk.plan, node.mid + way) - mid;
    let free = ray(world, (mid, aim), want + 0.7, Some(node.entity));
    let far = free.map_or(want, |(hit, _)| (hit - 0.7).clamp(1.2, want));
    let feet = floor(world, mid + aim * f64::from(far));
    gaze(world, feet, mid);
}

/// Stands the robot on the floor under ring `from` of the main tunnel of the cave, looking at place
/// `at` of its frame.
fn inside(world: &mut World, plan: &CavePlan, from: usize, at: Vec3) {
    let ring = plan.main_spine[from.min(plan.main_spine.len() - 1)].pos;
    let under = out(world, plan, ring);
    let feet = floor(world, under);
    let at = out(world, plan, at);
    gaze(world, feet, at);
}

/// Stands the robot outside the mouth of the cave, 5 m past its hole on the side away from the
/// tunnel, looking at the hole.
fn outside(world: &mut World, plan: &CavePlan) {
    let back = -plan.forward() * (plan.hole() + 5.0);
    let from = out(world, plan, Vec3::new(back.x, plan.entry_y, back.y));
    let hole = out(world, plan, Vec3::Y * (plan.entry_y - 1.0));
    gaze(world, ground(world, from, 0.0), hole);
}

/// Stands the robot 1.3 m from the wall of the chamber, looking at the wall 1.2 m up: of eight ways
/// round the chamber centre, the first where the bare rock of the cave is met, no mineral node or
/// animal in the way.
fn at_wall(world: &mut World, plan: &CavePlan) {
    let here = plan.main_spine[heart(plan)].pos;
    let mid = out(world, plan, here);
    for k in 0..8 {
        let side = Quat::from_rotation_y(std::f32::consts::TAU * k as f32 / 8.0) * Vec3::X;
        let way = out(world, plan, here + side) - mid;
        let Some((free, met)) = ray(world, (mid, way), 30.0, None) else {
            continue;
        };
        if world.get::<CaveRock>(met).is_none() {
            continue;
        }
        let wall = mid + way * f64::from(free);
        let feet = floor(world, wall - way * 1.3);
        gaze(world, feet, feet + feet.normalize() * 1.2 + way * 1.3);
        return;
    }
    say(STAGE, "no bare wall found around the chamber centre");
}

/// Moves the universe clock on to the darkest hour of the coming day over the robot.
fn midnight(world: &mut World) {
    let body = world.resource::<Planet>().body;
    let spec = world.resource::<Universe>().planet(body);
    let here = robot(world).normalize();
    let now = world.resource::<abstractions::space::Clock>().seconds;
    let high = |t: &f64| here.dot(abstractions::universe::sun(&spec, *t));
    let hours = (0..96).map(|k| now + spec.day_seconds * f64::from(k) / 96.0);
    let best = hours
        .min_by(|a, b| high(a).total_cmp(&high(b)))
        .unwrap_or(now);
    let facts = format!(
        "clock moved {:.0} s on to night, the sun at {:.2} of the zenith",
        best - now,
        high(&best)
    );
    say(STAGE, &facts);
    world.resource_mut::<abstractions::space::Clock>().seconds = best;
}

/// Returns the factor environment variable `name` gives, or 1.
fn gain(name: &str) -> f32 {
    let set = std::env::var(name).ok();
    set.and_then(|g| g.parse().ok()).unwrap_or(1.0)
}

/// Brackets the look of the cave in one build: every light of a cave `PROBE_CAVE_LIGHT` times
/// brighter, the factor on its colour, which nothing rewrites, and the glow of the crystal nodes
/// `PROBE_CAVE_GLOW` times and of the ore nodes `PROBE_CAVE_LIFT` times what the game gives them.
fn bracket(world: &mut World) {
    let light = gain("PROBE_CAVE_LIGHT");
    let mut caves = world.query_filtered::<Entity, With<Cavern>>();
    let roots: Vec<Entity> = caves.iter(world).collect();
    let mut lights = world.query::<(&mut PointLight, &ChildOf)>();
    let mut seen = Vec::new();
    for (mut lamp, of) in lights.iter_mut(world) {
        if roots.contains(&of.parent()) {
            seen.push((lamp.intensity.round(), lamp.range.round()));
            let c = lamp.color.to_linear();
            lamp.color = LinearRgba::rgb(c.red * light, c.green * light, c.blue * light).into();
        }
    }
    say(
        STAGE,
        &format!("cave lights (lumens, range) times {light}: {seen:?}"),
    );
    let mut nodes = world.query::<(&CaveMineralNode, &MeshMaterial3d<StandardMaterial>)>();
    let mut looks: Vec<(Mineral, Handle<StandardMaterial>)> = Vec::new();
    for (node, look) in nodes.iter(world) {
        if let Some(mineral) = node.rock.stone.filter(|m| looks.iter().all(|l| l.0 != *m)) {
            looks.push((mineral, look.0.clone()));
        }
    }
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    for (mineral, look) in looks {
        let by = gain(if crystal(mineral) {
            "PROBE_CAVE_GLOW"
        } else {
            "PROBE_CAVE_LIFT"
        });
        if let Some(mut material) = materials.get_mut(&look) {
            material.emissive = material.emissive * by;
        }
    }
}

/// Logs every toast sent this frame. Returns true when one refuses a dig into the cave.
fn toasts(world: &mut World) -> bool {
    let sent = world.resource::<Messages<Toast>>();
    let mut refused = false;
    for toast in sent.iter_current_update_messages() {
        say(
            STAGE,
            &format!("toast: {:?} / {:?}", toast.title, toast.detail),
        );
        refused |= toast.title.starts_with("No digging");
    }
    refused
}

/// The blow at the cave wall with the pickaxe: the button held as a dig is, a shot once a swing
/// landed and one when the toast of the refusal shows.
fn blow(world: &mut World, play: &mut Play, plan: &CavePlan, held: u32) -> bool {
    if let (1 | 2, Some(slot)) = (held, slot_for(world, false)) {
        hold_slot(world, slot, held);
    }
    world.resource_mut::<Held>().set_if_neq(pickaxe());
    match held {
        1 => at_wall(world, plan),
        60 => mouse(world, MouseButton::Left, true),
        300 => mouse(world, MouseButton::Left, false),
        _ => {}
    }
    let landed = strike_of(world).is_some_and(|strike| strike.landed);
    if held > 62 && landed && play.once(0) {
        say(STAGE, &format!("c07 the swing landed at frame {held}"));
        shot(world, "c07a-blow-lands");
    }
    if toasts(world) && play.once(1) {
        say(STAGE, &format!("c07 the dig was refused at frame {held}"));
        play.tries = held + 20;
    }
    if play.tries == held && held > 0 {
        shot(world, "c07b-blow-refused");
    }
    held >= 330
}

/// One pose and its shot: `pose` stands the robot on the first frame of the step, the shot `name` is
/// saved after `wait` frames. Returns true once the step is over.
fn pose(
    world: &mut World,
    held: u32,
    (name, wait): (&str, u32),
    pose: impl FnOnce(&mut World),
) -> bool {
    if held == 1 {
        say(STAGE, name);
        pose(world);
    }
    if held == wait {
        let walk = world.resource::<Walk>().clone();
        if let Some(pose) = root(world, &walk.plan) {
            let planet = robot(world);
            let me = world.resource::<Anchor>().to_render(planet);
            let at = pose.affine().inverse().transform_point3(me);
            let spine = &walk.plan.main_spine;
            let near = spine.iter().map(|ring| ring.pos.distance(at));
            let ring = near.enumerate().min_by(|a, b| a.1.total_cmp(&b.1));
            say(
                STAGE,
                &format!("{name}: the robot at {at:.1?} of the cave, nearest ring {ring:.1?}"),
            );
        }
        hygiene(world, name);
        shot(world, name);
    }
    held > wait
}

/// The first step: the cave is found, the robot stands at its mouth, and once the cave is streamed
/// in its nodes are counted. Returns nothing while it waits, true when ready and false when no cave
/// was found or it never streamed in.
fn arrive(world: &mut World, held: u32) -> Option<bool> {
    if held == 1 {
        let Some(plan) = find(world) else {
            return Some(false);
        };
        let day = world.resource::<abstractions::space::Clock>().seconds;
        world.insert_resource(Walk {
            plan: plan.clone(),
            day,
            crystal: None,
            ore: None,
        });
        outside(world, &plan);
        noon(world);
    }
    let mut walk = world.resource::<Walk>().clone();
    if held > 2400 {
        return Some(false);
    }
    if root(world, &walk.plan).is_none() || held < 300 {
        return None;
    }
    let found = nodes(world, &walk.plan);
    walk.crystal = best(&found, &walk.plan, true);
    walk.ore = best(&found, &walk.plan, false);
    census(&found, &walk);
    bracket(world);
    world.insert_resource(walk);
    Some(true)
}

/// The shots inside the cave by day, steps 1 to 6: the mouth, the tunnel, the chamber, the crystal,
/// the ore and the crystal from another side. A node the cave lacks is skipped.
fn by_day(world: &mut World, walk: &Walk, (step, held): (u32, u32)) -> bool {
    let plan = &walk.plan;
    let k = heart(plan);
    match (step, walk.crystal, walk.ore) {
        (1, ..) => {
            view(world, ViewMode::Third, ViewMode::First);
            pose(world, held, ("c01-mouth-outside", SETTLE), |w| {
                outside(w, plan)
            })
        }
        (2, ..) => {
            view(world, ViewMode::First, ViewMode::First);
            let at = plan.main_spine[4.min(plan.main_spine.len() - 1)].pos;
            pose(world, held, ("c02-tunnel", SETTLE), |w| {
                inside(w, plan, 1, at)
            })
        }
        (3, ..) => {
            let from = k.saturating_sub(3).max(1);
            pose(world, held, ("c03-chamber", SETTLE), |w| {
                inside(w, plan, from, plan.chamber_center)
            })
        }
        (4, Some(node), _) => pose(world, held, ("c04-crystal-3m", SETTLE), |w| {
            face(w, walk, node, (3.0, 0.0))
        }),
        (5, _, Some(node)) => pose(world, held, ("c05-ore-3m", SETTLE), |w| {
            face(w, walk, node, (3.0, 0.0))
        }),
        (6, Some(node), _) => pose(world, held, ("c06-crystal-side", SETTLE), |w| {
            face(w, walk, node, (3.0, 1.3))
        }),
        _ => true,
    }
}

/// The cave at night, steps 8 to 10: the chamber, the mouth from outside and the ground over the
/// chamber, where no light of the cave should show.
fn by_night(world: &mut World, walk: &Walk, (step, held): (u32, u32)) -> bool {
    let plan = &walk.plan;
    let k = heart(plan);
    match step {
        8 => {
            let from = k.saturating_sub(3).max(1);
            pose(world, held, ("c08a-night-chamber", DUSK), |w| {
                midnight(w);
                inside(w, plan, from, plan.chamber_center);
            })
        }
        9 => {
            view(world, ViewMode::Third, ViewMode::First);
            pose(world, held, ("c08b-night-mouth", SETTLE), |w| {
                outside(w, plan)
            })
        }
        10 => pose(world, held, ("c08c-night-over-chamber", SETTLE), |w| {
            let over = out(w, plan, plan.chamber_center);
            let feet = ground(w, over, 0.0);
            let roof = (feet - over).length();
            say(
                STAGE,
                &format!("{roof:.1} m of ground over the chamber centre"),
            );
            let ahead = out(w, plan, plan.main_spine[k.saturating_sub(2)].pos);
            let at = ground(w, ahead, 0.0);
            gaze(w, feet, at);
        }),
        _ => true,
    }
}

/// A cave walked from its mouth to its minerals, by day and by night: shots `c01` to `c08`.
pub fn play_cave(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    if frame == 1 {
        notes.play.start(frame);
        return Act::Wait;
    }
    let play = &mut notes.play;
    let held = play.held(frame);
    if play.step == 0 {
        match arrive(world, held) {
            Some(false) => {
                return gave_up(world, STAGE, "no cave was found or it never streamed in");
            }
            Some(true) => play.next(frame),
            None => {}
        }
        return Act::Wait;
    }
    let walk = world.resource::<Walk>().clone();
    let done = match play.step {
        1..=6 => by_day(world, &walk, (play.step, held)),
        7 => blow(world, play, &walk.plan, held),
        8..=10 => by_night(world, &walk, (play.step, held)),
        _ => {
            world.resource_mut::<abstractions::space::Clock>().seconds = walk.day;
            world.remove_resource::<Walk>();
            tidy(world);
            return Act::Next;
        }
    };
    if done {
        play.next(frame);
    }
    Act::Wait
}
