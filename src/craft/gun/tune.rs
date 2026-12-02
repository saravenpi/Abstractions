//! Tuning constants of firearms that no measurement pins down.

/// Seconds between the rounds of one burst.
pub const BURST_GAP: f32 = 0.07;

/// Share of a full draw or charge under which releasing the trigger fires nothing, 0 to 1.
pub const LEAST_DRAW: f32 = 0.25;

/// Power of a round released at [`LEAST_DRAW`], as a share of a full one; it rises in a line to 1.
pub const WEAK_DRAW: f32 = 0.3;

/// Fall of a bullet, in metres per second squared: the game's flattened ballistic drop.
pub const BULLET_DROP: f32 = 4.5;

/// Fall of an arrow or a shell, in metres per second squared: slow, heavy rounds arc.
pub const LOB_DROP: f32 = 9.0;

/// Energy a launcher shell's blast carries at its centre, in joules.
pub const BLAST_JOULES: f32 = 420.0;

/// Share of the hip-fire cone a spread of pellets keeps when aimed down the sights, 0 to 1.
pub const PELLET_AIM: f32 = 0.5;

/// Seconds a round flies before it is dropped.
pub const FLIGHT: f32 = 2.0;
