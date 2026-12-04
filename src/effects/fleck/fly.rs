//! Flying flecks: thrown into a free slot, then moved under gravity and drag until they land. A drop
//! or a spark ends there; a chunk bounces, slides and rests, then fades.

use bevy::prelude::*;

use super::floor::{Floor, Under};
use super::pool::{Fleck, Flecks, claim};
use super::rest::{Body, Kind, drawn, floor_for, kind, landing, meet};
use super::streak::streak;
use super::tune::{CHIPS, LIFE, REST, TUMBLE};
use super::wall;
use super::{Fling, Landed};
use crate::condition::luck;
use crate::effects::Puff;
use crate::home::{Base, Door};
use crate::life::blood::drag;
use crate::space::{Anchor, local_gravity};
use crate::wind::Thickness;
use crate::world::Terrain;
use crate::world::digs::Digs;

/// Returns where a fleck of `radius` metres goes from `at` with `velocity` in `dt` seconds under
/// `gravity` in air `thick` times as dense as at home, and its new velocity: the speed falls as
/// e^(-k·distance) (the quadratic drag of a sphere), then the step moves it (semi-implicit Euler).
pub fn step(
    at: Vec3,
    velocity: Vec3,
    (gravity, thick): (Vec3, f32),
    (radius, dt): (f32, f32),
) -> (Vec3, Vec3) {
    let velocity = velocity + gravity * dt;
    let velocity = velocity * (-drag(radius, thick) * velocity.length() * dt).exp();
    (at + velocity * dt, velocity)
}

/// Returns the fleck `f` starts as, its cave floor read through `floor` when the planet is loaded: a
/// chunk tumbles about a way across its flight, the faster and the smaller the quicker.
fn begin(f: &Fling, floor: Option<Floor>) -> Fleck {
    let plane = floor.and_then(|floor| {
        let depth = |p: Vec3| floor.depth(p);
        floor_for(f.ground, (f.at, floor.up(f.at)), &depth)
    });
    let seed =
        f.at.to_array()
            .map(f32::to_bits)
            .iter()
            .fold(0, |a: u32, b| a ^ b);
    let way = f.velocity.normalize_or(Vec3::Y);
    let axis = Quat::from_axis_angle(way, luck(seed) * std::f32::consts::TAU)
        * way.any_orthonormal_vector();
    Fleck {
        live: true,
        velocity: f.velocity,
        age: 0.0,
        radius: f.radius,
        tag: f.tag,
        kind: kind(f),
        spin: axis * TUMBLE * f.velocity.length() / f.radius.max(1e-3),
        plane: plane.map(|(point, up)| (point - f.at, up)),
        bounced: false,
        rest: None,
    }
}

/// The slots of the flecks as a throw changes them.
type Slots<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Fleck,
        &'static mut Transform,
        &'static mut Visibility,
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Mesh3d,
    ),
>;

/// The anchor, the terrain, the holes dug in it, the base and its door, each when there is one.
type Around<'w> = (
    Option<Res<'w, Anchor>>,
    Option<Res<'w, Terrain>>,
    Option<Res<'w, Digs>>,
    Option<Res<'w, Base>>,
    Option<Res<'w, Door>>,
);

/// Takes a slot for every solid fleck thrown this frame, and hands every spark and untagged drop to
/// the soft sheet as a streak. A fleck thrown inside the habitat lands on its floor.
pub fn fling(
    mut flings: MessageReader<Fling>,
    (mut flecks, mut puffs): (ResMut<Flecks>, MessageWriter<Puff>),
    mut materials: ResMut<Assets<StandardMaterial>>,
    (anchor, terrain, digs, base, door): Around,
    mut slots: Slots,
) {
    let walls = wall::house(anchor.as_deref(), base.as_deref(), door.as_deref());
    let floor = Floor::over(anchor.as_deref(), terrain.as_deref(), digs.as_deref());
    for f in flings.read() {
        if let Some(puff) = streak(f, floor) {
            puffs.write(puff);
            continue;
        }
        let slot = claim(slots.iter().map(|(s, ..)| s.live.then_some(s.age)));
        let Some((mut fleck, mut place, mut shown, mut look, mut mesh)) =
            slots.iter_mut().nth(slot)
        else {
            continue;
        };
        if !fleck.live {
            flecks.live += 1;
        }
        *fleck = begin(f, floor);
        wall::floor(&mut fleck, f.at, walls.as_ref());
        let rock = fleck.kind == Kind::Chunk;
        mesh.0 = if rock {
            flecks.chips[slot % CHIPS].clone()
        } else {
            flecks.drop.clone()
        };
        *place = Transform::from_translation(f.at).with_scale(Vec3::splat(2.0 * f.radius));
        *shown = Visibility::Inherited;
        look.0 = flecks.look(&mut materials, f.colour, f.wet);
    }
}

