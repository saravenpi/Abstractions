//! Tuning constants of the ship.

use crate::universe::STANDARD_GRAVITY;

/// Mass of the ship with its crew in kilograms: a small shuttle. The push of its engines on the
/// air under it is this times the acceleration it feels.
pub const SHIP_MASS: f32 = 15000.0;

/// Exhaust speed of the two main engines in metres per second: a specific impulse of 330 s
/// times standard gravity, a methane and oxygen engine at sea level, where Raptor 2 makes about
/// 327 s.
pub const MAIN_EXHAUST: f64 = 330.0 * STANDARD_GRAVITY;

/// Propellant in kilograms per second the two main engines burn together at full throttle, 45
/// each. The tanks are not modelled: the ship always flies on a full load.
pub const MAIN_FLOW: f64 = 90.0;

/// Push in newtons of the two main engines at full throttle: flow times exhaust speed, 291 kN.
pub const MAIN_THRUST: f64 = MAIN_FLOW * MAIN_EXHAUST;

/// Exhaust speed of the four lift nozzles in metres per second: a specific impulse of 240 s,
/// a pressure-fed hypergolic thruster at sea level, where SuperDraco makes about 235 s.
pub const LIFT_EXHAUST: f64 = 240.0 * STANDARD_GRAVITY;

/// Propellant in kilograms per second the four lift nozzles burn together at full push, 28 each.
pub const LIFT_FLOW: f64 = 112.0;

/// Push in newtons of the four lift nozzles at full push: flow times exhaust speed, 264 kN, 66
/// kN each, near the 71 kN of one SuperDraco. They alone hold a level ship up, so they decide
/// where it lifts off.
pub const LIFT_THRUST: f64 = LIFT_FLOW * LIFT_EXHAUST;

/// Acceleration of the main engines at full throttle on the bare hull in metres per second
/// squared: 19.4, a thrust to weight of 1.98 at standard gravity.
pub const MAIN_ACCEL: f64 = MAIN_THRUST / SHIP_MASS as f64;

/// Acceleration of the lift nozzles on the bare hull in metres per second squared, with the
/// assist off: 17.6, a thrust to weight of 1.79 at standard gravity, in the 1.5 to 2.5 of real
/// landers and jump jets. The bare hull lifts off any world up to 1.79 standard gravities, so
/// every home, at most 1.3, with 38 percent to spare.
pub const LIFT_ACCEL: f64 = LIFT_THRUST / SHIP_MASS as f64;

/// Metres above sea level of the orbit the climb of the autopilot flies to, when the air of the
/// planet ends below it.
pub const ORBIT_ALTITUDE: f64 = 200_000.0;

/// Metres the apoapsis and the periapsis of the orbit may be off the height asked for before the
/// climb counts as done.
pub const ORBIT_TOLERANCE: f64 = 10_000.0;

/// Seconds in which the climb closes the gap between the ship and the height of its orbit: the
/// climb speed is the gap over this time.
pub const CLIMB_TIME: f64 = 4.0;

/// Share of the height of the orbit at which the climb has the whole sideways speed of a
/// circular orbit. Under it the sideways speed grows with the square of the height.
pub const ORBIT_RAMP: f64 = 0.8;

/// Times the speed of a circular orbit at the local radius that the speed hold may fly in open
/// space, where that is more than its fixed top speed of 2,500 metres per second: a ship
/// climbing from a planet has to reach the speed of its orbit, and escapes it at 1.41 times that.
pub const ORBIT_CAP: f64 = 2.0;

/// Top speed in metres per second of the speed hold in open space, the one cap of the speed
/// rule: reached 48 km from the nearest surface, so a low orbit already flies at orbital speeds
/// and nothing jumps between flight near a planet and open space.
pub const SPACE_CAP: f64 = 30_000.0;

/// Times the speed at which the nose starts to glow that the assist and the autopilot fly in
/// air: the air is the brake, and heat is what it costs. At 1.4 times the onset the heating is
/// 2.7 times its first bound, a mild orange glow on the nose and the leading edges, as a real
/// return from orbit shows. A ship falling in faster keeps its speed and glows more.
pub const HEAT: f64 = 1.4;

/// Share of the Hill radius of a planet or a moon inside which it is the body the world streams.
pub const BODY_SWITCH: f64 = 0.1;

/// Seconds from arrival inside which a route names its destination to the world, so that the world
/// builds the drainage of its planet before the ship gets there. Untuned: a longer lead holds one planet's
/// drainage a little earlier, a shorter one leaves less time for the build.
pub const PREFETCH_SECONDS: f64 = 60.0;

/// Share of the Hill radius of a planet inside which it carries a ship across a gap in time.
pub const ESCORT: f64 = 0.5;

/// Metres past the footprint of the home base within which a landed ship stands at the base: the
/// rings of berths around it reach about 90 m, so the workshop builds fittings into its hold.
pub const DOCK_REACH: f64 = 100.0;
