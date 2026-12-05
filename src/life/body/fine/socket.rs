//! Eye sockets: which way an eye looks out of the part it sits on, and the lids around it. Hunters
//! look forward, grazers to the side. The eyeball is smaller than the plain ball drawn from afar and
//! sunk in its socket, and the lids close on it from a brow above and a rim below.

use bevy::math::Vec3;

use super::Look;
use super::math::{ease, luma, shade, toward};
use super::sheet::Skin;
use super::tune::{BROW, DARK_FACE, EYE_SUNK, EYEBALL, LID_LINE, LID_OPEN, LID_RIM, LID_RING};
use crate::life::Guild;
use crate::life::body::{Part, PartKind};

/// Radians from the way an eye looks to the edge of its iris.
pub const IRIS: f32 = 0.64;

/// Points around an eye and its lids.
pub const AROUND: usize = 20;

/// The lid rings from the edge of the opening outwards: share of the opening, radians added, radius
/// over the radius of the eyeball, and how much the brow swells it.
const LID: [(f32, f32, f32, f32); 6] = [
    (1.0, 0.0, 1.0, 0.0),
    (1.0, 0.0, 1.1, 0.0),
    (1.0, 0.22, 1.17, 1.0),
    (0.4, 1.0, 1.13, 1.0),
    (0.0, 1.8, 1.0, 0.4),
    (0.0, 2.4, 0.8, 0.0),
];

/// How an eye sits in its socket, in the frame of the eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gaze {
    /// Middle of the eyeball.
    pub heart: Vec3,
    /// Unit direction the eye looks.
    pub axis: Vec3,
    /// Unit direction of the top of the eye, square to the axis.
    pub up: Vec3,
    /// Unit direction across the eye, square to both.
    pub side: Vec3,
    /// Radius of the eyeball in metres.
    pub radius: f32,
}

impl Gaze {
    /// Returns the point of the eyeball `angle` radians from the way it looks and `turn` radians
    /// around it from its side. The cornea bulges over the iris.
    pub fn at(&self, angle: f32, turn: f32) -> Vec3 {
        let bulge = 1.0 + 0.06 * ease(1.0 - angle / (IRIS + 0.1));
        let round = self.side * turn.cos() + self.up * turn.sin();
        self.heart + (self.axis * angle.cos() + round * angle.sin()) * self.radius * bulge
    }
}

/// Returns the radius in radians of an oval `wide` and `tall`, both half sizes, at `turn` radians
/// around from its side.
pub fn oval(wide: f32, tall: f32, turn: f32) -> f32 {
    wide * tall / ((tall * turn.cos()).powi(2) + (wide * turn.sin()).powi(2)).sqrt()
}

/// Returns the direction out of `host` at `socket`, in the frame of `host`.
fn outward(host: &Part, socket: Vec3) -> Vec3 {
    let heart = match host.shape.hangs() {
        true => Vec3::NEG_Y * 0.5 * host.size.y,
        false => Vec3::ZERO,
    };
    let half = (host.size * 0.5).max(Vec3::splat(1e-3));
    ((socket - heart) / (half * half)).normalize_or(Vec3::NEG_Z)
}

/// Returns how the eye at part `index` of the species of `look` sits: it looks out of the part it
/// sits on, turned forward on a head by the diet, most for hunters and least for grazers.
pub fn gaze(look: &Look, index: usize) -> Gaze {
    let parts = &look.species.body.parts;
    let eye = &parts[index];
    let host = eye.parent.and_then(|p| parts.get(usize::from(p)));
    let out = host.map_or(Vec3::NEG_Z, |host| outward(host, eye.socket));
    let head = host.is_some_and(|host| host.kind == PartKind::Head);
    let forward = match look.species.role.guild {
        _ if !head => 0.0,
        Guild::Hunter | Guild::Ambusher => 1.0,
        Guild::Grazer | Guild::Browser => 0.15,
        _ => 0.5,
    };
    let level = if head { 0.4 } else { 1.0 };
    let ahead = Vec3::new(out.x, level * out.y, out.z - forward).normalize_or(Vec3::NEG_Z);
    let axis = eye.rest.inverse() * ahead;
    let top = eye.rest.inverse() * Vec3::Y;
    let up = top
        .reject_from(axis)
        .normalize_or(axis.any_orthonormal_vector());
    Gaze {
        heart: -axis * EYE_SUNK * eye.size.x,
        axis,
        up,
        side: axis.cross(up),
        radius: EYEBALL * eye.size.x,
    }
}

/// Returns the rings of the lids of an eye that sits as `gaze`: from the almond opening on the
/// eyeball, over the rim and the brow, back into the part the eye sits on.
fn rings(gaze: &Gaze) -> Vec<Vec<Vec3>> {
    let ring = |&(share, more, radius, brow): &(f32, f32, f32, f32)| {
        (0..AROUND)
            .map(|i| (i as f32 + 0.5) / AROUND as f32 * std::f32::consts::TAU)
            .map(|turn| {
                let angle = share * oval(LID_OPEN.0, LID_OPEN.1, turn) + more;
                let swell = radius * (1.0 + BROW * brow * turn.sin().max(0.0));
                gaze.heart + (gaze.at(angle, turn) - gaze.heart) * swell
            })
            .collect()
    };
    LID.iter().map(ring).collect()
}

/// Adds to `skin`, the near skin of part `index` of the species of `look`, the lids of every eye that
/// sits on it, in the colours `tone` gives that part. The rim of the lids sets the eye off from the
/// face: a dark line on a pale face, a pale ring on a dark one, where a dark line would not show.
pub fn lids(look: &Look, index: usize, tone: impl Fn(Vec3, Vec3) -> [f32; 3], skin: &mut Skin) {
    let parts = &look.species.body.parts;
    for (child, eye) in parts.iter().enumerate() {
        if eye.kind != PartKind::Eye || eye.parent.map(usize::from) != Some(index) {
            continue;
        }
        let gaze = gaze(look, child);
        let mut lid = Skin::default();
        lid.tube(&rings(&gaze), look.tile);
        let first = skin.points.len();
        skin.join(&lid, (eye.socket, eye.rest));
        let heart = eye.socket + eye.rest * gaze.heart;
        let near = |p: Vec3, rim: f32| p.distance(heart) < rim * gaze.radius;
        skin.paint(first, |p, n| {
            let face = tone(p, n);
            match luma(face) < DARK_FACE {
                true if near(p, LID_RIM.1) => toward(face, 1.0 + LID_RING),
                false if near(p, LID_RIM.0) => shade(face, LID_LINE),
                _ => shade(face, 0.85),
            }
        });
        skin.mark(first, |_, _| true);
    }
}
