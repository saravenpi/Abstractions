//! The mind at work in the walk: what one drawn animal reads of the world for its thought, and the
//! velocity it takes for the one it wished. Swimmers also get their depth here: under the surface, over
//! the bed, coming up now and then.

use std::cell::RefCell;
use std::f32::consts::TAU;

use bevy::math::{DVec3, Vec2, Vec3, Vec3Swizzles};

use super::crowd::{Disc, Girth};
use super::level::Tier;
use super::probe::{Feet, Medium};
use super::tune::{
    AHEAD, BOSS_TURN, CLIMB, DIVE_RATE, DRAFT, DROP, SOFT, STRIDE, STRIDE_MIN, SURFACE, TURN,
    UPHILL,
};
use super::{Around, Wish};
use crate::fauna::attack::nearest;
use crate::fauna::beast::Beast;
use crate::fauna::react::Act;
use crate::fauna::steer::{Aim, Pace};
use crate::life::body::{Body, Locomotion, slope};
use crate::life::herd::floor;
use crate::life::{Habitat, Species};

/// Radius in metres of the body of a robot: `crate::player::BODY_RADIUS`.
const ROBOT_RADIUS: f32 = 0.35;

/// Metres of water a land animal steps in before it counts as wading: the tolerance of the shore.
const DAMP: f32 = 0.05;

/// Another drawn animal: its identity, the two ends of its axis in planet axes, from its nose to the tip
/// of its tail or to its rump, and the radius of its body.
pub type Other = ((u64, u8), (DVec3, DVec3), f32);

/// What the walk hands the mind of one animal this frame.
pub struct Scene<'a> {
    /// Every drawn animal.
    pub bodies: &'a [Other],
    /// The discs around the animal, filled again for each one.
    pub discs: &'a RefCell<Vec<Disc>>,
    /// The mouth of the cave near it, in its frame, if any.
    pub hole: Option<Disc>,
    /// The grounds of the habitat of the base, in its frame, when the base stands on its planet.
    pub house: Option<Disc>,
    /// Seconds of this frame.
    pub dt: f32,
}

/// Returns the deepest water in metres a land animal of `species` wades: its hips on the shore, a
/// film elsewhere.
pub fn wade(species: &Species) -> f32 {
    (-floor(species)).clamp(0.0, 10.0) + DAMP
}

/// Returns what the body of `species` moves through.
pub fn medium(species: &Species) -> Medium {
    let body = &species.body;
    let draft = DRAFT * body.height.max(0.05);
    match body.locomotion {
        Locomotion::Fly | Locomotion::Swarm => Medium::Air,
        Locomotion::Swim => Medium::Water { draft },
        Locomotion::Pulse if species.role.habitat == Habitat::Water => Medium::Water { draft },
        Locomotion::Pulse => Medium::Air,
        _ => Medium::Land {
            wade: wade(species),
        },
    }
}

/// Fills the discs of `scene` with what stands within `far` metres of `beast`: the other animals, the
/// nearest robot at `robot` in its frame, the mouth of the cave and the grounds of the habitat. The disc
/// of another animal sits at the point of its axis nearest `beast`, so a long body is met along its length.
fn gather(scene: &Scene, beast: &Beast, robot: Vec3, far: f32) {
    let mut discs = scene.discs.borrow_mut();
    discs.clear();
    discs.extend(scene.hole);
    discs.extend(scene.house);
    discs.push(Disc {
        at: robot.xz(),
        radius: ROBOT_RADIUS,
        level: SOFT,
        firm: false,
    });
    let here = beast.spot.planet(beast.motion.root.at);
    let own = beast.lead.key();
    for (key, (front, back), radius) in scene.bodies {
        let rel = |p: DVec3| (p - here).as_vec3();
        let pos = here
            + nearest((rel(*front), rel(*back)), (Vec3::ZERO, Vec3::ZERO))
                .0
                .as_dvec3();
        let reach = f64::from(far + radius + 1.0);
        if *key != own && pos.distance_squared(here) < reach * reach {
            discs.push(Disc {
                at: beast.spot.local(pos).xz(),
                radius: *radius,
                level: SOFT,
                firm: false,
            });
        }
    }
}

