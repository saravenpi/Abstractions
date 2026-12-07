//! Tuning constants of a touchdown taken by the whole body: the hard crouch, the roll, the tumble
//! and the skid.

/// Ground speed in meters per second under which a landing roll of the gear is taken as a hard
/// crouch on the spot instead: there is no way to roll along.
pub const ROLL_AHEAD: f32 = 5.0;

/// Speed in meters per second lost into the ground above which a landing roll turns into a
/// tumble, and the speed some way under it where the limbs start to flail.
pub const TUMBLE_LOST: (f32, f32) = (18.0, 24.0);

/// Share of the way from the tuck of a roll to the flung-out limbs a tumbling body flails: a
/// body flung straight out would bounce the pelvis up and down as it turns.
pub const FLAIL: f32 = 0.6;

/// Radius in meters of the body tumbling over the ground: the trunk turns once per this many
/// meters times a full turn, rounded to whole turns.
pub const TUMBLE_RADIUS: f32 = 0.6;

/// Landing hardness, from 0 to 1, at which the first hand and then both hands reach the ground.
pub const HANDS: (f32, f32) = (0.45, 0.8);

/// How much deeper than the crouch a hard landing presses the pelvis down, in meters, and how
/// far the trunk leans forward over the knees, in radians, with both hands on the ground.
pub const HANDS_DOWN: (f32, f32) = (0.23, 0.8);

/// Seconds the landing mode is held at most, on top of the soft hold, after the hardest landing.
pub const LAND_HOLD: f32 = 0.45;

/// Fastest the trunk turns in a roll or a tumble, in radians per second: a roll starts at about
/// this, a tumble is held to it and catches up as the body slows.
pub const SPIN_MAX: f32 = 33.0;

/// Speed in metres per second the body must move at for a roll to read its turns from the way it
/// goes; slower, as a dash comes to rest, it keeps the turns it was making.
pub const SPIN_HELD: f32 = 1.0;

/// Spring rate per second at which a trunk left part way through a turn finishes it.
pub const SETTLE_RATE: f32 = 12.0;

/// Seconds the body takes at least, in the air, to change from coming in upright to coming in
/// flat, or back.
pub const LAIN_SECONDS: f32 = 0.4;

/// Seconds a change into or out of a roll or a skid takes: longer than the long blend, so that
/// going down flat from a glide or rising from the belly never jumps a joint. The turn of a roll
/// does not wait for it.
pub const RISE_SECONDS: f32 = 0.9;

/// Seconds a change between the feet and a roll takes, when nothing of the air, the water or a
/// skid is in the pose: a dodge tucks and gets up at once. Under a quarter second a joint would
/// jump more than a blend may in a frame.
pub const ROLL_SECONDS: f32 = 0.26;

/// Seconds at the start of a dodge before the trunk turns, while the body dips into its tuck,
/// and at its end after the turn, while it opens to get up: the anticipation of the roll, kept
/// short since the player asked for it.
pub const DODGE_TURN: (f32, f32) = (0.09, 0.02);

/// Radius in metres of the tucked body of a dodge rolling over the ground like a wheel: the trunk
/// turns once per this times a full turn, 3.5 m, of the dash.
pub const ROLL_RADIUS: f32 = 0.55;

/// Share of the turn of a dodge, at each end, over which the trunk speeds up and slows down; in
/// between it turns at an even rate of 1.25 times the mean, where a Hermite ease peaked at 1.5
/// times and showed about 50 degrees a frame mid-roll at 30 frames a second.
pub const TURN_EASE: f32 = 0.2;
