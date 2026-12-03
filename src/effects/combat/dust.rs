//! What a shock of the ground throws up: billows of dust that roll out along its ground and rise, a
//! low fast skirt of it at the ring of a stomp, a mist of spit from a splash, drops of spray from a
//! shock in water, and chunks of the ground that tumble out and settle. The dust and the mist are soft
//! sprites, the chunks and the drops flecks; every one is rolled from a key, so no two fly alike.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::tune::{
    BILLOW_ALPHA, BILLOW_LIFE, BILLOW_SIZE, BILLOW_SPEED, BILLOWS, CHUNK, CHUNK_SPEED, DEBRIS,
    MIST, SKIRT, SKIRT_LOOK, SPRAY,
};
use super::{Quake, Shock};
use crate::condition::luck;
use crate::effects::{Fling, Look, Puff};

/// How one shock throws its dust: how many billows, their radius, speed and life, and its skirt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Billows {
    /// Billows of dust.
    pub count: usize,
    /// Radius in metres of the largest.
    pub radius: f32,
    /// Metres per second the fastest rolls out at.
    pub speed: f32,
    /// Seconds the longest lives.
    pub life: f32,
    /// Puffs of its skirt.
    pub skirt: usize,
}

/// Returns a point of the ground of `quake` and its unit up: the plane it names, else the plane
/// through its place across its up.
pub fn plane(quake: &Quake) -> (Vec3, Vec3) {
    let (at, up) = quake.ground.unwrap_or((quake.at, quake.up));
    (at, up.normalize_or(Vec3::Y))
}

/// Returns how `quake` throws its dust: a few small billows for a footfall, many large ones and a
/// skirt for a stomp or a blast, a little mist for a splash, all growing with its reach.
pub fn billows(quake: &Quake) -> Billows {
    let reach = quake.size.max(0.0);
    let rank = usize::from(matches!(quake.shock, Shock::Stomp | Shock::Blast));
    let ((least, most), (share, small, large)) = (BILLOWS[rank], BILLOW_SIZE[rank]);
    let mist = quake.shock == Shock::Splash;
    Billows {
        count: if mist {
            MIST.0
        } else {
            (least + reach / 3.0).clamp(least, most) as usize
        },
        radius: if mist {
            MIST.1 * reach
        } else {
            (share * reach).clamp(small, large)
        },
        speed: BILLOW_SPEED * reach.sqrt() * if mist { 0.3 } else { 1.0 },
        life: if mist { MIST.2 } else { BILLOW_LIFE[rank] },
        skirt: if rank == 1 { SKIRT } else { 0 },
    }
}

/// Returns billow `i` of `quake`, thrown as `look` says in linear RGB `tint` at opacity `alpha`,
/// rolled by `key`: out round its place along its ground and a little up, swelling as it goes. The
/// puffs of its skirt (`i` past the billows) are smaller, faster, lower and shorter lived.
pub fn billow(
    quake: &Quake,
    (look, i, key): (&Billows, usize, u32),
    (tint, alpha): ([f32; 3], f32),
) -> Puff {
    let roll = |salt: u32| luck(key ^ (i as u32).wrapping_mul(0x9e37) ^ salt);
    let (point, up) = plane(quake);
    let (u, v) = up.any_orthonormal_pair();
    let skirt = i >= look.count;
    let (size, quick, long) = if skirt { SKIRT_LOOK } else { (1.0, 1.0, 1.0) };
    let n = if skirt { look.skirt } else { look.count }.max(1) as f32;
    let angle = TAU * (i as f32 + roll(1)) / n;
    let way = u * angle.cos() + v * angle.sin();
    let radius = look.radius * size * (0.7 + 0.3 * roll(2));
    let rise = if skirt { 0.0 } else { 0.25 * roll(3) };
    let shade = 0.9 + 0.2 * roll(4);
    Puff {
        at: point + way * radius * 0.6 + up * radius * 0.5,
        velocity: (way + up * rise) * look.speed * quick * (0.6 + 0.6 * roll(5)),
        radius,
        grow: 0.8 * radius,
        life: look.life * long * (0.5 + 0.5 * roll(6)),
        colour: tint.map(|c| (c * shade).min(1.0)),
        alpha: alpha * (0.8 + 0.2 * roll(7)),
        ground: (point, up),
        look: Look::Gas,
    }
}

/// Sends every billow and skirt puff of `quake` to `out`, in linear RGB `tint`, rolled by `key`: dust
/// on dry ground, spray in water.
pub fn raise(quake: &Quake, (key, tint, wet): (u32, [f32; 3], bool), out: &mut impl FnMut(Puff)) {
    let look = billows(quake);
    let alpha = if wet { BILLOW_ALPHA.1 } else { BILLOW_ALPHA.0 };
    for i in 0..look.count + look.skirt {
        out(billow(quake, (&look, i, key), (tint, alpha)));
    }
}

/// Returns chunk `i` of the [`DEBRIS`] a stomp of `quake` throws, rolled by `key`: out round its
/// place and up, the size and the speed growing with its reach, in the colour of its ground, landing
/// on the ground the shock names.
pub fn chunk(quake: &Quake, i: usize, key: u32) -> Fling {
    let roll = |salt: u32| luck(key ^ (i as u32).wrapping_mul(0x9e37) ^ salt);
    let (point, up) = plane(quake);
    let (u, v) = up.any_orthonormal_pair();
    let angle = TAU * (i as f32 + roll(1)) / DEBRIS as f32;
    let way = (u * angle.cos() + v * angle.sin() + up * (1.0 + roll(2))).normalize_or(up);
    let reach = quake.size.max(0.1).sqrt();
    Fling {
        at: point + up * 0.1,
        velocity: way * CHUNK_SPEED * reach * (0.6 + 0.6 * roll(3)),
        radius: CHUNK * reach * (0.5 + 0.5 * roll(4)),
        colour: quake.colour.map(|c| c * 0.7),
        wet: false,
        tag: None,
        ground: quake.ground,
    }
}

/// Returns drop `i` of the [`SPRAY`] a shock of `quake` in water throws, of linear RGB `water`, rolled
/// by `key`: steeply up and a little out.
pub fn spray(quake: &Quake, (i, key): (usize, u32), water: [f32; 3]) -> Fling {
    let roll = |salt: u32| luck(key ^ (i as u32).wrapping_mul(0x85eb) ^ salt);
    let (point, up) = plane(quake);
    let (u, v) = up.any_orthonormal_pair();
    let angle = TAU * (i as f32 + roll(1)) / SPRAY.0 as f32;
    let way = (u * angle.cos() + v * angle.sin()) * 0.5 * roll(2) + up;
    let reach = quake.size.max(0.1).sqrt();
    Fling {
        at: point + up * 0.05,
        velocity: way.normalize_or(up) * SPRAY.2 * reach * (0.6 + 0.6 * roll(3)),
        radius: SPRAY.1 * reach * (0.4 + 0.6 * roll(4)),
        colour: water,
        wet: true,
        tag: None,
        ground: quake.ground,
    }
}
