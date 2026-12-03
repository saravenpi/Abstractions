//! The effects of a heavy fight, seen from where the robot stands: a stomp, a slam and a glob of spit
//! landing on sand, on grass, on a 25 degree slope, in shallow water, and on grass at night, and 3 m
//! to the other side of the stomp the three particle families: spark streaks, a flame of hot gas and
//! rock chips. Each fires
//! once the ground has streamed in and is shot 0.1, 0.4, 1.0 and 2.5 s after, as `fx-<ground>-<time>`.
//! The spit flies for half a second before the stomp, so the 0.1 s shot catches it in flight with its
//! trail and the later ones its splash and wet mark. Selected with `PROBE_STAGES=fx`; run it on
//! `SMOKE_SEED=57`, whose home turns, for the night. The cave floor is covered by the tests, not here.

use abstractions::effects::{Fling, Look, Puff, Quake, Shock, Trail};
use abstractions::space::{Clock, Placed};
use abstractions::world::Surface;
use abstractions::world::globe::Globe;

use super::*;

/// Frame the stomp and the slam land on: the ground has streamed in by then.
const FIRE: u32 = 120;

/// Frames from the throw of the glob to its splash: half a second at the pace of the stage.
const FLIGHT_FRAMES: u32 = 30;

/// Frames after [`FIRE`] each shot is taken at, and its name: 0.1, 0.4, 1.0 and 2.5 s at 60 frames a
/// second.
const SHOTS: [(u32, &str); 4] = [(6, "0.1s"), (24, "0.4s"), (60, "1.0s"), (150, "2.5s")];

/// Linear RGB colour of the spit of the stage.
const SPIT: [f32; 3] = [0.55, 0.75, 0.35];

/// One ground an effect is shot on: its name, the colour of its soil, which spot fits (given its
/// height over the sea and its rise in metres per metre), and whether it is shot at night.
struct Ground {
    /// The name of the ground in the names of the shots.
    name: &'static str,
    /// Linear RGB colour of its soil.
    soil: [f32; 3],
    /// Whether the spot of unit way `dir` up, `height` metres over the sea and rising by `rise`
    /// metres per metre, is this ground.
    fits: fn(&Globe, DVec3, f32, f32) -> bool,
    /// True to shoot it at night.
    night: bool,
}

/// The stage on sand: pale dust and pale chunks.
pub const FX_SAND: Stage = |w, n, f| {
    run(
        w,
        n,
        f,
        &Ground {
            name: "sand",
            soil: [0.62, 0.52, 0.36],
            fits: |g, dir, height, _| height > 0.5 && g.surface(dir) == Surface::Sand,
            night: false,
        },
    )
};

/// The stage on grass: brown earth dust.
pub const FX_GRASS: Stage = |w, n, f| {
    run(
        w,
        n,
        f,
        &Ground {
            name: "grass",
            soil: [0.3, 0.24, 0.16],
            fits: |g, dir, height, rise| {
                height > 0.5 && rise < 0.15 && g.surface(dir) == Surface::Grass
            },
            night: false,
        },
    )
};

/// The stage on a slope of about 25 degrees: dust and cracks lie on it, chunks slide down and rest.
pub const FX_SLOPE: Stage = |w, n, f| {
    run(
        w,
        n,
        f,
        &Ground {
            name: "slope",
            soil: [0.36, 0.3, 0.22],
            fits: |_, _, height, rise| height > 0.5 && (0.4..0.55).contains(&rise),
            night: false,
        },
    )
};

/// The stage in shallow water: spray and mist, no dust and no cracks.
pub const FX_WATER: Stage = |w, n, f| {
    run(
        w,
        n,
        f,
        &Ground {
            name: "water",
            soil: [0.4, 0.45, 0.5],
            fits: |_, _, height, _| (-1.2..-0.3).contains(&height),
            night: false,
        },
    )
};

/// The stage on grass at night: the dust is lit by the night, darker, not glowing.
pub const FX_NIGHT: Stage = |w, n, f| {
    run(
        w,
        n,
        f,
        &Ground {
            name: "night",
            soil: [0.3, 0.24, 0.16],
            fits: |g, dir, height, rise| {
                height > 0.5 && rise < 0.15 && g.surface(dir) == Surface::Grass
            },
            night: true,
        },
    )
};

