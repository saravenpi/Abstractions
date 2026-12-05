//! The palette family of a planet: every animal of one world shares a band of earth hues and one
//! accent hue, so they look as if they belong together. A design rule, after the palettes of No Man's
//! Sky (Grant Duncan, GDC 2015, https://www.youtube.com/watch?v=vcEA41eBOGs). The family follows from
//! the seed of the planet alone, the one value of its world a species carries.

use super::super::math::lerp;
use super::earth::{hsv, natural, rgb, shown};
use super::tune::{ACCENT, BAND_START, EARTH_SPAN, GAMMA, SLATE_SPAN};
use crate::universe::hash::child;

/// Child of the seed of a planet its band of hues is drawn from.
const BAND_SALT: u64 = 0xBA2D;

/// Child of the seed of a planet its accent hue is drawn from.
const ACCENT_SALT: u64 = 0xACCE;

/// Returns a number from 0 to 1 drawn for `salt` on the planet of seed `planet`.
fn roll(planet: u64, salt: u64) -> f32 {
    (child(planet, salt) >> 40) as f32 / (1u64 << 24) as f32
}

/// Returns the hue in degrees at which the band of hide hues of the planet of seed `planet` starts;
/// it is [`super::tune::BAND`] wide.
pub fn band(planet: u64) -> f32 {
    lerp(BAND_START.0, BAND_START.1, roll(planet, BAND_SALT))
}

/// Returns where in the band of its planet a hide of the earth hue `home` in degrees lands, from 0
/// at its start to 1 at its end: rufous first, then rust, ochre, olive and grey green. The slate
/// greys, which have next to no hue, spread over the whole band.
pub fn place(home: f32) -> f32 {
    let (slate, till) = SLATE_SPAN;
    let (first, last) = EARTH_SPAN;
    let warm = if home > till { home - 360.0 } else { home };
    let share = match (slate..=till).contains(&home) {
        true => (home - slate) / (till - slate),
        false => (warm - first) / (last - first),
    };
    share.clamp(0.0, 1.0)
}

/// Returns the accent of a species of the planet of seed `planet` whose hide tissue has the linear
/// `colour`: the accent hue of the planet, turned by up to [`ACCENT`] degrees either way by `near`
/// from 0 to 1, as strong and as bright as the tissue at its boldest, and never a grey.
pub fn flag(planet: u64, near: f32, colour: [f32; 3]) -> [f32; 3] {
    let [_, sat, val] = hsv(shown(natural(colour, 1.0, None)));
    let hue = 360.0 * roll(planet, ACCENT_SALT) + ACCENT.0 * (2.0 * near - 1.0);
    rgb([hue, sat.max(ACCENT.1), val]).map(|c| c.clamp(0.0, 1.0).powf(GAMMA))
}
