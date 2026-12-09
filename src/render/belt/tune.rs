//! Tuning of how rocks and comets are drawn, each value with its unit.

/// Reach of the rock query around the camera, in metres: 200,000 km, where a dark 1 km rock of a
/// belt is about as bright as the faintest star the naked eye sees.
pub const ROCK_REACH: f64 = 2.0e8;

/// Seconds of universe time between two rock queries. Rocks cross under 20 km in that time, a
/// ten-thousandth of the reach.
pub const ASK_EVERY: f64 = 1.0;

/// Share of [`ROCK_REACH`] the camera may move before the rocks are asked again.
pub const ASK_MOVE: f64 = 0.1;

/// Most rocks drawn at once, the nearest. The middle of a real belt holds about a hundred rocks
/// over 10 m in a ball of 200,000 km, nearly all too small and too far to see: the nearest are
/// the ones that can show.
pub const MOST_ROCKS: usize = 64;

/// Faintest apparent magnitude for which a rock too small to see is drawn as a dot: the naked
/// eye's limit.
pub const FAINTEST: f64 = 6.5;

/// Diameter in metres of a body of absolute magnitude 0 and albedo 1: `D = 1329 km / sqrt(p) *
/// 10^(-H / 5)` (Fowler and Chillemi 1992).
pub const MAGNITUDE_SIZE: f64 = 1.329e6;

/// Angular radius in radians of a dot: about a pixel, as the bodies draw far planets.
pub const DOT_ANGLE: f64 = 0.0035;

/// Radius of a coma in metres at unit activity.
pub const COMA: f64 = 2.5e7;

/// Minimum angular coma radius in radians for an awake comet so active comets remain visible
/// from across a star system.
pub const COMA_MIN_ANGLE: f32 = 0.0045;

/// Speed in metres per second at which dust leaves the nucleus sideways, which sets how wide the
/// dust tail spreads with age.
pub const SPREAD: f64 = 120.0;

/// Radius in metres of the ion tail at the nucleus: the width of the coma it grows from.
pub const ION_WIDTH: f64 = 1.6e7;

/// Points along the dust tail.
pub const TAIL_POINTS: usize = 16;

/// Sides of the tube a tail is drawn as.
pub const TAIL_SIDES: u32 = 16;

/// Seconds of universe time between two rebuilds of the tail curves: they change over days.
pub const TAIL_EVERY: f64 = 30.0;

/// Glow scale of a comet coma and tails at unit activity and 1 AU of light.
pub const TAIL_GLOW: f32 = 0.45;

/// Maximum linear glow scalar for a comet coma so perihelion comets stay luminous without flat clipping.
pub const COMA_CAP: f32 = 1.1;

/// Maximum linear glow scalar for a comet tail.
pub const TAIL_CAP: f32 = 0.55;

/// Albedo of a comet nucleus: as dark as charcoal, about 0.04 (Halley, Giotto 1986).
pub const NUCLEUS_ALBEDO: f32 = 0.04;

/// Subdivision level of an asteroid mesh drawn near the camera: 20 faces times 4 to the power of
/// the level, so 1280 faces, enough for the craters to show their rims.
pub const ROCK_LEVEL: u32 = 3;

/// Subdivision level of the coarse mesh of a rock too small to show its shape: 20 faces.
pub const COARSE_LEVEL: u32 = 0;

/// Stretch along the x, y and z axes of an elongated rock, as a share of its radius: the long
/// axis is twice the short one, as most small rocks are (Pravec and Harris 2000).
pub const STRETCH: [f32; 3] = [1.0, 0.7, 0.5];

/// Relief of each form, in the order of `Form`: the share of the radius the ridges push the
/// surface by, the share the crater bowls dig and rim it by, and the lowest light a cavity keeps
/// from 0 to 1.
pub const RELIEF: [[f32; 3]; 3] = [[0.12, 0.10, 0.55], [0.22, 0.14, 0.48], [0.18, 0.14, 0.50]];

/// Distance from the centre of a contact binary to the centre of each of its lobes, in radii of
/// the binary's unit size.
pub const CONTACT_OFFSET: f32 = 0.36;

/// Radius of each lobe of a contact binary, in radii of its unit size.
pub const CONTACT_LOBE: f32 = 0.55;

/// Width of the blend where the two lobes of a contact binary fuse at the neck, in radii.
pub const CONTACT_BLEND: f32 = 0.12;

/// Half the angle a rock may subtend before its coarse mesh serves, in radians: about 4 pixels of
/// a 1000 pixel screen at a 60 degree field of view.
pub const LOD_ANGLE: f64 = 0.004;

/// Bump amplitude of the fine pits of an asteroid in its radii, and the share of its albedo that
/// the mottle of its surface moves, from 0 to 1.
pub const GRAIN: [f32; 2] = [0.04, 0.25];
