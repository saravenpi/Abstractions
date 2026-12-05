//! The paint of a face. A head continues the ground colour of the neck: the body pattern runs on
//! over the back of the skull and fades out before the eyes, so no stripe starts again on the face.
//! The face then wears its own marks: the mask of the points on the muzzle, a ring or spectacles
//! around the eyes, a blaze or a pale muzzle, a dark mouth line, and a nose pad or a bill where the
//! kin has one. The chin and the throat are pale, as the region paint makes them.

use bevy::math::Vec3;

use super::Look;
use super::coat::{Coat, Cover};
use super::math::{ease, mix, shade, toward};
use super::skull::Skull;
use super::tune::{
    BILL, BILL_LONG, BLAZE, CORNER, EYE_CLEAR, EYE_RING, FACE_STYLES, GAPE, LIP_ZONE, LIPS, MASK,
    MASK_POINTS, NOSE, PAD, PALE_MUZZLE, PATTERN,
};
use super::zone::Motif;
use crate::life::body::head::{Nose, beaked, jawed};
use crate::life::body::{Part, PartKind};

/// The paint of the head of one species.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mask {
    /// The skull the face lies on.
    skull: Skull,
    /// The coat of the head without its points and without the body pattern.
    plain: Coat,
    /// The coat of the head without its points.
    worn: Coat,
    /// Share of brightness the points of the species lose.
    points: f32,
    /// True when the head is covered by a hide, which wears marks.
    hide: bool,
    /// The dice that pick the marks of the face, from 0 to 1.
    style: f32,
    /// Where the right eye sits in the frame of the head, and its radius in metres.
    eye: Option<(Vec3, f32)>,
    /// Share along the head at which the mouth line ends, 0 for a head whose mouth is a beak.
    gape: f32,
}

impl Mask {
    /// Returns the paint of the head at part `index` of the species of `look`, whose coat is `coat`.
    pub fn of(look: &Look, index: usize, coat: &Coat) -> Self {
        let parts = &look.species.body.parts;
        let guild = look.species.role.guild;
        let skull = Skull::of(&parts[index], guild);
        let on = |p: &&Part| p.parent.map(usize::from) == Some(index);
        let eye = parts
            .iter()
            .filter(on)
            .find(|p| p.kind == PartKind::Eye && p.side == 1);
        let (mut plain, mut worn) = (*coat, *coat);
        (plain.genes.points, worn.genes.points) = (0.0, 0.0);
        plain.genes.motif = Motif::Plain;
        let open = match jawed(guild) {
            true => 1.0,
            false => GAPE,
        };
        Self {
            skull,
            plain,
            worn,
            points: coat.genes.points,
            hide: matches!(coat.cover, Cover::Fur | Cover::Scales | Cover::Skin),
            style: look.roll(0xFACE),
            eye: eye.map(|e| (e.socket, 0.5 * e.size.x)),
            gape: open * skull.face.muzzle * f32::from(u8::from(!beaked(guild))),
        }
    }

    /// Returns the colour of the head at `p` in its frame, where the surface faces `normal`.
    pub fn tone(&self, p: Vec3, normal: Vec3) -> [f32; 3] {
        let t = 0.5 * (p.z / self.skull.half.z.max(1e-4) + 1.0);
        let base = match self.hide {
            true => self.marks(self.ground(p, normal, t), (p, normal), t),
            false => self.worn.tone(p, normal),
        };
        self.mouth(base, p, t)
    }

    /// Returns the ground of the face at `p` facing `normal`, at the share `t` of the length of the
    /// head: the plain coat, the body pattern coming in over the back of the skull, and the mask of
    /// the points on the muzzle, fading out behind the eyes.
    fn ground(&self, p: Vec3, normal: Vec3, t: f32) -> [f32; 3] {
        let eye = self.skull.face.muzzle;
        let patterned = ease((t - eye - PATTERN.0) / PATTERN.1);
        let base = mix(
            self.plain.tone(p, normal),
            self.worn.tone(p, normal),
            patterned,
        );
        let front = 1.0 - ease((t - eye) / MASK);
        toward(base, 1.0 - self.points * MASK_POINTS * front)
    }

