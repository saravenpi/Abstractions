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

/// Share of its damage a round keeps once it has flown [`FALLOFF_FAR`] times its gun's range, 0 to 1.
pub const FALLOFF_FLOOR: f32 = 0.25;

/// Distance, as a multiple of its gun's range, at which a round's damage reaches [`FALLOFF_FLOOR`].
pub const FALLOFF_FAR: f32 = 2.0;

/// Seconds a round flies before it is dropped.
pub const FLIGHT: f32 = 2.0;

/// How far the view is searched for the point the crosshair aims at, in metres: past the flight
/// of the fastest round.
pub const AIM_RANGE: f32 = 400.0;

/// How far ahead of the muzzle along the view an aimed point must lie for a round to fly to it, in
/// metres: a leaf between the camera and the robot lies behind the muzzle, while a small animal at
/// the feet seen from above lies a few tens of centimetres ahead of it.
pub const AIM_SHORT: f32 = 0.1;

/// Frames a muzzle flash is lit, whatever the frame rate.
pub const FLASH_FRAMES: u32 = 3;

/// Peak luminous intensity of the light of a muzzle flash, in lumens.
pub const FLASH_LIGHT: f32 = 16_000.0;

/// Width and length of the flame of a muzzle flash at its usual size, in metres.
pub const FLAME: (f32, f32) = (0.07, 0.22);

/// Trauma a shot of a gun of kick 1 gives the camera, 0 to 1: the shake grows with its square.
pub const KICK_TRAUMA: f32 = 0.16;

/// Seconds the kick of a shot shakes the camera.
pub const KICK_SECONDS: f32 = 0.12;

/// Spent casings that fly or lie at once: a new one past this takes the place of the oldest.
pub const CASINGS: usize = 24;

/// Radius and length of a spent casing, in metres.
pub const CASING_SIZE: (f32, f32) = (0.0045, 0.03);

/// Seconds a spent casing stays, flying and lying, before it is let go.
pub const CASING_LIFE: f32 = 8.0;

/// Share of its speed into the ground a casing keeps when it bounces off it.
pub const CASING_BOUNCE: f32 = 0.35;

/// Share of its speed along the ground and of its spin a casing keeps at each touch of the ground.
pub const CASING_GRIP: f32 = 0.6;

/// Speed under which a casing that touches the ground comes to rest, in metres per second.
pub const CASING_SETTLE: f32 = 0.4;

/// Speeds a casing is thrown out of the ejection port with: to the right, up and back, in metres
/// per second.
pub const CASING_THROW: [f32; 3] = [2.4, 1.6, 0.4];
