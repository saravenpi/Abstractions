//! The moves of every melee family: which way each blow goes and the seconds it takes.

use super::super::dir::Dir;
use super::super::held::Style;
use super::super::path::Path;
use super::tune::{AXE, GREATSWORD, HAMMER, KNIFE, Row, Rows, SPEAR, SWORD, TWIN};
use super::{Family, Kind};

/// Which way a blow goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// From the side the mouse asks, in the style of the tool.
    Asked,
    /// From the side opposite the blow before, in the style of the tool: a backhand after a
    /// forehand, a rising blow after an overhead.
    Mirror,
    /// Swung from this side, a stab turned into a sweep of the shaft.
    Swept(Dir),
    /// Stabbed from this side, whatever the tool.
    Stab(Dir),
}

/// One move: its way and its seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    /// Which way it goes.
    pub way: Way,
    /// Seconds of wind-up, active, recovery and chain window.
    pub row: Row,
}

impl Way {
    /// Returns the side this way swings from, asked `asked` by the mouse after a blow from `last`.
    pub fn side(self, asked: Dir, last: Dir) -> Dir {
        match self {
            Way::Asked => asked,
            Way::Mirror => match last {
                Dir::Right => Dir::Left,
                Dir::Left => Dir::Right,
                Dir::Up => Dir::Down,
                Dir::Down => Dir::Up,
            },
            Way::Swept(dir) | Way::Stab(dir) => dir,
        }
    }

    /// Returns the path of this way from `side` for a tool of `style`.
    pub fn path(self, style: Style, side: Dir) -> Path {
        let swept = match style {
            Style::Thrust => Style::Slash,
            other => other,
        };
        match self {
            Way::Asked | Way::Mirror => Path::of(style, side),
            Way::Swept(_) => Path::of(swept, side),
            Way::Stab(_) => Path::of(Style::Thrust, side),
        }
    }
}

/// A sweep from the right.
const RIGHT: Way = Way::Swept(Dir::Right);

/// A sweep from above.
const OVER: Way = Way::Swept(Dir::Up);

/// A stab ahead.
const STAB: Way = Way::Stab(Dir::Right);

/// The finisher, the running blow and the plunge of each family that is not an axe or a hammer.
const OWN: [(Family, [Way; 3]); 5] = [
    (Family::Knife, [STAB, STAB, OVER]),
    (Family::Spear, [RIGHT, STAB, OVER]),
    (Family::Greatsword, [RIGHT, RIGHT, OVER]),
    (Family::Twin, [OVER, STAB, OVER]),
    (Family::Sword, [OVER, STAB, OVER]),
];

/// The ways of a family, in the order of [`Kind::ALL`]: the string of three, the heavy (which keeps
/// the way of the light blow it was wound up from), the running blow and the plunge. An axe, a
/// hammer and a ranged family finish overhead and run in with a side sweep; every family plunges
/// overhead.
fn ways(family: Family) -> [Way; 6] {
    let own = OWN.iter().find(|(of, _)| *of == family);
    let [finish, run, plunge] = own.map_or([OVER, RIGHT, OVER], |(_, ways)| *ways);
    [Way::Asked, Way::Mirror, finish, Way::Asked, run, plunge]
}

/// Returns the rows of seconds of a melee family, or the sword's for a ranged one, which swings its
/// stock as a sword would.
fn rows(family: Family) -> Rows {
    match family {
        Family::Knife => KNIFE,
        Family::Greatsword => GREATSWORD,
        Family::Spear => SPEAR,
        Family::Axe => AXE,
        Family::Hammer => HAMMER,
        Family::Twin => TWIN,
        _ => SWORD,
    }
}

/// Returns the moves of `family`, in the order of [`Kind::ALL`].
pub fn moveset(family: Family) -> [Move; 6] {
    let (ways, rows) = (ways(family), rows(family));
    std::array::from_fn(|i| Move {
        way: ways[i],
        row: rows[i],
    })
}

impl Kind {
    /// Returns the move of this kind in `family`.
    pub fn of(self, family: Family) -> Move {
        moveset(family)[self as usize]
    }
}
