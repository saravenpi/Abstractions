//! The leaf tiles: for each, where there is leaf and how high its surface stands, from 0 to 1. A tile runs
//! from the foot of its twig at `x` 0 to its tip at `x` 1, with the twig along the middle of `y`.

use std::f32::consts::{PI, TAU};

use bevy::math::Vec2;

use super::atlas::Leaf;

/// Half the width of a twig or a midrib, in shares of a tile.
const TWIG: f32 = 0.012;

/// Returns the height of one pointed leaf from its foot `from` to its tip `to` at `p`, or nothing off the
/// leaf. `shape` holds its half width and how deep its lobes cut, from 0 to 1. The midrib stands proud and
/// the side veins run from it towards the tip.
fn blade(p: Vec2, (from, to): (Vec2, Vec2), (wide, lobes): (f32, f32)) -> Option<f32> {
    let length = from.distance(to).max(1e-4);
    let dir = (to - from) / length;
    let t = (p - from).dot(dir) / length;
    if !(0.0..=1.0).contains(&t) {
        return None;
    }
    let d = (p - from).perp_dot(dir).abs();
    let outline = 2.2 * t.powf(0.45) * (1.0 - t).powf(0.75);
    let notch = 1.0 - lobes * 0.4 * (0.5 - 0.5 * (t * 4.0 * TAU).cos());
    let half = (wide * outline * notch).max(1e-4);
    if d > half {
        return None;
    }
    let rib = (1.0 - d / (0.14 * wide)).max(0.0);
    let veins = 0.5 + 0.5 * ((t - 0.5 * d / wide) * 9.0 * TAU).sin();
    Some(0.4 + 0.2 * d / half + 0.3 * rib + 0.1 * veins)
}

/// Returns the height at `p` of a twig with `count` leaves by turns on both sides and one at its tip, each
/// `length` long at the foot of the twig and of `shape`, or nothing off it.
fn sprig(p: Vec2, (count, length): (u32, f32), shape: (f32, f32)) -> Option<f32> {
    let end = 0.8;
    let step = (end - 0.1) / count as f32;
    let leaf = |k: u32| {
        let from = Vec2::new(0.1 + step * k as f32, 0.5);
        let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let reach = length * (1.0 - 0.25 * k as f32 / count as f32);
        blade(
            p,
            (from, from + Vec2::new(0.64, 0.77 * side) * reach),
            shape,
        )
    };
    let tip = blade(p, (Vec2::new(end, 0.5), Vec2::new(0.99, 0.5)), shape);
    let twig = ((p.y - 0.5).abs() < TWIG && p.x < end).then_some(0.35);
    (0..count)
        .filter_map(leaf)
        .chain(tip)
        .chain(twig)
        .reduce(f32::max)
}

/// Returns the height at `p` of a midrib with slanted needles or leaflets down both sides, one every `step`
/// and `wide` across at its foot, as long as `reach` says at its share of the midrib, or nothing off it.
fn comb(p: Vec2, (step, wide): (f32, f32), reach: impl Fn(f32) -> f32) -> Option<f32> {
    let dy = (p.y - 0.5).abs();
    if dy < TWIG {
        return Some(0.4);
    }
    let shift = if p.y > 0.5 { 0.25 * step } else { -0.25 * step };
    let root = p.x - dy * 0.6 + shift;
    let nearest = (root / step).round() * step;
    let (along, limit) = (dy / 0.857, reach(nearest).max(1e-4));
    if !(0.03..=0.95).contains(&nearest) || along > limit {
        return None;
    }
    let half = wide * (1.0 - 0.8 * along / limit);
    let across = (root - nearest).abs() * 0.857;
    (across < half).then(|| 0.75 - 0.3 * across / half)
}

/// Returns the height at `p` of one long strap with a sunken midrib and veins along it, or nothing off it.
fn strap(p: Vec2) -> Option<f32> {
    let d = (p.y - 0.5).abs();
    let foot = 0.55 + 0.45 * (p.x * 5.0).min(1.0);
    let half = 0.42 * (1.0 - p.x).max(0.0).powf(0.55) * foot;
    (d < half).then(|| 0.35 + 0.35 * d / half + 0.1 * (d * 90.0).sin().abs())
}

/// Returns the height at `p` of one petal, narrow at its foot and widest near its tip, with veins that fan
/// out from the foot, or nothing off it.
fn petal(p: Vec2) -> Option<f32> {
    let d = (p.y - 0.5).abs();
    let half = 0.44 * (PI * p.x.max(0.0).powf(1.5)).sin().max(0.0).powf(0.7);
    let veins = 0.5 + 0.5 * ((p.y - 0.5).atan2(p.x + 0.2) * 40.0).sin();
    (d < half).then(|| 0.45 + 0.3 * (1.0 - d / half) + 0.12 * veins)
}

/// Returns the height from 0 to 1 of the tile of `leaf` at `x`, `y`, each from 0 to 1, or nothing where the
/// tile is clear.
pub fn leaf(leaf: Leaf, x: f32, y: f32) -> Option<f32> {
    let p = Vec2::new(x, y);
    let whole = (Vec2::new(0.02, 0.5), Vec2::new(0.99, 0.5));
    let height = match leaf {
        Leaf::Spray => sprig(p, (7, 0.34), (0.075, 0.0)),
        Leaf::Needles => comb(p, (0.022, 0.0045), |x| 0.38 * (1.0 - 0.6 * x * x)),
        Leaf::Frond => comb(p, (0.07, 0.024), |x| {
            0.52 * (PI * (0.08 + 0.87 * x)).sin().max(0.0).powf(0.6)
        }),
        Leaf::Blade => strap(p),
        Leaf::Petal => petal(p),
        Leaf::Broad => blade(p, whole, (0.4, 0.0)),
        Leaf::Lobed => sprig(p, (4, 0.44), (0.12, 1.0)),
        Leaf::Plain => Some(0.5),
    };
    height.map(|h| h.clamp(0.0, 1.0))
}
