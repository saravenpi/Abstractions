//! Tuning of the reactions of the robot: how long each one builds, holds and lets go, and how far
//! it moves the joints.
//!
//! A flinch lasts about a quarter second, a stagger about two thirds, a knockdown with its get-up
//! a second and a half. A dash lasts as long as a medium roll of Dark Souls 3 keeps its
//! invulnerability, 0.35 s against 0.43 s
//! (https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3), and a
//! parry snap as long as the deflect window of Sekiro, 0.2 s
//! (https://sekiroshadowsdietwice.wiki.fextralife.com/Deflection). The victim snaps into its hit
//! pose at once and holds it while the hitstop lasts, as God of War holds the first frame
//! (https://blog.playstation.com/?p=370399).

/// Seconds each reaction builds, holds and lets go, in the order of `Reaction`: flinch, stagger,
/// knockdown, dash, parry.
pub const ENVELOPE: [[f32; 3]; 5] = [
    [0.04, 0.03, 0.18],
    [0.06, 0.12, 0.42],
    [0.30, 0.50, 0.70],
    [0.06, 0.15, 0.14],
    [0.03, 0.05, 0.12],
];

/// Flinch: chest bend, chest turn, head nod, head turn and roll along the push, in radians.
pub const FLINCH: [f32; 5] = [0.3, 0.35, 0.3, 0.4, 0.08];

/// Stagger: chest bend, chest turn, head nod, head turn and roll along the push, in radians.
pub const STAGGER: [f32; 5] = [0.45, 0.5, 0.45, 0.5, 0.15];

/// Stagger: lean along the push, in radians; drop of the hips, in metres; arms flung out and
/// back, in radians.
pub const REEL: [f32; 4] = [0.2, 0.08, 0.5, 0.4];

/// Knockdown: lean to the ground, in radians; drop of the hips, in metres; knees, hips and arms
/// out, in radians.
pub const DOWN: [f32; 5] = [1.3, 0.5, 1.2, 0.7, 0.6];

/// Dash: drop of the hips, in metres; lean ahead, chest bend, arms swept back, elbows, knees and
/// hips, in radians.
pub const DASH: [f32; 7] = [0.1, 0.35, 0.15, 0.6, 0.5, 0.4, 0.3];

/// Parry: chest raised, head up and chest turn into the blade, in radians.
pub const PARRY: [f32; 3] = [0.12, 0.15, 0.2];

/// Seconds over which the offsets of a reaction cut short fade out under the one that takes its
/// place: about the length of a flinch building and holding.
pub const BLEND: f32 = 0.1;

/// Whole poise under which a poise break buckles an animal to the ground rather than staggering
/// it, in joules: the poise of a body of about 150 kg.
pub const DOWN_POISE: f32 = 300.0;

/// Share of its whole poise a single blow must carry to buckle a larger animal whose poise it
/// broke, unitless.
pub const DOWN_SHARE: f32 = 1.5;