/// Turns and sizes `place` for `fleck` after `dt` seconds: a drop or a spark stretched along its
/// flight, a chunk tumbling by its spin.
fn pose(fleck: &Fleck, place: &mut Transform, dt: f32) {
    let across = 2.0 * fleck.radius;
    if fleck.kind == Kind::Chunk {
        place.rotation = (Quat::from_scaled_axis(fleck.spin * dt) * place.rotation).normalize();
        place.scale = Vec3::splat(across);
        return;
    }
    let speed = fleck.velocity.length();
    place.rotation = Quat::from_rotation_arc(Vec3::Z, fleck.velocity.normalize_or(Vec3::Z));
    place.scale = Vec3::new(across, across, drawn(fleck.radius, speed));
}

/// Fades a chunk at rest: it lies still, then shrinks away. Returns false once it is gone.
fn settle(fleck: &mut Fleck, place: &mut Transform, dt: f32) -> bool {
    let rest = fleck.rest.unwrap_or(0.0) + dt;
    fleck.rest = Some(rest);
    let gone = ((rest - REST.0) / REST.1).clamp(0.0, 1.0);
    place.scale = Vec3::splat(2.0 * fleck.radius * (1.0 - gone));
    gone < 1.0
}

/// Returns the ground under `fleck` at `at`: its cave floor, or the terrain read through `floor`.
fn under(fleck: &Fleck, floor: &Floor, at: Vec3) -> Under {
    match fleck.plane {
        Some((way, normal)) => Under {
            clear: -way.dot(normal),
            normal,
            dry: true,
        },
        None => floor.under(at, 2.0 * fleck.radius + 0.5),
    }
}

/// Flies `fleck` one step of `dt` seconds in air `thick` over `floor`. A drop or a spark that meets
/// the ground ends there; a chunk bounces, slides or comes to rest. Returns the [`Landed`] it sends, if
/// any: on dry ground, where a drop or a spark ends, and where a chunk first strikes. The plane it
/// lands on, kept as the way to it, moves back by as much as the fleck moved.
fn travel(
    fleck: &mut Fleck,
    place: &mut Transform,
    (floor, thick, dt): (&Floor, f32, f32),
) -> Option<Landed> {
    let at = place.translation;
    let pull = local_gravity(floor.anchor, floor.terrain.globe(), at);
    let (to, velocity) = step(at, fleck.velocity, (pull, thick), (fleck.radius, dt));
    fleck.plane = fleck.plane.map(|(way, up)| (way - (to - at), up));
    let ground = under(fleck, floor, to);
    let landed = landing(fleck, to - ground.normal * ground.clear, velocity);
    if ground.clear <= fleck.radius && (fleck.kind != Kind::Chunk || !ground.dry) {
        (place.translation, fleck.live) = (to, false);
        return ground.dry.then_some(landed);
    }
    let was = fleck.bounced;
    let moving = Body::moving(to, velocity, was);
    let body = meet(
        moving,
        (ground.clear, ground.normal),
        (pull, fleck.radius, dt),
    );
    fleck.plane = fleck.plane.map(|(way, up)| (way - (body.at - to), up));
    (place.translation, fleck.velocity, fleck.bounced) = (body.at, body.velocity, body.bounced);
    fleck.rest = body.resting.then_some(0.0);
    pose(fleck, place, dt);
    (body.bounced && !was).then_some(landed)
}

/// What stands around a fleck in flight: the anchor, the ground and its digs, the air, and the
/// habitat with its door.
type Flight<'w> = (
    Res<'w, Anchor>,
    Res<'w, Terrain>,
    Option<Res<'w, Digs>>,
    Res<'w, Thickness>,
    Option<Res<'w, Base>>,
    Option<Res<'w, Door>>,
);

/// Flies every live fleck one frame, and lets go of the ones that landed, faded or lived too long. A
/// fleck that lands on dry ground sends a [`Landed`]; a chunk sends it when it first strikes. A fleck
/// that flies into the habitat stops at its wall.
pub fn fly(
    time: Res<Time>,
    (anchor, terrain, digs, air, base, door): Flight,
    mut flecks: ResMut<Flecks>,
    mut slots: Query<(&mut Fleck, &mut Transform, &mut Visibility)>,
    mut landed: MessageWriter<Landed>,
) {
    let walls = wall::house(Some(&*anchor), base.as_deref(), door.as_deref());
    let (dt, floor) = (
        time.delta_secs(),
        Floor {
            anchor: &anchor,
            terrain: &terrain,
            digs: digs.as_deref(),
        },
    );
    for (mut fleck, mut place, mut shown) in &mut slots {
        if !fleck.live {
            continue;
        }
        fleck.age += dt;
        let here = match fleck.rest {
            Some(_) => settle(&mut fleck, &mut place, dt),
            None => {
                let from = place.translation;
                landed.write_batch(travel(&mut fleck, &mut place, (&floor, air.0, dt)));
                fleck.live && wall::stop(&mut fleck, &mut place, from, walls.as_ref())
            }
        };
        if !here || fleck.age > LIFE {
            fleck.live = false;
            flecks.live = flecks.live.saturating_sub(1);
            *shown = Visibility::Hidden;
        }
    }
}
