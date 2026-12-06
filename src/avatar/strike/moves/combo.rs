//! Combos: a click starts the move its moment asks for, a click inside the chain window of a blow
//! starts the next one of the string, a click made early is kept until that window opens, for
//! [`BUFFER`] seconds at most, and the button held [`HOLD`](super::tune::HOLD) seconds from the
//! click winds the blow up heavy: the tool waits at the cocked key until then.

use super::super::act::{Act, Ask, Strike, Timing, next};
use super::super::dir::Dir;
use super::super::feel::bend::low;
use super::super::held::Held;
use super::super::outcome::Outcome;
use super::super::path::Path;
use super::timing::{charged, timed};
use super::tune::{BUFFER, CHOP, COMMIT};
use super::{Family, Kind};

/// Where a body is in its string of blows, on its strike.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Chain {
    /// The move under way, or the last one.
    pub kind: Kind,
    /// True once the button held long enough made it heavy.
    pub heavy: bool,
    /// True when a click came before the chain window opened: it starts the next blow there.
    pub buffered: bool,
    /// Seconds since that click.
    pub kept: f32,
}

/// What the body is doing when a click comes, which picks the first move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Context {
    /// True at a run.
    pub running: bool,
    /// True high enough in the air to plunge.
    pub aloft: bool,
}

impl Context {
    /// Returns the move a click from rest starts: a plunge in the air, a running blow at a run,
    /// else the first light blow.
    fn first(self) -> Kind {
        match (self.aloft, self.running) {
            (true, _) => Kind::Plunge,
            (false, true) => Kind::Running,
            (false, false) => Kind::Light1,
        }
    }
}

impl Chain {
    /// Returns the kind whose row of seconds times the blow: the heavy row once it is heavy.
    pub fn row(&self) -> Kind {
        match self.heavy {
            true => Kind::Heavy,
            false => self.kind,
        }
    }

    /// Returns the move id of the blow for a weapon of `family`: the moveset id times 16 plus the
    /// kind of its row, as [`crate::combat::Swing`] carries it.
    pub fn id(&self, family: Family) -> u16 {
        family.id() << 4 | self.row() as u16
    }

    /// Keeps a click `pressed` this frame while the hands are busy, for `dt` more seconds, while the
    /// hands are `free`: a kept click is dropped [`BUFFER`] seconds after it was made.
    pub fn keep(&mut self, pressed: bool, free: bool, dt: f32) {
        self.kept = if pressed { 0.0 } else { self.kept + dt };
        self.buffered = free && (pressed || self.buffered) && self.kept < BUFFER;
    }

    /// Returns how far the legs step into the blow, as a share of the step of a light one: further
    /// into a heavy, running or plunging blow.
    pub fn commit(&self) -> f32 {
        match self.heavy || matches!(self.kind, Kind::Running | Kind::Plunge) {
            true => 1.0 + COMMIT,
            false => 1.0,
        }
    }
}

/// Starts a blow of `kind` with `held` in `strike`, from the side its way takes after the mouse
/// asked `asked`: nothing landed yet, nothing buffered. A rising blow at a target below the hips
/// comes overhead instead, down onto it, since looking down at it asks from below, and so does
/// any swept blow at a target at the feet, which a blow across would pass over. A thrust stays.
fn begin(strike: &mut Strike, held: &Held, kind: Kind, asked: Dir) {
    let way = kind.of(Family::of_shape(held)).way;
    let side = way.side(asked, strike.dir);
    let under = strike.aim.map_or(0.0, |aim| low(aim.y));
    let swept = matches!(way.path(held.style, side), Path::Sweep { .. });
    strike.dir = match side {
        Dir::Down if under > 0.0 => Dir::Up,
        _ if swept && under >= CHOP => Dir::Up,
        _ => side,
    };
    strike.chain = Chain {
        kind,
        ..Chain::default()
    };
    strike.act = Act::Windup(0.0);
    strike.landed = false;
    strike.result = Outcome::Miss;
}

/// Returns the move a click starts now in `strike` timed by `timing`, if it starts one: from rest
/// the one `context` asks for, inside the chain window the next of the string.
fn started(
    strike: &Strike,
    ask: &Ask,
    timing: &Timing,
    (context, free): (Context, bool),
) -> Option<Kind> {
    let pressed = (ask.strike || strike.chain.buffered) && free;
    match strike.act {
        Act::Ready if pressed => Some(context.first()),
        Act::Recover(t) if pressed && t < timing.chain => Some(strike.chain.kind.after()),
        _ => None,
    }
}

/// Steps `strike` of `held` under `ask` by `dt` seconds in `context` and returns the share of a
/// draw let go. A ready body takes the side the mouse asks for its guard; a click starts or chains
/// a blow, or is kept for the next window, also while a blow stuns the hands; the button held
/// [`HOLD`](super::tune::HOLD) seconds makes the blow heavy; every other act runs as [`next`]
/// runs it.
pub fn advance(
    strike: &mut Strike,
    held: &Held,
    ask: &Ask,
    context: Context,
    dt: f32,
) -> Option<f32> {
    if strike.act == Act::Ready {
        strike.dir = ask.dir;
    }
    let free = !ask.guard && !(ask.throw && held.thrown());
    let timing = timed(strike, held).braked(strike.result);
    if let Some(kind) = started(strike, ask, &timing, (context, free)) {
        begin(strike, held, kind, ask.dir);
        return None;
    }
    let busy = matches!(
        strike.act,
        Act::Windup(_) | Act::Swing(_) | Act::Recover(_) | Act::Stun(..)
    );
    strike.chain.keep(ask.strike && busy, free, dt);
    let (timing, waits) = charged(strike, held, ask, (timing, dt));
    let quiet = Ask {
        strike: false,
        ..*ask
    };
    let (act, loosed) = match waits {
        true => (Act::Windup(timing.cock), None),
        false => next(strike.act, &quiet, &timing, held.thrown(), dt),
    };
    strike.deflect.step((strike.act, act), dt);
    strike.act = act;
    loosed
}
