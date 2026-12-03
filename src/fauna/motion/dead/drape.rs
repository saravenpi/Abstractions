//! A dead body lying on level ground: rolled about its length, its torso resting on the ground, and
//! every limp part hanging from where its parent holds it as low as the ground lets it, turned out
//! from the torso, the legs folded at their joints and the neck and the tail curled.

use bevy::math::{Quat, Vec3};

use super::super::frame::Role;
use super::super::pose::Placed;
use super::hull::{Shape, lowest};
use super::lift;
use super::tune::{
    BELLY, BEND_LEAST, BROAD, CLEAR, CURL, DROOP, KNEE, MANY, OUT, RISE, SAG, SEARCH, SIDE, TRIES,
};
use crate::life::body::Body;
use crate::universe::hash::{Rng, child};

/// Salt of the bends of the joints of a carcass, drawn from its key.
const BEND_KEY: u64 = 0xBE9D;

/// How the limp parts of one body hang.
struct Drape<'a> {
    /// The shape of the body.
    shape: &'a Shape,
    /// Radians each part turns its heading by, and the way it turns toward.
    bends: Vec<(f32, Vec3)>,
    /// The middle of the torso as it lies.
    middle: Vec3,
}

/// Returns the radians a body of `body` with the shape `shape` rolls about its length to lie on its
/// belly first, then to lie as it stays: on its side, or on its belly when it has many legs or a torso
/// too broad to roll onto. The key of the carcass, `key`, picks the side.
pub fn rolls(body: &Body, shape: &Shape, key: u64) -> (f32, f32) {
    let side = if key & 1 == 0 { 1.0 } else { -1.0 };
    let turn = shape.held.first().map_or(Quat::IDENTITY, |h| h.1);
    let span = |axis: Vec3| {
        let along = shape
            .group
            .first()
            .into_iter()
            .flatten()
            .map(|&p| (turn * p).dot(axis));
        let (low, high) = along.fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), v| {
            (l.min(v), h.max(v))
        });
        (high - low).max(0.0)
    };
    let broad = span(Vec3::X) > BROAD * span(Vec3::Y);
    let belly = BELLY * side;
    let flat = body.legs.len() > MANY || broad;
    (belly, if flat { belly } else { SIDE * side })
}

/// Returns how each part of `body` with the shape `shape` bends its heading: each leg bone past the
/// first folds toward the tail for a front leg and toward the head for a hind leg, and each link past
/// the first curls toward `back`, the back of the body; by how much the key `key` draws.
fn bends(body: &Body, shape: &Shape, (key, back): (u64, Vec3)) -> Vec<(f32, Vec3)> {
    let mut rng = Rng::new(child(key, BEND_KEY));
    let mut share = move || BEND_LEAST + (1.0 - BEND_LEAST) * rng.unit() as f32;
    let bend = |role: &Role| match *role {
        Role::Bone(leg, bone) if bone > 0 => {
            let front = body.legs.get(usize::from(leg)).is_none_or(|l| l.rank == 0);
            (KNEE * share(), if front { Vec3::Z } else { Vec3::NEG_Z })
        }
        Role::Link(_, joint) if joint > 0 => (CURL * share(), back),
        _ => (0.0, Vec3::ZERO),
    };
    shape.roles.iter().map(bend).collect()
}

/// Returns the body of `body` with the shape `shape` lying dead on level ground, rolled by `roll`
/// radians about its length, its joints bent as the key `key` draws: every part in the body frame, on
/// the ground or over it.
pub fn drape(body: &Body, shape: &Shape, (roll, key): (f32, u64)) -> Vec<Placed> {
    let Some(&(at, rot, scale)) = shape.held.first() else {
        return Vec::new();
    };
    let turn = Quat::from_rotation_z(roll) * rot;
    let low = lowest(&shape.group[0], (at, turn));
    let middle = at + Vec3::Y * if low.is_finite() { CLEAR - low } else { 0.0 };
    let back = (turn * Vec3::Y).with_y(0.0);
    let drape = Drape {
        shape,
        bends: bends(body, shape, (key, back)),
        middle,
    };
    let mut pose = Vec::with_capacity(shape.held.len());
    pose.push((middle, turn, scale));
    for i in 1..shape.held.len() {
        let parent = pose[shape.parents[i].unwrap_or(0)];
        let (at, carried, scale) = hang(parent, shape.held[i]);
        let rot = if shape.limp[i] {
            drape.droop(i, (at, carried))
        } else {
            carried
        };
        pose.push((at, rot, scale));
    }
    lift(&mut pose, &shape.own, CLEAR);
    pose
}

/// Returns `local`, a part where it hangs from its parent, carried by that parent placed at `parent`.
pub fn hang(parent: Placed, (at, rot, scale): Placed) -> Placed {
    (parent.0 + parent.1 * at, parent.1 * rot, scale)
}

impl Drape<'_> {
    /// Returns part `i` hanging from `at`, turned by `carried` as its parent carries it, swung so that
    /// its axis points `down` radians under its heading, a negative angle pointing over it.
    fn aim(&self, i: usize, (at, carried): (Vec3, Quat), down: f32) -> Quat {
        let dir = carried * self.shape.axes[i];
        let out = (at - self.middle).with_y(0.0).normalize_or_zero();
        let ahead = (dir.with_y(0.0) + out * OUT).normalize_or(Vec3::NEG_Z);
        let (angle, toward) = self.bends[i];
        let side = ahead.cross(toward).y.signum() * f32::from(u8::from(toward != Vec3::ZERO));
        let ahead = Quat::from_rotation_y(angle * side) * ahead;
        let to = ahead * down.cos() + Vec3::NEG_Y * down.sin();
        Quat::from_rotation_arc(dir, to.normalize_or(dir)) * carried
    }

    /// Returns the most radians part `i` may hang under its heading.
    fn most(&self, i: usize) -> f32 {
        match self.shape.roles[i] {
            Role::Bone(..) => DROOP,
            _ => SAG,
        }
    }

    /// Returns whether part `i` hanging from `at` turned by `rot` keeps off the ground, and leaves each
    /// limp part that hangs from it a way to keep off the ground too.
    fn clear(&self, i: usize, (at, rot): (Vec3, Quat)) -> bool {
        if lowest(&self.shape.group[i], (at, rot)) < CLEAR {
            return false;
        }
        let shape = self.shape;
        let mut kids =
            (i + 1..shape.held.len()).filter(|&c| shape.limp[c] && shape.parents[c] == Some(i));
        kids.all(|c| {
            let (base, carried, _) = hang((at, rot, Vec3::ONE), shape.held[c]);
            let most = self.most(c);
            (0..TRIES).any(|n| {
                let down = -RISE + (most + RISE) * n as f32 / (TRIES - 1) as f32;
                lowest(&shape.group[c], (base, self.aim(c, (base, carried), down))) >= CLEAR
            })
        })
    }

    /// Returns the turn of limp part `i` hanging from `at`, carried as `carried`: as far down as it
    /// keeps itself and what hangs from it off the ground, up to its most.
    fn droop(&self, i: usize, held: (Vec3, Quat)) -> Quat {
        let most = self.most(i);
        let ok = |down: f32| self.clear(i, (held.0, self.aim(i, held, down)));
        if ok(most) {
            return self.aim(i, held, most);
        }
        let (mut high, mut low) = (-RISE, most);
        for _ in 0..SEARCH {
            let mid = 0.5 * (high + low);
            if ok(mid) {
                high = mid;
            } else {
                low = mid;
            }
        }
        self.aim(i, held, high)
    }
}
