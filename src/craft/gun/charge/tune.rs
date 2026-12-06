//! Tuning of the blasting charge, in physical units, with where each number comes from.

/// Energy of one kilogram of TNT, in joules: 4,184 J a gram by convention
/// (https://en.wikipedia.org/wiki/TNT_equivalent).
pub const TNT_JOULES: f32 = 4.184e6;

/// Relative effectiveness of black powder against TNT, unitless: 0.55 on the same page. The powder
/// of the charge is read as black powder.
pub const POWDER_RE: f32 = 0.55;

/// Energy of one kilogram of ANFO, in joules: 3.7 MJ, the value Dyno Nobel rates its explosives
/// against:
/// https://www.dynonobel.com.au/siteassets/brochures/surface-mining-products-services-and-reference-guide.pdf
/// The powder factors below are given in kilograms of ANFO.
pub const ANFO_JOULES: f32 = 3.7e6;

/// Powder factor of the softest rock, in kilograms of ANFO per cubic metre, and the slope it rises
/// by with the compressive strength of the rock, in kilograms per cubic metre per megapascal. The
/// typical powder factors of mass blasts are 0.25 to 0.35 kg/m³ in soft rock such as sandstone and
/// shale, 0.4 to 0.5 in medium rock and 0.7 to 0.8 in hard rock such as granite, dolerite and hard
/// basalt, in the blasting guide of Dyno Nobel
/// (https://www.leg.mn.gov/docs/2015/other/150681/PFEISref_1/Dyno%20Nobel%202010.pdf). A line
/// through about 50, 100 and 200 MPa for those three gives 0.30, 0.45 and 0.75 kg/m³; past the
/// strength of granite it is drawn on, unmeasured.
pub const POWDER_FACTOR: (f32, f32) = (0.15, 0.003);

/// Powder factor of soil, in kilograms of ANFO per cubic metre: 0.2, in the 0.15 to 0.25 of very
/// soft ground such as chalk on the same table.
pub const SOIL_FACTOR: f32 = 0.2;

/// Length of the fuse of a charge, in metres.
pub const FUSE_LENGTH: f32 = 0.1;

/// Speed a safety fuse burns at, in metres per second: about a centimetre a second
/// (https://en.wikipedia.org/wiki/Safety_fuse). A fuse of [`FUSE_LENGTH`] burns ten seconds.
pub const FUSE_SPEED: f32 = 0.01;

/// Scaled distance at which the blast of a charge falls to 35 kPa of overpressure, in metres per
/// cube root of a kilogram of TNT: the peak overpressure of Kinney and Graham,
/// p / p0 = 808 (1 + (Z / 4.5)²) / (√(1 + (Z / 0.048)²) √(1 + (Z / 0.32)²) √(1 + (Z / 1.35)²))
/// (https://www.dlubal.com/en/support-and-learning/support/formulas/000875), with p0 = 101.3 kPa,
/// gives 35 kPa, where an eardrum may burst, at Z = 4.54. Inside it the blast hurts.
pub const HURT_Z: f32 = 4.54;

/// Heaps the rubble of a blast falls in, around the hole.
pub const HEAPS: usize = 6;

/// Share of the sphere carved by a blast that lies under the face, unitless: the sphere is centred
/// half its radius under the point the charge lies on, and the cap above the face, half a radius
/// high, holds 5/32 of it.
pub const UNDER: f32 = 27.0 / 32.0;
