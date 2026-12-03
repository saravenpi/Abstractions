//! The curves an attack is drawn by, so it reads as weight. The wind-up first moves a little the
//! other way, then loads; a held wind-up trembles at its peak; the strike speeds up into contact; the
//! part swings past its strike pose on a damped spring and back, stays out a moment, then comes home
//! by the end of the recovery. Every curve is a function of time alone, so two machines that know the
//! start of an attack draw the same pose.

pub mod tune;

use std::f32::consts::{PI, TAU};

use self::tune::{BULK, COUNTER, FEINT, LULL, OVER_DAMP, OVER_RATE, OVERSHOOT, TREMBLE};
use super::tune::{DENSITY, Tune};

/// The spans of one attack, in seconds, and whether it is a feint.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Spans {
    /// The wind-up.
    pub wind: f32,
    /// The extra time held at the peak of the wind-up.
    pub hold: f32,
    /// The strike, from the peak to contact.
    pub active: f32,
    /// The recovery after contact.
    pub recover: f32,
    /// True for a feint: it stops short and never lands.
    pub feint: bool,
}

/// Where an attack is at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Swing {
    /// How wound up the body is: 0 at rest, 1 at the peak, below 0 in the counter-move.
    pub load: f32,
    /// How far the striking part is thrown: 0 at rest, 1 at contact, past 1 in the overshoot.
    pub thrown: f32,
    /// How far through the strike: 0 until it starts, 1 from contact on.
    pub k: f32,
    /// The swing of the follow-through spring about the strike pose, as a share of the strike: 0
    /// but just after contact.
    pub over: f32,
}

/// Returns the follow-through spring of a body `length` metres long, its frequency in hertz and its
/// damping: [`OVER_RATE`] times as quick as the body, its mass guessed from a box [`BULK`] of its
/// length wide and tall, at least the least of [`OVER_RATE`], and damped within [`OVER_DAMP`], so it
/// always overshoots once.
pub fn spring(length: f32) -> (f32, f32) {
    let length = length.max(0.05);
    let body = Tune::of_mass(DENSITY * length * (BULK * length).powi(2));
    let f = (OVER_RATE.0 * body.f).max(OVER_RATE.1);
    (f, body.zeta.clamp(OVER_DAMP.0, OVER_DAMP.1))
}

/// Returns a smooth rise from 0 to 1 over `t` from 0 to 1.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the load `k` of the way through a wind-up: below 0 at first, the counter-move of
/// [`COUNTER`], then up to 1 at its end with no jump.
pub fn anticipate(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    ease(k) - COUNTER * (PI * k).sin() * (1.0 - k)
}

/// Returns the load given up `t` seconds into a hold at the peak: a tremble of [`TREMBLE`], 0 at its
/// start.
pub fn tremble(t: f32) -> f32 {
    TREMBLE.0 * (0.5 - 0.5 * (TAU * TREMBLE.1 * t.max(0.0)).cos())
}

/// Returns the swing of the follow-through `t` seconds after contact on a spring of frequency `f`
/// hertz and damping `zeta`: a damped sine whose first and largest peak is [`OVERSHOOT`].
pub fn overshoot(t: f32, (f, zeta): (f32, f32)) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let zeta = zeta.clamp(0.05, 0.95);
    let w = TAU * f.max(1e-3);
    let root = (1.0 - zeta * zeta).sqrt();
    let peak_at = root.atan2(zeta) / (w * root);
    let peak = (-zeta * w * peak_at).exp() * root;
    OVERSHOOT * (-zeta * w * t).exp() * (w * root * t).sin() / peak
}

/// Returns how far out the body still is `t` seconds into a recovery of `recover` seconds: 1 through
/// the [`LULL`], then down to 0 at its end.
pub fn release(t: f32, recover: f32) -> f32 {
    let lull = LULL * recover;
    1.0 - ease((t - lull) / (recover - lull).max(f32::EPSILON))
}

/// Returns the strike of `spans` `t` seconds past the peak of its wind-up, which held the load at
/// `top`, on the follow-through spring `spring`: the throw rises as the square of the time, faster
/// and faster into contact, then swings about the strike pose and comes home. A feint throws only
/// [`FEINT`] of the way.
fn struck(t: f32, (spans, top): (Spans, f32), spring: (f32, f32)) -> Swing {
    let (reach, strike) = match spans.feint {
        true => (FEINT.0, spans.active.max(FEINT.1)),
        false => (1.0, spans.active.max(f32::EPSILON)),
    };
    if t < strike {
        let k = t / strike;
        return Swing {
            load: top * (1.0 - k * k),
            thrown: reach * k * k,
            k,
            over: 0.0,
        };
    }
    let after = t - strike;
    let left = release(
        after,
        (spans.active + spans.recover - strike).max(f32::EPSILON),
    );
    let over = overshoot(after, spring) * left;
    Swing {
        load: 0.0,
        thrown: reach * (left + over),
        k: 1.0,
        over,
    }
}

/// Returns where an attack of `spans` is `t` seconds after its wind-up began, its follow-through on
/// the spring `spring` (frequency in hertz and damping).
pub fn swing(t: f32, spans: Spans, spring: (f32, f32)) -> Swing {
    let peak = spans.wind + spans.hold;
    if t < spans.wind {
        return Swing {
            load: anticipate(t / spans.wind.max(f32::EPSILON)),
            ..Swing::default()
        };
    }
    if t < peak {
        return Swing {
            load: 1.0 - tremble(t - spans.wind),
            ..Swing::default()
        };
    }
    let top = 1.0 - tremble(spans.hold);
    struck(t - peak, (spans, top), spring)
}
