//! The guns: each a table of turned, cut and swept parts in metres. A gun points along -Z, its
//! sights up +Y, its stock behind along +Z, its grip near the origin. Wood, blued iron, brass and
//! the barrel's own metal stay apart in tone, so each part reads at a distance.

mod beam;
mod bow;
mod carbine;
mod launcher;
mod pistol;
mod rifle;
mod shotgun;

use super::{Finish, Fit, Ink, Part, Skin, Tri, lay};
use crate::craft::gun::GunKind;

/// Walnut of stocks and grips.
const WOOD: Ink = Ink::Fixed(Skin::matte([0.20, 0.095, 0.04]));

/// The lighter wood of ramrods and bow limbs.
const ASH: Ink = Ink::Fixed(Skin::matte([0.46, 0.33, 0.17]));

/// Brass of fittings and coils.
const BRASS: Ink = Ink::Fixed(Skin::metal([0.72, 0.52, 0.15]));

/// Blued iron of locks, bolts and sights.
const IRON: Ink = Ink::Fixed(Skin::metal([0.16, 0.17, 0.20]));

/// The dark frame of the built guns.
const FRAME: Ink = Ink::Fixed(Skin::matte([0.055, 0.058, 0.066]));

/// The rubber of grips and pads.
const GRIP: Ink = Ink::Fixed(Skin::matte([0.03, 0.03, 0.034]));

/// The light plates of the built guns and the string of the bow.
const PLATE: Ink = Ink::Fixed(Skin::matte([0.70, 0.67, 0.60]));

/// The one warm accent.
const ACCENT: Ink = Ink::Fixed(Skin::matte([0.85, 0.40, 0.08]));

/// The inside of a bore.
const BORE: Ink = Ink::Fixed(Skin::matte([0.008, 0.008, 0.01]));

/// The crystal of a sight or a lens.
const GLASS: Ink = Ink::Fixed(Skin::gem([0.35, 0.80, 1.00]));

/// The barrel's metal.
const METAL: Ink = Ink::Own(0);

/// The barrel's stone, cut as a crystal.
const CELL: Ink = Ink::Own(1);

/// The plane of a side view at `x` across: the first coordinate of an outline runs back along +Z,
/// the second up +Y.
const fn side(x: f32) -> [[f32; 3]; 3] {
    [[x, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]]
}

/// The plane of a view from above at height `y`: the first coordinate of an outline runs across
/// +X, the second back along +Z.
const fn top(y: f32) -> [[f32; 3]; 3] {
    [[0.0, y, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]
}

/// Returns the triangles of a gun of `kind` whose barrel is of a stone of the linear colour
/// `stone`: its metal takes a share of that colour.
pub fn gun(kind: GunKind, stone: [f32; 3]) -> Vec<Tri> {
    let metal = [0, 1, 2].map(|i| (stone[i] * 0.75 + 0.12).min(0.95));
    let palette = [
        Skin {
            rgb: metal,
            finish: Finish::Metal,
        },
        Skin::gem(stone),
    ];
    let mut out = Vec::with_capacity(1400);
    lay(&mut out, table(kind), &palette, &Fit::SAME);
    out
}

/// Returns the table of a gun of `kind`.
pub(super) fn table(kind: GunKind) -> &'static [Part] {
    match kind {
        GunKind::FlintlockPistol => pistol::PISTOL,
        GunKind::MineralRifle => rifle::RIFLE,
        GunKind::Shotgun => shotgun::SHOTGUN,
        GunKind::BurstCarbine => carbine::CARBINE,
        GunKind::ChargeBeam => beam::BEAM,
        GunKind::Launcher => launcher::LAUNCHER,
        GunKind::Bow => bow::BOW,
    }
}
