//! Tuning values of the comets, each with its unit and where it comes from.

/// Fewest and most comets of a system near enough to the star to be seen. The Sun has hundreds of
/// known short-period comets, but only a few are bright at any time: these are the bright ones.
pub const COMETS: (u32, u32) = (2, 6);

/// Share of the comets that belong to the Jupiter family: aphelia near the giant, low tilts.
/// The rest are Halley-type: long periods and any tilt, backward orbits included.
pub const FAMILY_SHARE: f64 = 0.6;

/// Closest and farthest perihelion in astronomical units for a star of one Sun, scaled by the
/// square root of the luminosity like the snow line: every comet reaches its active zone.
pub const PERIHELION: (f64, f64) = (0.3, 2.5);

/// Aphelion of a Jupiter-family comet, in orbit radii of the giant that holds it, or in snow
/// line radii when the system has no giant.
pub const FAMILY_APHELION: (f64, f64) = (0.8, 1.3);

/// Aphelion of a Halley-type comet in snow line radii: 8 to 40 AU around the Sun.
pub const LONG_APHELION: (f64, f64) = (3.0, 15.0);

/// Rayleigh scale of the inclination in radians of the Jupiter family: a mean near 12 degrees.
pub const FAMILY_TILT: f64 = 0.17;

/// Smallest and largest nucleus radius in metres: Halley's is about 5.5 km on average.
pub const NUCLEUS: (f64, f64) = (500.0, 8000.0);

/// Distance in astronomical units, for a star of one Sun, inside which water ice sublimates and
/// a comet wakes: about 3 AU. It scales with the square root of the luminosity.
pub const WAKE: f64 = 3.0;

/// Speed of the stellar wind in metres per second: about 400 km/s for the Sun. It sweeps the ions
/// straight out, and with [`ION_LIFE`] it sets how far the ion tail reaches.
pub const WIND: f64 = 4.0e5;

/// Seconds an ion stays bright before the wind carries it out of sight: about a day. At unit
/// activity an ion tail reaches about 40 million kilometres.
pub const ION_LIFE: f64 = 1.0e5;

/// Share of the star's pull that its light cancels on the dust grains that make the visible dust
/// tail: grains about a micrometre wide.
pub const DUST_BETA: f64 = 0.5;

/// Seconds of dust a dust tail shows at full length: grains older than about three weeks have
/// spread too thin.
pub const DUST_AGE: f64 = 2.0e6;

/// Activity above which a comet's tails stop growing, in units of the activity at 1 AU of light.
/// At four times that light a tail is twice its full length, and a longer one would not show.
pub const REACH_CAP: f64 = 4.0;

/// Runge-Kutta steps along the flight of one dust grain.
pub const DUST_STEPS: u32 = 32;
