//! Delayed attacks and feints. An attack may hold at the peak of its wind-up before it throws its
//! blow, so a player who rolls on the usual beat rolls too soon, and a feint winds up and holds as a
//! real attack does, throws a share of its strike and recovers without a blow. Both are picked by the
//! fight brain, and both go out on the network in the number of the move.

use super::fight::moves::Move;
use super::fight::moves::tune::{FEINT, HOLD_STEP};

/// Set in the number of a varied attack on the network: past every move and every special.
const VARIED: u8 = 0x80;

/// Set in the number of a feint on the network.
const FEINTED: u8 = 0x40;
use super::timing::Attacking;

impl Attacking {
    /// Returns the move `mv` as [`Attacking::of`] does, held `hold` seconds at the peak of its
    /// wind-up, and a feint when `feint`: it then has a single wind-up and no blow.
    pub fn varied(
        mv: Move,
        maker: (f32, bool),
        world: (f32, f32),
        (hold, feint): (f32, bool),
    ) -> Self {
        let plain = Self::of(mv, maker, world);
        Self {
            hold: hold.max(0.0),
            feint,
            left: if feint { 0 } else { plain.left },
            ..plain
        }
    }

    /// Returns the seconds into the blow under way at which it is thrown: after its wind-up and its
    /// hold.
    pub fn thrown(&self) -> f32 {
        self.wind + self.hold
    }

    /// Returns the seconds the blow is thrown for: its strike, and at least [`FEINT`] for a feint.
    pub(super) fn throw(&self) -> f32 {
        if self.feint {
            self.active.max(FEINT.1)
        } else {
            self.active
        }
    }

    /// Returns the number of the attack on the network: the number of its move alone for a plain
    /// attack, as before, else [`VARIED`], [`FEINTED`] for a feint, its hold in whole [`HOLD_STEP`]s
    /// of its wind-up, up to 3, in bits 4 and 5, and its move in the low four bits.
    pub fn wire(&self) -> u8 {
        let code = self.mv.code();
        if self.hold <= 0.0 && !self.feint {
            return code;
        }
        let steps = (self.hold / (HOLD_STEP * self.wind.max(1e-3)))
            .round()
            .clamp(0.0, 3.0) as u8;
        let feint = if self.feint { FEINTED } else { 0 };
        VARIED | feint | steps << 4 | (code & 0x0F)
    }

    /// Returns the move of the number `kind` an attack went out under (see [`Attacking::wire`]), its
    /// hold in wind-ups and whether it is a feint, or nothing for a number of no move.
    pub fn unwire(kind: u8) -> Option<(Move, (f32, bool))> {
        if kind & VARIED == 0 {
            return Move::of_code(kind).map(|mv| (mv, (0.0, false)));
        }
        let steps = f32::from((kind >> 4) & 0x03);
        let mv = Move::of_code(kind & 0x0F)?;
        Some((mv, (steps * HOLD_STEP, kind & FEINTED != 0)))
    }
}