/// Returns the climb in metres per second that takes the swimmer `beast` of `body` to its depth: under
/// the surface by [`SURFACE`] body heights at the top of its slow dive, down to a few lengths under it
/// and never into the bed. Without water over the bed it keeps to the bed.
fn dive(beast: &Beast, body: &Body, pace: &Pace, ground: &dyn Fn(Vec2) -> f32) -> f32 {
    let at = beast.motion.root.at;
    let high = body.height.max(0.05);
    let (low, top) = (ground(at.xz()) + 0.6 * high, pace.sea - SURFACE * high);
    if !pace.sea.is_finite() || top <= low {
        return 0.0;
    }
    let phase = DIVE_RATE * beast.motion.time + TAU * beast.motion.beat.seed;
    let span = (top - low).min(2.0 * (body.length + high));
    let depth = top - span * (0.5 + 0.5 * phase.sin());
    let most = CLIMB * pace.top.max(0.1);
    (depth - at.y).clamp(-most, most)
}

/// Returns the ground under `beast` of `species` as its probes read it, for a wish of `speed` metres
/// per second in `tier`.
fn feet<'a>(
    (beast, species): (&Beast, &Species),
    (speed, tier): (f32, Tier),
    pace: &Pace,
    ground: &'a dyn Fn(Vec2) -> f32,
) -> Feet<'a> {
    let body = &species.body;
    let near = (STRIDE * body.height).max(STRIDE_MIN);
    let limit = slope(body).tan();
    Feet {
        at: beast.motion.root.at,
        ground,
        sea: pace.sea,
        medium: medium(species),
        limit: [f32::INFINITY, limit][usize::from(limit.is_finite() && limit > 0.0)],
        drop: DROP * body.height.max(0.15),
        reach: (near, near.max(AHEAD * speed)),
        rings: tier.rings,
        uphill: [0.0, UPHILL][usize::from(beast.mood.act() == Act::Flee)],
    }
}

/// Returns the wish of `beast` for the velocity `velocity` its herd and its mood ask, towards `aim`.
fn wish(beast: &Beast, velocity: Vec3, aim: &Aim) -> Wish {
    let at = beast.motion.root.at;
    let act = beast.mood.act();
    let threat = (beast.mood.threat - at).xz();
    let goal = match act {
        Act::Threaten | Act::Approach => beast.mood.threat.xz(),
        _ => aim.place.xz(),
    };
    Wish {
        velocity: velocity.xz(),
        goal,
        flee: (act == Act::Flee).then(|| threat.normalize_or_zero()),
        herd: (aim.place - at).xz().normalize_or_zero(),
    }
}

/// Returns the radians per second `beast` turns its way at: slower the heavier it is, by the natural
/// frequency its mass gives its body, twice as fast while it flees, and [`BOSS_TURN`] times as fast
/// for the largest animal of a planet, `boss`, whose long strides carry it round.
fn turn(beast: &Beast, boss: bool) -> f32 {
    let startled = [1.0, 2.0][usize::from(beast.mood.act() == Act::Flee)];
    let strides = [1.0, BOSS_TURN][usize::from(boss)];
    (TURN * beast.motion.tune.f * startled * strides).clamp(0.8, 12.0)
}

/// Returns the velocity `beast` of `species` takes for the `velocity` its herd and mood ask towards
/// `aim`, over `ground`: the best open way of its mind for a body on the ground or in the water, with
/// the depth of a swimmer; a body of the air keeps its wish, and the flight around things steers it.
pub fn guide(
    scene: &Scene,
    (beast, species): (&mut Beast, &Species),
    (velocity, aim): (Vec3, &Aim),
    pace: &Pace,
    ground: &dyn Fn(Vec2) -> f32,
) -> Vec3 {
    let body = &species.body;
    if medium(species) == Medium::Air {
        return velocity;
    }
    let tier = Tier::at(pace.robot.0.distance(beast.motion.root.at), body.length);
    let moving = (velocity.xz().length(), tier);
    let feet = feet((&*beast, species), moving, pace, ground);
    let girth = Girth::of(body, feet.reach);
    gather(scene, beast, pace.robot.0, girth.far);
    let discs = scene.discs.borrow();
    let around = Around {
        discs: &discs,
        girth,
        facing: (beast.motion.root.turn * Vec3::NEG_Z)
            .xz()
            .normalize_or_zero(),
        turn: turn(beast, species.boss),
        every: tier.every,
        dt: scene.dt,
    };
    let wish = wish(beast, velocity, aim);
    let flat = beast.wits.mind.steer(&wish, &feet, &around);
    let climb = match medium(species) {
        Medium::Water { .. } => dive(beast, body, pace, ground),
        _ => velocity.y,
    };
    Vec3::new(flat.x, climb, flat.y)
}