    /// Returns `colour` at `p` facing `normal`, at the share `t` of the length of the head, with the
    /// marks the dice of the species give its face.
    fn marks(&self, colour: [f32; 3], (p, normal): (Vec3, Vec3), t: f32) -> [f32; 3] {
        let (face, half) = (&self.skull.face, self.skull.half);
        let right = Vec3::new(p.x.abs(), p.y, p.z);
        let ring = self.eye.map_or(0.0, |(at, radius)| {
            1.0 - ease((right.distance(at) - radius) / radius.max(1e-4))
        });
        let middle = ease(1.0 - p.x.abs() / (BLAZE.1 * half.x).max(1e-4)) * ease(normal.y / 0.3);
        let blaze = middle * (1.0 - ease((t - face.muzzle - 0.2) / 0.1));
        let snout = 1.0 - ease((t - 0.5 * face.muzzle) / (0.4 * face.muzzle));
        match self.style {
            s if s < FACE_STYLES[0] => toward(colour, 1.0 - EYE_RING * ring),
            s if s < FACE_STYLES[1] => toward(colour, 1.0 + EYE_RING * ring),
            s if s < FACE_STYLES[2] => toward(colour, 1.0 + BLAZE.0 * blaze),
            s if s < FACE_STYLES[3] => toward(colour, 1.0 + PALE_MUZZLE * snout),
            _ => colour,
        }
    }

    /// Returns `colour` at `p`, at the share `t` of the length of the head, with what the mouth and
    /// the nose add: a nose pad or a bill, lips a little darker than the muzzle, and the dark mouth
    /// line between them, which widens into the corner of the mouth where it ends. A head whose
    /// mouth is a beak has none of them.
    fn mouth(&self, colour: [f32; 3], p: Vec3, t: f32) -> [f32; 3] {
        if self.gape <= 0.0 {
            return colour;
        }
        let (face, half) = (&self.skull.face, self.skull.half);
        let lips = face.lips(t) * half.y;
        let band = LIPS.0 * (lips - face.chin(t) * half.y).max(1e-4);
        let (share, paint) = self.nose(p, t);
        let nosed = mix(colour, paint, share);
        let end = 1.0 - ease((t - self.gape) / 0.04);
        let corner = 1.0 - ease((t - self.gape).abs() / CORNER.0);
        let off = (p.y - lips).abs() / (band * (1.0 + CORNER.1 * corner));
        let (line, flesh) = (1.0 - ease(off), 1.0 - ease(off / LIP_ZONE.0));
        shade(
            nosed,
            (1.0 - LIPS.1 * line * end) * (1.0 - LIP_ZONE.1 * flesh * end),
        )
    }

    /// Returns how much of the head at `p`, at the share `t` of its length, is a nose pad or a
    /// bill, from 0 to 1, and the colour of that pad or bill. A head whose mouth is a beak has
    /// neither.
    fn nose(&self, p: Vec3, t: f32) -> (f32, [f32; 3]) {
        let (face, half) = (&self.skull.face, self.skull.half);
        if self.gape <= 0.0 {
            return (0.0, NOSE);
        }
        match face.shape.nose {
            Nose::Pad => {
                let over = f32::from(u8::from(p.y > face.lips(t) * half.y));
                (over * (1.0 - ease((t - PAD.0) / PAD.1)), NOSE)
            }
            Nose::Bill => (
                1.0 - ease((t - BILL_LONG.0 * face.muzzle) / BILL_LONG.1),
                BILL,
            ),
            Nose::Bare => (0.0, NOSE),
        }
    }

    /// Returns true when the head at `p` in its frame is bare of its hide: more nose pad or bill
    /// than coat, or the rim of skin about an eye, where no fur grows, so no lock of it hangs over
    /// the eye.
    pub fn bare(&self, p: Vec3) -> bool {
        let t = 0.5 * (p.z / self.skull.half.z.max(1e-4) + 1.0);
        let right = Vec3::new(p.x.abs(), p.y, p.z);
        let rim = |(at, radius): (Vec3, f32)| right.distance(at) < EYE_CLEAR * radius;
        self.nose(p, t).0 > 0.5 || self.eye.is_some_and(rim)
    }
}
