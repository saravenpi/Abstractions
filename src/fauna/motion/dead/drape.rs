//! A dead body lying on level ground: rolled about its length, its torso resting on the ground, and
//! every limp part hanging from where its parent holds it as low as the ground lets it, turned out
//! from the torso, the legs spread and folded at their joints and the neck and the tail curled. The
//! limbs are laid lowest first and none goes into the torso or a limb laid before it: each turns at
//! its own joint until it rests on what is under it.

use bevy::math::{Quat, Vec3};

use super::super::frame::Role;
use super::super::pose::Placed;
use super::hull::{Shape, lowest};
use super::lift;
use super::pick::{bends, hang, order};
use super::pill::{push, worst};
use super::tune::{CLEAR, DROOP, OUT, RISE, SAG, SEARCH, TRIES, TWISTS};
use crate::life::body::Body;

/// The parts a limb keeps out of: the pose so far and the bit set of the parts laid in it, or none
/// when the limbs may still go into each other.
type Near<'a> = Option<(&'a [Placed], u64)>;

/// How the limp parts of one body hang.
struct Drape<'a> {
    /// The shape of the body.
    shape: &'a Shape,
    /// Radians each part turns its heading by, and the way it turns toward.
    bends: Vec<(f32, Vec3)>,
    /// The middle of the torso as it lies.
    middle: Vec3,
}

/// Returns the body of `body` with the shape `shape` lying dead on level ground, rolled by `roll`
/// radians about its length, its joints bent as the key `key` draws: every part in the body frame, on
/// the ground or over it, and no limb in another.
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
    let root = (middle, turn, scale);
    let plain: Vec<usize> = (0..shape.held.len()).collect();
    let first = drape.lay(root, &plain, false);
    let mut pose = drape.lay(root, &order(shape, &first), true);
    lift(&mut pose, &shape.own, CLEAR);
    pose
}

impl Drape<'_> {
    /// Returns every part laid in `order` from the torso placed at `root`, each limb keeping out of
    /// the parts laid before it when `crowd` says so.
    fn lay(&self, root: Placed, order: &[usize], crowd: bool) -> Vec<Placed> {
        let mut pose = vec![root; self.shape.held.len()];
        let mut done = 1u64;
        for &i in order.iter().filter(|&&i| i > 0) {
            let parent = pose[self.shape.parents[i].unwrap_or(0)];
            let (at, carried, scale) = hang(parent, self.shape.held[i]);
            let rot = if self.shape.limp[i] {
                self.droop(i, (at, carried), crowd.then_some((pose.as_slice(), done)))
            } else {
                carried
            };
            pose[i] = (at, rot, scale);
            done |= 1u64.checked_shl(i as u32).unwrap_or(0);
        }
        pose
    }

    /// Returns part `i` hanging from `at`, turned by `carried` as its parent carries it, swung so that
    /// its axis points `down` radians under its heading, a negative angle pointing over it, its heading
    /// turned `twist` radians about the vertical past its bend. A knee only twists further the way it
    /// folds: a twist the other way undid the fold, and the leg lay straight. A part that already points
    /// level follows the way out from the middle of the torso only by the square of how level that way
    /// is: a hip of the lower side of a body on its side lies almost under that middle, and a full way
    /// out pulled its leg back under the body. A part that hangs straight down follows it fully: the
    /// legs of a body on its belly splay to their own sides instead of both leaning the way it rolled.
    fn aim(&self, i: usize, (at, carried): (Vec3, Quat), (down, twist): (f32, f32)) -> Quat {
        let dir = carried * self.shape.axes[i];
        let level = (at - self.middle).normalize_or_zero().with_y(0.0);
        let flat = dir.with_y(0.0).length();
        let out = level.normalize_or_zero() * (1.0 + flat * (level.length_squared() - 1.0));
        let ahead = (dir.with_y(0.0) + out * OUT).normalize_or(Vec3::NEG_Z);
        let (angle, toward) = self.bends[i];
        let side = ahead.cross(toward).y.signum() * f32::from(u8::from(toward != Vec3::ZERO));
        let knee = matches!(self.shape.roles[i], Role::Bone(_, bone) if bone > 0) && angle > 0.0;
        let twist = [twist, twist.abs() * side][usize::from(knee)];
        let ahead = Quat::from_rotation_y(angle * side + twist) * ahead;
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
    /// limp part that hangs from it a way to keep off the ground and out of the parts of `near` too: a
    /// thigh laid so that every way of its shin went into the leg under it left the shin in that leg.
    /// Only a leg bone may turn up to make room: a neck link that tilted up held the head off the ground.
    fn clear(&self, i: usize, (at, rot): (Vec3, Quat), near: Near) -> bool {
        if lowest(&self.shape.group[i], (at, rot)) < CLEAR {
            return false;
        }
        let shape = self.shape;
        let mut kids =
            (i + 1..shape.held.len()).filter(|&c| shape.limp[c] && shape.parents[c] == Some(i));
        kids.all(|c| {
            let (base, carried, _) = hang((at, rot, Vec3::ONE), shape.held[c]);
            let most = self.most(c);
            let least = if matches!(shape.roles[c], Role::Bone(..)) {
                -RISE
            } else {
                0.0
            };
            (0..TRIES).any(|n| {
                let down = least + (most - least) * n as f32 / (TRIES - 1) as f32;
                let rot = self.aim(c, (base, carried), (down, 0.0));
                let free = near.is_none_or(|n| worst(shape, c, (base, rot), n).is_none());
                free && lowest(&shape.group[c], (base, rot)) >= CLEAR
            })
        })
    }

    /// Returns the turn of limp part `i` hanging from `held`, its heading turned by `twist`, as far
    /// down as it keeps itself and what hangs from it off the ground and out of the parts of `near`,
    /// or none when even its highest turn does not.
    fn search(&self, i: usize, held: (Vec3, Quat), (twist, near): (f32, Near)) -> Option<Quat> {
        let aim = |down: f32| self.aim(i, held, (down, twist));
        let ok = |down: f32| {
            let rot = aim(down);
            let free = near.is_none_or(|n| worst(self.shape, i, (held.0, rot), n).is_none());
            free && self.clear(i, (held.0, rot), near)
        };
        let most = self.most(i);
        if ok(most) {
            return Some(aim(most));
        }
        if !ok(-RISE) {
            return None;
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
        Some(aim(high))
    }

    /// Returns the turn of limp part `i` hanging from `held`: the first twist of [`TWISTS`] that keeps
    /// it off the ground and out of the parts of `near`, else as low as the ground lets it and then
    /// pushed out of what it went into.
    fn droop(&self, i: usize, held: (Vec3, Quat), near: Near) -> Quat {
        let found = TWISTS
            .iter()
            .find_map(|&twist| self.search(i, held, (twist, near)));
        let rot = found
            .or_else(|| self.search(i, held, (0.0, None)))
            .unwrap_or_else(|| self.aim(i, held, (-RISE, 0.0)));
        near.map_or(rot, |n| push(self.shape, i, (held.0, rot), n))
    }
}