/// Returns the first spot within 2 km of `from` along one of 16 ways that `ground` fits, with the unit
/// up of the ground there, read from its heights 2 m round it.
fn find(world: &World, from: DVec3, ground: &Ground) -> Option<(DVec3, DVec3)> {
    let globe = &world.resource::<Planet>().globe;
    let (up, r) = (from.normalize(), globe.radius());
    let (east, north) = (
        up.any_orthonormal_vector(),
        up.cross(up.any_orthonormal_vector()),
    );
    let lie = |dir: DVec3| {
        let h = |d: DVec3| f64::from(globe.height((dir * r + d * 2.0).normalize()));
        let rise = DVec3::new(h(east) - h(-east), 0.0, h(north) - h(-north)) / 4.0;
        let normal = (dir - east * rise.x - north * rise.z).normalize();
        (dir, normal, rise.length() as f32)
    };
    (0..16).find_map(|k| {
        let turn = f64::from(k) * std::f64::consts::TAU / 16.0;
        let way = east * turn.cos() + north * turn.sin();
        (3..200)
            .map(|i| lie((from + way * f64::from(i) * 10.0).normalize()))
            .find_map(|(dir, normal, rise)| {
                let fits = (ground.fits)(globe, dir, globe.height(dir), rise);
                fits.then(|| (dir * (r + f64::from(globe.height(dir).max(0.0))), normal))
            })
    })
}

/// Throws, from render `point` over ground of unit up `up`, the three families the effects draw beside
/// the dust of a shock: twelve glowing sparks (streaks, never balls), a flame of hot gas cooling from
/// white-yellow to red, and four chips of rock that tumble and rest.
fn families(world: &mut World, point: Vec3, up: Vec3) {
    let (u, v) = up.any_orthonormal_pair();
    for i in 0..16 {
        let angle = i as f32 * std::f32::consts::TAU / 12.0;
        let out = u * angle.cos() + v * angle.sin();
        let chip = i >= 12;
        world.write_message(Fling {
            at: point + up * 0.3,
            velocity: out * (if chip { 2.0 } else { 6.0 }) + up * (if chip { 3.0 } else { 4.0 }),
            radius: if chip { 0.05 } else { 0.01 },
            colour: if chip {
                [0.4, 0.36, 0.3]
            } else {
                [6.0, 3.5, 1.2]
            },
            wet: false,
            tag: None,
            ground: Some((point, up)),
        });
    }
    world.write_message(Puff {
        at: point + up * 1.0,
        velocity: up * 1.5,
        radius: 0.5,
        grow: 1.5,
        life: 1.2,
        colour: [1.0, 0.9, 0.65],
        alpha: 0.9,
        ground: (point, up),
        look: Look::Hot,
    });
}

/// Lands a stomp at `at` and a slam 5 m to its side on the ground of unit up `up`, in the colour of
/// `ground`: the dust, the cracks and the chunks the effects raise from a shock, and beside them the
/// sparks, hot gas and chips of [`families`].
fn fire(world: &mut World, (at, up): (DVec3, DVec3), ground: &Ground) {
    let anchor = *world.resource::<Anchor>();
    let side = up.any_orthonormal_vector() * 5.0;
    let render_up = (anchor.to_render(at + up) - anchor.to_render(at)).normalize_or(Vec3::Y);
    for (pos, size, shock) in [(at, 14.0, Shock::Stomp), (at + side, 5.0, Shock::Blast)] {
        let point = anchor.to_render(pos);
        world.write_message(Quake {
            at: point,
            up: render_up,
            size,
            colour: ground.soil,
            shock,
            ground: Some((point, render_up)),
        });
    }
    let beside = anchor.to_render(at - side * 0.6);
    families(world, beside, render_up);
}

