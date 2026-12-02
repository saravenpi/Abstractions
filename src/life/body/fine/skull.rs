//! Skulls: a head lofted from its muzzle to the back of its skull, shaped by the diet. A hunter has a
//! wedge with a raised snout over its lower jaw, a grazer a deep square muzzle, a browser a slender
//! one, the others a round head. The head lies along Z with its muzzle towards -Z, as in the body.

use bevy::math::{Vec2, Vec3};

use super::Look;
use super::coat::Coat;
use super::fur::grow;
use super::math::{ease, lerp};
use super::pipe::oval;
use super::sheet::Skin;
use super::snout;
use crate::life::Guild;
use crate::life::body::{PartKind, ShapeKind};

/// Share of the length of a skull, from the muzzle, where it is widest.
const PEAK: f32 = 0.62;

/// Shares of the length of a skull at which its rings stand, the muzzle first.
const ROWS: [f32; 14] = [
    0.0, 0.02, 0.06, 0.12, 0.2, 0.3, 0.4, 0.5, 0.62, 0.74, 0.85, 0.92, 0.97, 1.0,
];

/// Points around a skull.
const AROUND: usize = 20;

/// The outline of a skull.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skull {
    /// Half extents of the head in metres.
    pub half: Vec3,
    /// Width and height of the muzzle over those of the head, and how far it is raised, in half
    /// heights of the head.
    muzzle: [f32; 3],
    /// How square its rings are: 2 is round.
    power: f32,
}

impl Skull {
    /// Returns the skull of a head of extent `size` for a species that eats as `guild`.
    pub fn of(guild: Guild, size: Vec3) -> Self {
        let (muzzle, power) = match guild {
            Guild::Hunter | Guild::Ambusher => ([0.5, 0.42, 0.18], 2.6),
            Guild::Grazer => ([0.72, 0.8, -0.12], 3.2),
            Guild::Browser => ([0.5, 0.55, -0.1], 2.3),
            _ => ([0.7, 0.7, 0.0], 2.0),
        };
        Self {
            half: size * 0.5,
            muzzle,
            power,
        }
    }

    /// Returns the middle and the half width and half height of the ring at the share `t` of the
    /// length, 0 at the muzzle. Both ends close round.
    fn section(&self, t: f32) -> (Vec3, Vec2) {
        let grown = ease(t / PEAK);
        let back = 1.0 - 0.16 * ease((t - PEAK) / (1.0 - PEAK));
        let end = (t.min(1.0 - t) / 0.15).clamp(0.0, 1.0);
        let cap = (1.0 - (1.0 - end).powi(2)).max(0.0).sqrt();
        let wide = lerp(self.muzzle[0], 1.0, grown) * back * cap;
        let tall = lerp(self.muzzle[1], 1.0, grown) * back * cap;
        let lift = self.muzzle[2] * (1.0 - grown) * self.half.y;
        let heart = Vec3::new(0.0, lift, (2.0 * t - 1.0) * self.half.z);
        (heart, Vec2::new(wide * self.half.x, tall * self.half.y))
    }

    /// Returns the point of the surface at the share `t` of the length and `turn` radians around the
    /// ring from the right side, a quarter turn being the top.
    pub fn at(&self, t: f32, turn: f32) -> Vec3 {
        let (heart, half) = self.section(t);
        let curve = |v: f32| v.signum() * v.abs().powf(2.0 / self.power);
        heart + Vec3::new(half.x * curve(turn.cos()), half.y * curve(turn.sin()), 0.0)
    }

    /// Returns how full the skull is at `p`, in the frame of the head: 1 on its middle line, 0 on its
    /// surface, negative outside it.
    fn fill(&self, p: Vec3) -> f32 {
        let t = (0.5 * (p.z / self.half.z.max(1e-4) + 1.0)).clamp(0.0, 1.0);
        let (heart, half) = self.section(t);
        let half = half.max(Vec2::splat(1e-5));
        let wide = ((p.x - heart.x).abs() / half.x).powf(self.power);
        let tall = ((p.y - heart.y).abs() / half.y).powf(self.power);
        1.0 - (wide + tall).powf(1.0 / self.power)
    }

    /// Returns about how deep in metres `p` lies under the surface of the skull, in the frame of the
    /// head, negative outside it: how full the skull is there over how fast that falls. What grows
    /// from a head is seated with it, so a horn, an eye or a beak holds on the near skull as well as
    /// on the plain head drawn from afar.
    pub fn depth(&self, p: Vec3) -> f32 {
        let step = 0.01 * self.half.min_element().max(1e-4);
        let fall =
            |axis: Vec3| (self.fill(p + axis * step) - self.fill(p - axis * step)) / (2.0 * step);
        let slope = Vec3::new(fall(Vec3::X), fall(Vec3::Y), fall(Vec3::Z)).length();
        self.fill(p) / slope.max(1.0 / self.half.max_element().max(1e-4))
    }

    /// Returns the rings of the skull, the muzzle first.
    fn rings(&self) -> Vec<Vec<Vec3>> {
        let ring = |&t: &f32| {
            let (heart, half) = self.section(t);
            let axes = [Vec3::X * half.x, Vec3::Y * half.y];
            oval(AROUND, heart, axes, self.power)
        };
        ROWS.iter().map(ring).collect()
    }
}

/// Returns the near skin of the head at part `index` of the species of `look`: its skull in the
/// colours of `coat`, then what its mouth shows. Over a lower jaw it bares upper teeth, under a beak
/// it shows nothing, and any other head has lips. Every head but a beaked one has nostrils.
pub fn head(look: &Look, index: usize, coat: &Coat) -> Skin {
    let parts = &look.species.body.parts;
    let skull = Skull::of(look.species.role.guild, parts[index].size);
    let mut skin = Skin::default();
    let first = skin.tube(&skull.rings(), coat.tile(look));
    skin.paint(first, |p, n| coat.tone(p, n));
    if coat.furred() {
        grow(&mut skin, look, &parts[index], coat.up);
    }
    let jaws = parts
        .iter()
        .filter(|p| p.kind == PartKind::Jaw && p.parent.map(usize::from) == Some(index));
    let jaw = jaws.map(|p| p.shape).next();
    match jaw {
        Some(ShapeKind::Spike) => return skin,
        Some(ShapeKind::Taper) => snout::fangs(&skull, look, &mut skin),
        _ => snout::lips(&skull, look, coat, &mut skin),
    }
    snout::nostrils(&skull, look, &mut skin);
    skin
}
