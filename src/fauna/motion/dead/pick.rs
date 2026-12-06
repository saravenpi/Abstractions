//! What the key of a carcass picks and the order its parts are laid in: the side it rolls onto, how
//! far each joint bends, how the legs of one side spread, and the limbs laid lowest first, so a limb
//! on the upper side comes to rest on those under it.

use bevy::math::{Quat, Vec3};

use super::super::frame::Role;
use super::super::pose::Placed;
use super::hull::Shape;
use super::tune::{BELLY, BEND_LEAST, BROAD, CURL, KNEE, MANY, SIDE, SPREAD};
use crate::life::body::Body;
use crate::universe::hash::{Rng, child};

/// Salt of the bends of the joints of a carcass, drawn from its key.
const BEND_KEY: u64 = 0xBE9D;

/// Returns the radians a body of `body` with the shape `shape` rolls about its length to lie on its
/// belly first, then to lie as it stays: on its side, or on its belly when it has many legs or a torso
/// too broad to roll onto. The key of the carcass, `key`, picks the side.
pub fn rolls(body: &Body, shape: &Shape, key: u64) -> (f32, f32) {
    let side = if key & 1 == 0 { 1.0 } else { -1.0 };
    let turn = shape.held.first().map_or(Quat::IDENTITY, |h| h.1);
    let span = |axis: Vec3| {
        let along = shape.group.first().into_iter().flatten();
        let along = along.map(|&p| (turn * p).dot(axis));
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

/// Returns how bone `bone` of a leg of rank `rank`, among ranks whose middle is `mid`, turns its
/// heading and toward which way: the first bone spreads ahead for a front leg and back for a hind leg,
/// a leg of the middle rank or of a body with one rank ahead on its `side` -1 and back on 1, and each
/// other bone folds by `share` of [`KNEE`], toward the tail for a front leg, toward the head else.
fn leg(bone: u8, (rank, mid, side): (f32, f32, f32), share: f32) -> (f32, Vec3) {
    if bone == 0 {
        let lean = match (rank - mid) / mid.max(0.5) {
            0.0 => side,
            lean => lean,
        };
        let way = if lean < 0.0 { Vec3::NEG_Z } else { Vec3::Z };
        return (SPREAD * lean.abs().min(1.0), way);
    }
    let way = if rank < 0.5 { Vec3::Z } else { Vec3::NEG_Z };
    (KNEE * share, way)
}

/// Returns how each part of `body` with the shape `shape` turns its heading as it lies, and toward
/// which way: the leg bones as [`leg`] says, each link past the first curling toward `back`, the back
/// of the body; by how much the key `key` draws.
pub fn bends(body: &Body, shape: &Shape, (key, back): (u64, Vec3)) -> Vec<(f32, Vec3)> {
    let mut rng = Rng::new(child(key, BEND_KEY));
    let mut share = move || BEND_LEAST + (1.0 - BEND_LEAST) * rng.unit() as f32;
    let ranks = body.legs.iter().map(|l| f32::from(l.rank));
    let mid = 0.5 * ranks.fold(0.0, f32::max);
    let bend = |role: &Role| match *role {
        Role::Bone(index, bone) => {
            let of = body.legs.get(usize::from(index));
            let rank = of.map_or(0.0, |l| f32::from(l.rank));
            let side = of.map_or(0.0, |l| f32::from(l.side));
            leg(bone, (rank, mid, side), share())
        }
        Role::Link(_, joint) if joint > 0 => (CURL * share(), back),
        _ => (0.0, Vec3::ZERO),
    };
    shape.roles.iter().map(bend).collect()
}

/// Returns the order the parts of `shape` are laid in, from `first`, where they hang before they keep
/// clear of each other: the torso and what rides on it, then each limb from the one whose joint is
/// lowest, every part after the part it hangs from.
pub fn order(shape: &Shape, first: &[Placed]) -> Vec<usize> {
    let n = first.len();
    let mut key = vec![f32::NEG_INFINITY; n];
    for i in 1..n {
        let p = shape.parents[i].unwrap_or(0);
        let top = shape.limp[i] && !shape.limp[p];
        key[i] = if top {
            first[i].0.y.max(key[p])
        } else {
            key[p]
        };
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| key[a].total_cmp(&key[b]).then(a.cmp(&b)));
    order
}

/// Returns `local`, a part where it hangs from its parent, carried by that parent placed at `parent`.
pub fn hang(parent: Placed, (at, rot, scale): Placed) -> Placed {
    (parent.0 + parent.1 * at, parent.1 * rot, scale)
}