/// Flies the glob of the stage from `from` to `to` on a low arc, `flown` frames into its flight,
/// with its trail; on its last frame it splashes there on the ground of unit up `up`: drops thrown
/// back off it, a mist, and a wet mark lying on the ground.
fn spit(world: &mut World, flown: u32, (from, to, up): (DVec3, DVec3, DVec3)) {
    let s = f64::from(flown) / f64::from(FLIGHT_FRAMES);
    let pos = from.lerp(to, s) + up * 4.0 * s * (1.0 - s) * 3.0;
    let glob = world
        .query_filtered::<Entity, With<Trail>>()
        .iter(world)
        .next();
    let Some(glob) = glob else {
        let ball = world
            .resource_mut::<Assets<Mesh>>()
            .add(Sphere::new(0.15).mesh().uv(16, 12));
        let wet = StandardMaterial {
            base_color: Color::linear_rgb(SPIT[0], SPIT[1], SPIT[2]),
            perceptual_roughness: 0.08,
            ..default()
        };
        let wet = world.resource_mut::<Assets<StandardMaterial>>().add(wet);
        let placed = Placed {
            pos,
            rot: DQuat::IDENTITY,
        };
        world.spawn((
            Name::new("fx glob"),
            Mesh3d(ball),
            MeshMaterial3d(wet),
            Transform::default(),
            placed,
            Trail::new(0.2, SPIT),
        ));
        return;
    };
    if let Some(mut trail) = world.get_mut::<Trail>(glob) {
        trail.push(pos);
    }
    if let Some(mut placed) = world.get_mut::<Placed>(glob) {
        placed.pos = pos;
    }
    if flown >= FLIGHT_FRAMES {
        world.entity_mut(glob).despawn();
        splash(world, (to, up), (to - from).normalize());
    }
}

/// Splashes the glob at planet position `at` on ground of unit up `up`, flying along `way`: eight drops
/// back off the ground, a mist, and a wet mark lying on it.
fn splash(world: &mut World, (at, up): (DVec3, DVec3), way: DVec3) {
    let anchor = *world.resource::<Anchor>();
    let point = anchor.to_render(at);
    let normal = (anchor.to_render(at + up) - point).normalize_or(Vec3::Y);
    let thrown = (anchor.to_render(at + way) - point).reflect(normal) * 4.0;
    let (u, v) = normal.any_orthonormal_pair();
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;
        let out = (u * angle.cos() + v * angle.sin() + normal) * 2.0;
        let ground = Some((point, normal));
        let drop = Fling {
            at: point + normal * 0.2,
            velocity: thrown + out,
            radius: 0.04,
            colour: SPIT,
            wet: true,
            tag: None,
            ground,
        };
        world.write_message(drop);
    }
    world.write_message(Quake {
        at: point,
        up: normal,
        size: 1.2,
        colour: SPIT,
        shock: Shock::Splash,
        ground: Some((point, normal)),
    });
    let tone = SPIT.map(|c| c * 0.75);
    world.write_message(Puff {
        at: point,
        velocity: Vec3::ZERO,
        radius: 0.5,
        grow: 0.3,
        life: 8.0,
        colour: tone,
        alpha: 0.85,
        ground: (point, normal),
        look: Look::Laid(1.0),
    });
}

/// Runs the stage on `ground`: finds the spot and stands the robot 12 m off it looking at it, throws
/// the glob, fires the shocks, and takes the four shots.
fn run(world: &mut World, notes: &mut Notes, frame: u32, ground: &Ground) -> Act {
    if frame == 1 {
        let pad = world.get_resource::<Base>().map(|base| base.pad);
        let found = pad.and_then(|pad| find(world, pad, ground));
        notes.spots = found.map_or_else(Vec::new, |(at, up)| vec![at, up]);
        pace(world, 1.0 / 60.0);
        if ground.night {
            let day = world.resource::<Planet>().day_seconds;
            world.resource_mut::<Clock>().seconds += day * 0.5;
        }
    }
    let [at, up] = notes.spots[..] else {
        return Act::Fail(format!("no {} within 2 km of the pad", ground.name));
    };
    let back = up.any_orthonormal_vector();
    if frame == 2 || frame == FIRE - 40 {
        let feet = super::ground(world, at + back * 12.0, 0.0);
        stand(world, feet, at, -0.25);
    }
    let thrown = FIRE - FLIGHT_FRAMES / 2;
    if (thrown..=thrown + FLIGHT_FRAMES).contains(&frame) {
        let from = at + back * 10.0 + up.cross(back) * 4.0 + up * 2.0;
        spit(world, frame - thrown, (from, at + up.cross(back) * 2.0, up));
    }
    if frame == FIRE {
        fire(world, (at, up), ground);
    }
    if let Some((_, time)) = SHOTS.iter().find(|(after, _)| frame == FIRE + after) {
        shot(world, &format!("fx-{}-{time}", ground.name));
    }
    if frame < FIRE + SHOTS[3].0 + 1 {
        return Act::Wait;
    }
    if ground.night {
        let day = world.resource::<Planet>().day_seconds;
        world.resource_mut::<Clock>().seconds -= day * 0.5;
    }
    Act::Next
}
