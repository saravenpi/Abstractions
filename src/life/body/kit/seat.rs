//! Seating parts: whatever is not a limb is set inside the part it grows from, so nothing hangs in the
//! air beside it. An eye, a horn, a beak, a feeler, a plate, a frill or a tentacle is given a socket by
//! its builder as a share of the size of its host, and the drawn host is smaller than its size in
//! places: a ball is cut flat between a few rings, and a skull narrows to its muzzle. A socket that
//! lies too shallow is moved straight towards the core of its host until it holds.
//!
//! The host is measured as it is drawn. From afar it is the plain shape of `shape`, which is convex,
//! so the depth of a point is its distance to the nearest face. A head is also its near skull. Limbs
//! are seated in `sink` and `leg`, which keep the reach of a leg.

use bevy::math::Vec3;

use crate::life::Guild;
use crate::life::body::fine::skull::Skull;
use crate::life::body::shape::geometry;
use crate::life::body::sink::core;
use crate::life::body::{Face, Part, PartKind, ShapeKind, ridge, sail};

/// Steps of the search for the place where a socket holds.
const STEPS: u32 = 20;

/// Share of its length a fan is sunk at its root.
const FAN: f32 = 0.1;

/// Share of the thickness of its base a sail is sunk along its whole base, which lies on the body.
const SAIL: f32 = 0.25;

/// Share of the height of its tallest blade a row of spines or plates is sunk, so no base shows.
const ROW: f32 = 0.22;

/// Share of its smallest extent a ball or a block is sunk at its middle.
const ROUND: f32 = 0.1;

/// A part as it is drawn, to seat others in.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    /// The flat faces of its plain shape, in its frame. A fan has none: it holds nothing.
    faces: Vec<Face>,
    /// Its near skull, for a head.
    skull: Option<Skull>,
}

impl Solid {
    /// Returns `part` as it is drawn on a species that eats as `guild`, which shapes its skull.
    pub fn of(part: &Part, guild: Guild) -> Self {
        let faces = match part.shape {
            ShapeKind::Fan => Vec::new(),
            _ => geometry(part).faces,
        };
        let skull = (part.kind == PartKind::Head).then(|| Skull::of(part, guild));
        Self { faces, skull }
    }

    /// Returns the middle of the near skull of a head at the place of `socket` along it, when it
    /// lies `hold` metres deep: a socket pulled there keeps its place along the head, so a tusk or
    /// a nasal horn stays on the muzzle instead of sliding back into the cheek toward the middle of
    /// the head. Nothing for a part that is not a head, or where the skull is thinner than that.
    fn toward(&self, socket: Vec3, hold: f32) -> Option<Vec3> {
        let skull = self.skull?;
        let t = 0.5 * (socket.z / skull.half.z.max(1e-4) + 1.0);
        let heart = skull.upper(t.clamp(0.0, 1.0)).0;
        (self.depth(heart) >= hold).then_some(heart)
    }

    /// Returns how deep in metres point `p` of the frame of the part lies inside it at every level of
    /// detail, negative outside. A ball of that radius about `p` lies inside the plain shape.
    pub fn depth(&self, p: Vec3) -> f32 {
        if self.faces.is_empty() {
            return -1.0;
        }
        let under = |face: &Face| face.normal.dot(face.corners[0] - p);
        let plain = self.faces.iter().map(under).fold(f32::MAX, f32::min);
        self.skull.map_or(plain, |skull| plain.min(skull.depth(p)))
    }
}

/// Returns how deep in metres the socket of `part` must lie inside what it grows from. A spike has a
/// flat open base, so its whole base ring goes under the surface. A taper closes with a dome and
/// needs half its root radius. A fan is rooted by a share of its length, a sail by a share of its
/// thickness, since its whole base lies along the body, and a ball or a block bulges
/// out from a middle just under the surface.
pub fn hold(part: &Part) -> f32 {
    let size = part.size;
    match part.shape {
        ShapeKind::Spike => 0.5 * size.x.max(size.z),
        ShapeKind::Taper => 0.25 * size.x.min(size.z),
        ShapeKind::Fan if sail::is(part) => SAIL * size.x,
        ShapeKind::Fan if ridge::is(part) => ROW * size.y,
        ShapeKind::Fan => FAN * size.y,
        ShapeKind::Ball | ShapeKind::Block => ROUND * size.min_element(),
    }
}

/// Returns `socket` moved straight towards `core` until it lies `hold` metres deep by `depth`, or as
/// deep as `core` when the host is thinner than that there. A socket that holds already stays where
/// it is.
fn seat(depth: impl Fn(Vec3) -> f32, core: Vec3, socket: Vec3, hold: f32) -> Vec3 {
    let want = hold.min(depth(core));
    if want <= 0.0 || depth(socket) >= want {
        return socket;
    }
    let (mut inside, mut outside) = (0.0_f32, 1.0_f32);
    for _ in 0..STEPS {
        let t = 0.5 * (inside + outside);
        match depth(core + (socket - core) * t) >= want {
            true => inside = t,
            false => outside = t,
        }
    }
    core + (socket - core) * inside
}

/// Returns the socket of `part` seated in `host`, on a species that eats as `guild`. A socket on the
/// core of its host is a joint of a chain or of a leg, or a head on the end of its neck, and stays.
/// On a head a socket is pulled toward the middle of the skull where it stands along the head.
/// One of a pair, `twin`, is seated where its mirror image holds too: a host is drawn from flat
/// faces that are not the same on both sides, so a socket that just holds on the right could hang a
/// hair out on the left.
pub fn seated(host: &Part, part: &Part, guild: Guild, twin: bool) -> Vec3 {
    let core = core(host, part.socket);
    if core == part.socket {
        return part.socket;
    }
    let solid = Solid::of(host, guild);
    let flip = Vec3::new(-1.0, 1.0, 1.0);
    let depth = |p: Vec3| match twin {
        true => solid.depth(p).min(solid.depth(p * flip)),
        false => solid.depth(p),
    };
    let held = hold(part);
    let core = solid.toward(part.socket, held).unwrap_or(core);
    seat(depth, core, part.socket, held)
}
