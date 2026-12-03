//! Movesets: the moves each weapon family has and how long each phase of a move lasts, the
//! timing table the animation reads and the hitboxes follow.
//!
//! Every move is told before it lands (a windup), connects for a short active window, then leaves
//! its user open (a recovery). Heavier families wind up and recover longer, about 0.1 s per step,
//! the gap between the fast and slow weapons of one class in Dark Souls
//! (https://lr.vern.cc/r/darksouls/comments/bl6al8/comprehensive_list_of_attack_speed_differences).
//! A move's id on the wire is its moveset times 16 plus its place in the set, see [`move_id`].

use super::moves_gun::{BEAM, BOW, CARBINE, LAUNCHER, PISTOL, RIFLE, SHOTGUN};

/// One move: its name and its three phases, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    /// Plain name of the move.
    pub name: &'static str,
    /// Anticipation before the blow can land.
    pub windup: f32,
    /// The window in which it can connect.
    pub active: f32,
    /// The follow-through, open to a punish.
    pub recover: f32,
    /// Whether it is a heavy, charged or thrown move.
    pub heavy: bool,
}

/// A moveset: its id and its moves, in order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moveset {
    /// Its id, the `timing` of the catalogue weapon that plays it.
    pub id: u16,
    /// Its moves; a light combo is the first three.
    pub moves: &'static [Move],
}

/// Returns a move called `name` of `[windup, active, recover]` seconds.
pub(super) const fn go(
    name: &'static str,
    [windup, active, recover]: [f32; 3],
    heavy: bool,
) -> Move {
    Move {
        name,
        windup,
        active,
        recover,
        heavy,
    }
}

/// Returns the five moves every swung family has, from its three light steps and its heavy,
/// running and plunging moves, each `[windup, active, recover]`.
const fn swung(
    light: [[f32; 3]; 3],
    heavy: [f32; 3],
    run: [f32; 3],
    plunge: [f32; 3],
) -> [Move; 6] {
    [
        go("light 1", light[0], false),
        go("light 2", light[1], false),
        go("light 3", light[2], false),
        go("heavy", heavy, true),
        go("running", run, false),
        go("plunging", plunge, true),
    ]
}

/// Knife: quick, short, cheap; the plunge is a downward stab.
const KNIFE: [Move; 6] = swung(
    [[0.12, 0.06, 0.18], [0.10, 0.06, 0.18], [0.14, 0.08, 0.28]],
    [0.32, 0.08, 0.36],
    [0.16, 0.08, 0.30],
    [0.22, 0.10, 0.40],
);

/// Sword: the all-round middle.
const SWORD: [Move; 6] = swung(
    [[0.18, 0.08, 0.24], [0.16, 0.08, 0.24], [0.22, 0.10, 0.34]],
    [0.45, 0.10, 0.45],
    [0.22, 0.10, 0.36],
    [0.28, 0.12, 0.48],
);

/// Greatsword: wide slow arcs that hit hard and leave the user open.
const GREATSWORD: [Move; 6] = swung(
    [[0.34, 0.12, 0.42], [0.30, 0.12, 0.42], [0.40, 0.14, 0.55]],
    [0.70, 0.14, 0.65],
    [0.36, 0.12, 0.52],
    [0.40, 0.14, 0.70],
);

/// Glaive: long sweeps that keep animals at the end of the haft.
const GLAIVE: [Move; 6] = swung(
    [[0.28, 0.12, 0.36], [0.26, 0.14, 0.36], [0.34, 0.16, 0.48]],
    [0.60, 0.16, 0.58],
    [0.30, 0.14, 0.46],
    [0.36, 0.14, 0.60],
);

/// Axe: short heavy chops.
const AXE: [Move; 6] = swung(
    [[0.26, 0.08, 0.34], [0.24, 0.08, 0.34], [0.30, 0.10, 0.46]],
    [0.55, 0.10, 0.55],
    [0.28, 0.10, 0.44],
    [0.32, 0.12, 0.56],
);

