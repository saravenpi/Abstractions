//! Tuning of the movesets: how long each move of each family winds up, cuts and recovers, and the
//! windows that chain and charge them.
//!
//! The seconds follow the practice of character action games: a light blow starts in about 100 ms
//! and cuts for about 80 (Mick West: under 100 ms reads tight, about 200 ms sluggish; the sample
//! blow of God of War is active for 0.1 s), the recovery is the longest phase and the next blow of
//! the string cancels it as soon as the cut ends, the third blow of a string and a heavy blow wind
//! up and recover longer as their risk, and a press made early is buffered until the chain window
//! opens. The build then stretches the whole row to the time its physics takes, inside [`PACE`].
//! Sources:
//! https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3,
//! https://www.gamedeveloper.com/game-platforms/combat-canceled-i-god-of-war-i-action-game-design,
//! https://aztez.com/blog/2014/09/08/frame-by-frame-the-swords-basics/,
//! https://www.gamedeveloper.com/production/the-12-principles-of-animation-in-video-games,
//! https://www.ssbwiki.com/Buffer.

/// Seconds of one move: wind-up, active, recovery, and how far into the recovery the next blow of
/// the string still chains. A chain of zero ends the string.
pub type Row = [f32; 4];

/// The moves of a melee family, in the order of `Kind::ALL`: light 1, light 2, light 3 (the
/// finisher), heavy, running and plunging. Seconds, see [`Row`].
pub type Rows = [Row; 6];

/// Knife, moveset 1: fast and short, a stab to finish.
pub const KNIFE: Rows = [
    [0.07, 0.05, 0.18, 0.16],
    [0.07, 0.05, 0.18, 0.16],
    [0.10, 0.06, 0.24, 0.0],
    [0.22, 0.08, 0.30, 0.0],
    [0.08, 0.08, 0.24, 0.18],
    [0.12, 0.10, 0.30, 0.0],
];

/// Sword, moveset 2: the middle of everything, an overhead to finish.
pub const SWORD: Rows = [
    [0.10, 0.08, 0.26, 0.22],
    [0.10, 0.08, 0.26, 0.22],
    [0.14, 0.09, 0.32, 0.0],
    [0.28, 0.10, 0.40, 0.0],
    [0.11, 0.10, 0.30, 0.22],
    [0.15, 0.12, 0.38, 0.0],
];

/// Greatsword, moveset 3: slow and wide, from the legs.
pub const GREATSWORD: Rows = [
    [0.15, 0.11, 0.28, 0.24],
    [0.16, 0.11, 0.28, 0.24],
    [0.21, 0.12, 0.40, 0.0],
    [0.42, 0.12, 0.55, 0.0],
    [0.20, 0.13, 0.42, 0.30],
    [0.22, 0.14, 0.48, 0.0],
];

/// Spear, moveset 4: quick stabs, a sweep of the shaft to finish.
pub const SPEAR: Rows = [
    [0.09, 0.07, 0.20, 0.18],
    [0.09, 0.07, 0.20, 0.18],
    [0.13, 0.08, 0.30, 0.0],
    [0.26, 0.10, 0.40, 0.0],
    [0.10, 0.11, 0.32, 0.24],
    [0.15, 0.12, 0.40, 0.0],
];

/// Axe, moveset 5: heavy chops, an overhead to finish.
pub const AXE: Rows = [
    [0.12, 0.09, 0.24, 0.20],
    [0.13, 0.09, 0.24, 0.20],
    [0.17, 0.10, 0.34, 0.0],
    [0.34, 0.11, 0.45, 0.0],
    [0.16, 0.12, 0.36, 0.26],
    [0.18, 0.12, 0.44, 0.0],
];

/// Hammer, moveset 6: the slowest, the hardest to recover from.
pub const HAMMER: Rows = [
    [0.14, 0.10, 0.26, 0.22],
    [0.15, 0.10, 0.26, 0.22],
    [0.20, 0.11, 0.38, 0.0],
    [0.40, 0.12, 0.55, 0.0],
    [0.18, 0.12, 0.40, 0.28],
    [0.22, 0.13, 0.50, 0.0],
];

