//! The numbers of the 3D view of space: its camera, its pools and how the hands move it.

/// Vertical field of view of the camera of the map, in radians: about 34 degrees, narrow enough
/// that orbits keep their shape.
pub const FOV: f32 = 0.6;

/// Nearest depth in front of the camera at which something is still drawn, as a share of the
/// distance from the camera to its focus.
pub const NEAR: f64 = 0.05;

/// How far past the edge of the map a thing is still drawn, as a share of half the map.
pub const EDGE: f32 = 1.5;

/// Balls in the pool: the rows of a chart drawn at most.
pub const BALLS: usize = 64;

/// Orbits in the pool.
pub const RINGS: usize = 14;

/// Points an orbit is drawn with.
pub const RING_POINTS: usize = 48;

/// Points the course is drawn with, from the ship to where it leads.
pub const COURSE: usize = 32;

/// Markers in the pool: the ship first, then home, the players, the pins and the course.
pub const MARKS: usize = 16;

/// Names in the pool.
pub const LABELS: usize = 16;

/// Share of its tone a body keeps when it is drawn at its true size, larger than its mark: the
/// 8 percent of white of the flat map of a planet where nothing is painted.
pub const TRUE_SIZE: f32 = 0.08;

/// Side in pixels of one point of an orbit or of the course.
pub const POINT: f32 = 2.0;

/// Smallest and largest radius of an orbit drawn, in map units.
pub const RING: (f64, f64) = (4.0, 1440.0);

/// Closest the camera comes to its focus, in metres.
pub const NEAREST: f64 = 5.0e4;

/// Farthest the camera goes from its focus, in metres: about a hundred million light-years.
pub const FARTHEST: f64 = 1.0e24;

/// Yaw of the camera when the view opens, in radians.
pub const YAW: f32 = 0.5;

/// Height of the camera over the plane of the orbits when the view opens, in radians: 0 is edge
/// on, a quarter turn is straight above with north up.
pub const PITCH: f32 = 0.7;

/// Lowest the camera goes over the plane of the orbits, in radians.
pub const PITCH_MIN: f32 = 0.05;

/// Radians the view turns for each map unit of a drag.
pub const TURN: f32 = 0.012;

/// How fast the view closes the gap to its goal, per second, as on the charts.
pub const EASE: f32 = 12.0;

/// Gap to its goal, as a share, under which the view is there.
pub const THERE: f64 = 1.0e-4;

/// How many times the distance of the farthest row from the focus the camera stands back to
/// frame a chart.
pub const FRAME: f64 = 2.6;

/// Distance in metres the camera frames a chart from at least: a system, a galaxy and the
/// universe.
pub const ALONE: [f64; 3] = [1.0e12, 2.0e16, 1.0e22];

/// Share of the distance to the focus within which a row counts as the one looked at.
pub const AIMED: f64 = 0.25;

/// Radii of a planet from its centre under which the view hands over to its flat map.
pub const LAND: f64 = 2.5;

/// Radii of a planet from its centre the camera stands at when the view comes back out of its
/// flat map, or opens in orbit around it: past [`LAND`], so the view does not dive straight
/// back in.
pub const BACK: f64 = 4.0;

/// Share of the way out of a level from which its rows fade, to nothing at the edge: the rows
/// of a level framed from [`INSIDE`] are whole, and fade as the zoom carries them out.
pub const FADE_FROM: f64 = INSIDE;

/// Reaches of a system under which the view of a galaxy goes into the system, and past which
/// the view of a system comes out to its galaxy.
pub const SYSTEM: (f64, f64) = (2.0, 6.0);

/// Radii of a galaxy under which the view of the universe goes into the galaxy, and past which
/// the view of a galaxy comes out to the universe.
pub const GALAXY: (f64, f64) = (3.0, 6.0);

/// Share of the way out of a level the camera frames it from at most, so that a level just
/// framed is never left at once.
pub const INSIDE: f64 = 0.8;
