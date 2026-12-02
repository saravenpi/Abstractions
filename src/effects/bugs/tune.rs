//! Tuning of the small life drawn around the player: how many, how far, how they move and when
//! they come out. Every value gives its unit.

/// Group slots: the most swarms, flutters, glows, crawls and skates drawn at once. Each is one
/// entity with one mesh, so one draw call.
pub const GROUPS: usize = 12;

/// Most members of one group. Each is two triangles and four vertices.
pub const MEMBERS: usize = 32;

/// Side in metres of the cubes of the lattice over the sea-level sphere that groups are rolled in.
pub const CELL: f64 = 16.0;

/// Metres along the ground from the camera within which the home of a group must lie.
pub const RANGE: f32 = 36.0;

/// Seconds between two censuses of the cells around the camera.
pub const CENSUS: f32 = 0.5;

/// Groups per cell where the place suits a habit fully at its hour.
pub const FILL: f32 = 0.7;

/// Angle in radians of one row of the 540-row picture at the default vertical field of view of
/// 75 degrees: 1.309 rad over 540 rows.
pub const ROW: f32 = 0.002_424;

/// Rows a member spans at least however far it is, so a far one is a speck and not nothing.
pub const LEAST_ROWS: f32 = 1.3;

/// Seconds a group takes to fade in or out.
pub const FADE: f32 = 1.5;

/// Metres from the robot within which members scatter.
pub const SCATTER: f32 = 3.5;

/// Acceleration in metres per second squared with which a member flees a robot right on it.
pub const FLEE: f32 = 40.0;

/// Metres from a lamp within which flyers circle it at night.
pub const LAMP_REACH: f32 = 14.0;

/// Metres from a lamp at which its visitors circle.
pub const LAMP_RING: f32 = 0.8;

/// Daylight, 0 to 1, under which lamps draw flyers.
pub const NIGHT: f32 = 0.3;

/// Metres from a group within which a flower draws its flutterers and pollinators.
pub const BLOOM_REACH: f32 = 12.0;

/// Rain, 0 to 1, from which no flyer is out.
pub const RAIN_OUT: f32 = 0.35;

/// Wind in metres per second from which no flyer is out; half of it starts to thin them.
pub const GALE: f32 = 7.0;

/// Share of the wind velocity a flyer drifts with, unitless.
pub const DRIFT: f32 = 0.3;

/// Air temperatures in kelvin over which small life wakes up: about 8 C to 24 C. Many insects
/// fly only from 10 to 15 C.
pub const WARM: (f32, f32) = (281.0, 297.0);

/// Air temperatures in kelvin over which small life fades in the heat: about 39 C to 53 C.
pub const HOT: (f32, f32) = (312.0, 326.0);

/// Heights in metres above sea level over which small life thins out to none, the last at the
/// ceiling of the ambient particles.
pub const THIN: (f32, f32) = (150.0, 400.0);

/// Seconds after a death before the flies of a carcass come. Blow flies come within minutes.
pub const CARRION_DELAY: f64 = 30.0;

/// Most carcasses read at once.
pub const CARRION: usize = 4;

/// Brightness of a glowing member at the top of its flash, in linear units of the unlit colour.
pub const GLOW: f32 = 5.0;

/// Seconds of one flash cycle of a glowing member, and of its flash: a firefly of home flashes
/// for a fraction of a second every five to six seconds.
pub const FLASH: (f32, f32) = (5.5, 0.5);

/// Wing beats per second of a flutterer: slower than the 6 to 15 of a butterfly of home, so the
/// beat reads at 60 frames per second.
pub const FLAP: f32 = 5.0;

/// Pull per second towards the mean velocity of the group: the alignment of boids.
pub const ALIGN: f32 = 1.2;

/// Share of its velocity a member loses per second: the drag that keeps a swarm hovering.
pub const DAMP: f32 = 2.0;
