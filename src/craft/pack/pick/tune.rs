//! Tuning constants of how breaking stone and ground feels: the cracks, the hit-stop, the kick of
//! the camera, the debris and the sparks; and of what one blow on the ground removes: the energy a
//! cubic metre of soil or stone takes to break.

/// Depth under the first ground above which a dig is in soil, in metres: deeper, it is stone.
pub const SOIL_DEPTH: f32 = 0.6;

/// Mohs hardness of soil, which cracks in few blows.
pub const SOIL_MOHS: f32 = 2.0;

/// Seconds without a blow after which a crack is forgotten.
pub const CRACK_IDLE: f32 = 3.0;

/// Farthest a blow on the ground may land from the crack under way and still work on it, in metres.
pub const FACE_SPAN: f64 = 0.75;

/// Most blows anything takes to break, unitless: the three stages of a crack, then the break.
pub const MOST_BLOWS: u8 = 4;

/// Mohs hardness each further blow to break stands for, unitless.
pub const MOHS_PER_BLOW: f32 = 3.0;

/// Seconds the world pauses after a blow on stone of no hardness, and what each degree of Mohs
/// adds, in seconds.
pub const STOP: (f32, f32) = (0.03, 0.006);

/// How much harder a blow that breaks kicks the camera than one that only cracks, unitless.
pub const KICK_BREAK: f32 = 1.6;

/// Most chunks of debris one break throws, and how many the pool holds at once.
pub const DEBRIS: (usize, usize) = (8, 64);

/// Seconds a chunk of debris lies before it is taken away.
pub const DEBRIS_LIFE: f32 = 20.0;

/// Speed chunks of debris leave the break at, in metres per second.
pub const DEBRIS_SPEED: f32 = 2.8;

/// Smallest and largest side of a chunk of debris, in metres.
pub const DEBRIS_SIZE: (f32, f32) = (0.05, 0.12);

/// Restitution and friction of a chunk of debris on the ground, unitless: stone bounces a little and
/// stays where it rolls.
pub const DEBRIS_BOUNCE: (f32, f32) = (0.3, 0.8);

/// Linear RGB of a clod of soil.
pub const DIRT: [f32; 3] = [0.28, 0.22, 0.16];

/// Half the side of the crack drawn on what is struck, in metres, and how far it stands off the
/// surface toward the eye.
pub const CRACK_SIZE: (f32, f32) = (0.3, 0.02);

/// Depth and radius in metres of the crater one bite of a mining laser leaves: about 1.3 litres,
/// some 4 kg of basalt, which one laser spalls in about a minute and a half up close.
pub const BITE: (f32, f32) = (0.06, 0.15);

/// How far into the ground a blow reads the stone it breaks, in metres, for a pick or a hammer, any
/// other tool and bare hands: under the soil it reads the stone that far down.
pub const REACH: (f32, f32, f32) = (0.85, 0.60, 0.48);

/// Compressive strength of a stone over its tensile strength, unitless. Brittle rock is about ten
/// times stronger in compression than in tension; the game keeps the tensile strength of each stone
/// in [`crate::craft::matter::Material::strength`]. Check against basalt: 25 MPa in tension gives
/// 250 MPa in compression, inside the 100 to 350 MPa that Attewell and Farmer give for basalt
/// (https://www.geoengineer.org/education/laboratory-testing/unconfined-compression-test).
pub const COMPRESSIVE_PER_TENSILE: f32 = 10.0;

/// Share of the compressive strength of intact stone that the rock mass a pick works on keeps,
/// unitless. A blow breaks the rock along the joints it already has, so it needs the strength of the
/// rock mass, not of a sound sample: the generalised Hoek-Brown criterion gives it as s^a times the
/// intact strength, with s = exp((GSI - 100) / 9) and a = 1/2 + (exp(-GSI / 15) - exp(-20 / 3)) / 6
/// (Hoek, Carranza-Torres and Corkum 2002,
/// https://www.rocscience.com/assets/resources/learning/hoek/Hoek-Brown-Failure-Criterion-2002.pdf).
/// A blocky, weathered rock mass near the surface, GSI 25, keeps about 0.012. The energy one cubic
/// metre takes to break is then that strength: the specific energy of breaking rock tends to its
/// compressive strength (Teale 1965, https://doi.org/10.1016/0148-9062(65)90022-7).
pub const ROCK_MASS: f32 = 0.012;

/// Energy a blow spends on each cubic metre of firm soil it loosens, in joules per cubic metre. A
/// worker with a pick and a shovel moves about 3 to 9 cubic metres of soil a day (ILO ASIST
/// productivity norms, https://webapps.ilo.org/public/spanish/employment/recon/eiip/download/tasas.pdf):
/// some 3,000 blows of about 80 J for 4 cubic metres, about 50 kJ per cubic metre, two litres a blow.
pub const SOIL_ENERGY: f32 = 5.0e4;

/// Density of the loose soil a blow throws out, in kilograms per cubic metre.
pub const SOIL_DENSITY: f32 = 1600.0;

/// How much more of its energy a blow puts into the ground for each tier its pick stands above what
/// the stone needs, unitless: a harder edge goes in and glances off less.
pub const EDGE_GAIN: f32 = 0.5;

/// Pits whose work is kept at once: the oldest is forgotten past it.
pub const PITS: usize = 64;

/// Radius of the sphere that carves a pit, in quarter lattice cells: half a cell, so one lattice
/// point turns to air and its neighbours stay solid.
pub const PIT_Q4: u16 = 2;

/// Impact energy of one blow of the electric breaker, in joules: a demolition hammer of the 11 kg
/// class, the Bosch GSH 11 VC, strikes 23 J
/// (https://www.bosch-professional.com/gb/en/products/x-0611336060).
pub const BREAKER_BLOW: f32 = 23.0;

/// Blows of the electric breaker each second at full speed: 1,670 blows a minute, the top of the
/// 900 to 1,670 of the same hammer.
pub const BREAKER_RATE: f32 = 1670.0 / 60.0;

/// Electric power the breaker draws while it runs, in watts: the 1,700 W rated input of the same
/// hammer. It puts about 640 W into the ground, [`BREAKER_BLOW`] times [`BREAKER_RATE`].
pub const BREAKER_DRAW: f32 = 1700.0;