/// Spear: fast thrusts with a long active window down the shaft.
const SPEAR: [Move; 6] = swung(
    [[0.16, 0.10, 0.24], [0.16, 0.10, 0.24], [0.22, 0.12, 0.34]],
    [0.48, 0.14, 0.46],
    [0.20, 0.14, 0.40],
    [0.30, 0.14, 0.50],
);

/// Javelin: stabs in hand; the heavy move is the throw.
const JAVELIN: [Move; 6] = swung(
    [[0.18, 0.10, 0.26], [0.18, 0.10, 0.26], [0.22, 0.12, 0.34]],
    [0.40, 0.06, 0.40],
    [0.22, 0.12, 0.40],
    [0.30, 0.12, 0.50],
);

/// Hammer: short crushing blows.
const HAMMER: [Move; 6] = swung(
    [[0.26, 0.08, 0.34], [0.24, 0.08, 0.34], [0.32, 0.10, 0.48]],
    [0.58, 0.10, 0.58],
    [0.30, 0.10, 0.46],
    [0.34, 0.12, 0.60],
);

/// Maul: the slowest and the hardest; every miss is punished.
const MAUL: [Move; 6] = swung(
    [[0.42, 0.10, 0.50], [0.40, 0.10, 0.50], [0.48, 0.12, 0.64]],
    [0.85, 0.14, 0.80],
    [0.44, 0.12, 0.62],
    [0.46, 0.16, 0.80],
);

/// Club: light blunt blows, the starter.
const CLUB: [Move; 6] = swung(
    [[0.22, 0.08, 0.28], [0.20, 0.08, 0.28], [0.26, 0.10, 0.40]],
    [0.48, 0.10, 0.48],
    [0.24, 0.10, 0.40],
    [0.30, 0.12, 0.52],
);

/// Pickaxe: the hammer's overhead blows, a little slower, as the point must be pulled free.
const PICKAXE: [Move; 6] = swung(
    [[0.28, 0.08, 0.38], [0.26, 0.08, 0.38], [0.34, 0.10, 0.50]],
    [0.60, 0.10, 0.60],
    [0.32, 0.10, 0.48],
    [0.36, 0.12, 0.62],
);

/// Every timing table: ids 1 to 11 for the hand weapons and the pickaxe, 20 to 26 for the guns. The animation
/// family a weapon plays these on is its `moveset`.
pub const MOVESETS: [Moveset; 18] = [
    Moveset {
        id: 1,
        moves: &KNIFE,
    },
    Moveset {
        id: 2,
        moves: &SWORD,
    },
    Moveset {
        id: 3,
        moves: &GREATSWORD,
    },
    Moveset {
        id: 4,
        moves: &GLAIVE,
    },
    Moveset { id: 5, moves: &AXE },
    Moveset {
        id: 6,
        moves: &SPEAR,
    },
    Moveset {
        id: 7,
        moves: &JAVELIN,
    },
    Moveset {
        id: 8,
        moves: &HAMMER,
    },
    Moveset {
        id: 9,
        moves: &MAUL,
    },
    Moveset {
        id: 10,
        moves: &CLUB,
    },
    Moveset {
        id: 11,
        moves: &PICKAXE,
    },
    Moveset {
        id: 20,
        moves: &PISTOL,
    },
    Moveset {
        id: 21,
        moves: &RIFLE,
    },
    Moveset {
        id: 22,
        moves: &SHOTGUN,
    },
    Moveset {
        id: 23,
        moves: &CARBINE,
    },
    Moveset {
        id: 24,
        moves: &BEAM,
    },
    Moveset {
        id: 25,
        moves: &LAUNCHER,
    },
    Moveset {
        id: 26,
        moves: &BOW,
    },
];

/// Returns the moveset of `id`.
pub fn moveset(id: u16) -> Option<&'static Moveset> {
    MOVESETS.iter().find(|set| set.id == id)
}

/// Returns the wire id of move `index` of moveset `set`: the set times 16 plus the index.
pub fn move_id(set: u16, index: usize) -> u16 {
    set * 16 + index as u16
}