/// Twin blades, moveset 7: the fastest string.
pub const TWIN: Rows = [
    [0.07, 0.05, 0.15, 0.13],
    [0.07, 0.05, 0.15, 0.13],
    [0.09, 0.05, 0.22, 0.0],
    [0.20, 0.08, 0.30, 0.0],
    [0.07, 0.08, 0.22, 0.16],
    [0.11, 0.10, 0.28, 0.0],
];

/// Seconds a ranged family takes to raise its weapon from the carry, movesets 8 to 13 in this
/// order: sidearm, rifle, shotgun, beam, launcher, bow. They follow measured aim-down-sights times
/// of 170 to 425 ms (https://dotesports.com/?p=1252864, read in a search result only).
pub const RANGED: [f32; 6] = [0.17, 0.28, 0.25, 0.30, 0.40, 0.30];

/// Least and most factor the build stretches the times of its family by, unitless: a build
/// heavier than its family usual swings a little slower, never past these. The physics puts the
/// whole head at the tip, so the catalogue sword (0.45 kg at 0.78 m, about 0.31 kg·m² about the
/// hand) takes about 0.55 s by it against 0.44 for its row; up to 0.15 the cap of 1.25 let that
/// sword need 0.63 s after a miss before the next blow.
pub const PACE: (f32, f32) = (0.8, 1.1);

/// Motion values of the moves, in the order of `Kind::ALL`: the factor the energy of the build is
/// multiplied by for each blow, unitless. Monster Hunter multiplies the raw damage of every move by
/// its own motion value (https://monsterhunterworld.wiki.fextralife.com/Weapon+Mechanics), so a
/// heavy blow is worth its windup: a thrust of 60 J lands heavy (100 J or more) as a heavy blow
/// or a plunge.
pub const MOTION: [f32; 6] = [1.0, 1.0, 1.3, 1.8, 1.2, 1.7];

/// Share of the cost of a swing a blow pays again when the held button turns it heavy, unitless.
pub const HEAVY_COST: f32 = 0.6;

/// How much deeper the chest coils at the end of a heavy wind-up than at the cocked key, unitless.
pub const HEAVY_COIL: f32 = 0.6;

/// How much further the legs step into a heavy, running or plunging blow, unitless, on top of the
/// step of a light one.
pub const COMMIT: f32 = 0.5;

/// Seconds a click made while the hands are busy is kept for the next blow: about 12 frames at 60
/// frames per second, a little longer than the 0.1 to 0.15 s action games buffer, so a click a beat
/// early still chains but one made long before does not fire out of nowhere.
pub const BUFFER: f32 = 0.2;

/// Seconds from the click the button must stay down before a blow turns heavy: longer than a tap,
/// which lasts about 0.1 s (our estimate), so a quick click never winds up heavy by accident. The
/// tool waits at the cocked key from the end of the light wind-up until then.
pub const HOLD: f32 = 0.2;

/// How far the body stoops to a target, as `feel::bend::low` gives it, past which a
/// swept blow comes overhead down onto it, whatever side the mouse asked: a target under about the
/// knee, which a blow across passes over. Unitless, 0 upright to 1 at the soles.
pub const CHOP: f32 = 0.75;

/// Least free height under the body for a click to plunge rather than swing, in metres.
pub const PLUNGE_HEIGHT: f32 = 0.6;

/// How far the chest turns right at the full aim of a bow, in radians, so the left shoulder leads
/// toward the target as an archer stands side-on; the hands turn back as far, so the arrow stays on
/// the look.
pub const SIDE_ON: f32 = 0.85;

/// The kick of the gun spring that counts as a just-loosed bow string, unitless: a bow kicks it to
/// about 0.06 the instant the arrow leaves, and the right hand stays flicked past the anchor while
/// the spring is above this, then settles as it falls, over about a quarter of a second.
pub const LOOSE: f32 = 0.05;
