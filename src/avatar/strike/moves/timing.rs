//! The clock of a move: its path and its seconds for the build in the hands, the wait at the cocked
//! key and the coil of a heavy wind-up, and the phase a blow is in as the other systems read it.

use super::super::act::{Act, Ask, Strike, Timing};
use super::super::held::Held;
use super::super::key::Key;
use super::super::path::Path;
use super::tune::{HEAVY_COIL, HOLD, PACE};
use super::{Family, Kind};
use crate::combat::Phase;

/// Returns the path of the blow under way in `strike` with `held`: the way of its move from the
/// side it took.
pub fn path(strike: &Strike, held: &Held) -> Path {
    let family = Family::of_shape(held);
    strike
        .chain
        .kind
        .of(family)
        .way
        .path(held.style, strike.dir)
}

/// Returns the timing of the blow under way in `strike` with `held`, as the body keeps it: the row
/// of its move stretched by how much slower the build is than the first blow of its family, inside
/// [`PACE`], and slowed by what is hurt. The cocked key comes at the wind-up of the light blow, so
/// a heavy one coils on from there.
pub fn timed(strike: &Strike, held: &Held) -> Timing {
    let family = Family::of_shape(held);
    let built = Timing::of(held, &path(strike, held));
    let first = Kind::Light1.of(family).row;
    let usual = first[0] + first[1] + first[2];
    let pace = ((built.windup + built.swing + built.recover) / usual.max(f32::EPSILON))
        .clamp(PACE.0, PACE.1);
    let row = strike.chain.row().of(family).row;
    Timing {
        windup: row[0] * pace,
        swing: row[1] * pace,
        recover: row[2] * pace,
        over: built.over,
        cock: strike.chain.kind.of(family).row[0] * pace,
        chain: row[3] * pace,
    }
    .felt(&strike.hurt)
}

/// Returns `timing` as the button held past the cocked key leaves the blow of `strike` with `held`
/// this step of `dt` seconds, and true while the tool waits at the cocked key: until [`HOLD`]
/// seconds from the click the blow may still be a tap, then it winds up heavy.
pub(super) fn charged(
    strike: &mut Strike,
    held: &Held,
    ask: &Ask,
    (timing, dt): (Timing, f32),
) -> (Timing, bool) {
    let cocked = matches!(strike.act, Act::Windup(t) if t + dt >= timing.cock);
    let charging = cocked && ask.charge && strike.chain.kind.light() && !strike.chain.heavy;
    match (charging, strike.chain.kept >= HOLD) {
        (false, _) => (timing, false),
        (true, false) => (timing, true),
        (true, true) => {
            strike.chain.heavy = true;
            (timed(strike, held).braked(strike.result), false)
        }
    }
}

/// Returns `key`, the cocked key of a wind-up `t` seconds in, coiled deeper as far as a heavy
/// wind-up of `timing` has gone past the cocked key: the chest turns and bends further back.
pub fn coiled(key: Key, t: f32, timing: &Timing) -> Key {
    let past = (t - timing.cock) / (timing.windup - timing.cock).max(f32::EPSILON);
    let deeper = 1.0 + HEAVY_COIL * past.clamp(0.0, 1.0);
    Key {
        twist: key.twist * deeper,
        spine: key.spine * deeper,
        ..key
    }
}

/// Returns the phase of a blow `act` is in, as [`crate::combat::Swing`] tells it, or nothing for an
/// act that is no blow.
pub fn swing_phase(act: Act) -> Option<Phase> {
    match act {
        Act::Windup(_) => Some(Phase::Windup),
        Act::Swing(_) | Act::Stun(..) => Some(Phase::Active),
        Act::Recover(_) => Some(Phase::Recover),
        _ => None,
    }
}
