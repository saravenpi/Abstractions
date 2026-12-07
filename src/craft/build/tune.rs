//! Tuning constants of builds: the robot's arm and the shapes no measurement pins down yet.

use std::f32::consts::PI;

/// Swing constant C of the tip speed law v = C / (I + I_hand)^0.27, in m/s·(kg·m²)^0.27: a 0.32
/// kg·m² build reaches 14.4 m/s at 0.6 m, about 24 rad/s.
pub const TIP_C: f32 = 10.8;

/// Exponent of the tip speed law, unitless (Cross and Bower).
pub const TIP_POWER: f32 = 0.27;

/// Moment of inertia of the hand and wrist about the grip, in kg·m².
pub const HAND_INERTIA: f32 = 0.02;

/// Torque one hand holds level, in newton metres.
pub const ONE_HAND: f32 = 15.0;

/// Torque two hands hold level, in newton metres.
pub const TWO_HANDS: f32 = 30.0;

/// Effective mass of the arm behind a thrust or a throw, in kilograms.
pub const ARM_MASS: f32 = 1.0;

/// Work the arm puts into a thrust, in joules.
pub const THRUST_ENERGY: f32 = 60.0;

/// Work the arm puts into a throw, in joules.
pub const THROW_ENERGY: f32 = 400.0;

/// Arc a swing accelerates over, in radians.
pub const SWING_ARC: f32 = PI / 2.0;

/// Wedge angle of an edge, in radians (30°).
pub const EDGE_ANGLE: f32 = PI / 6.0;

/// Wedge angle of a point, in radians (25°).
pub const POINT_ANGLE: f32 = 25.0 * PI / 180.0;

/// Length of edge that bites into a target, in metres.
pub const ENGAGE: f32 = 0.05;

/// Stiffness under which a layer bruises rather than breaks under a blunt blow, in gigapascals.
pub const SOFT: f32 = 1.0;

/// Share of momentum a blow keeps through each layer, unitless (Dwarf Fortress loses about 5 %).
pub const KEPT: f32 = 0.95;

/// Duration of an impact, in seconds: the force on the joints is momentum over this time.
pub const CONTACT: f32 = 0.002;

/// Depth of the socket that holds a head or a counterweight on the shaft, in metres.
pub const SOCKET: f32 = 0.04;

/// Shear strength of a bare friction fit with no binding, in megapascals.
pub const FIT_SHEAR: f32 = 1.0;

/// Share of its strength a binding holds in shear, unitless, kept within 5 to 20 MPa.
pub const BIND_SHARE: f32 = 0.25;

/// Weakest and strongest shear of a sinew or resin binding, in megapascals.
pub const BIND_SHEAR: [f32; 2] = [5.0, 20.0];

/// Exponent of joint life against its safety margin, unitless: life in hits = margin^power.
pub const WEAR_POWER: f32 = 6.0;

/// Fewest blows an edge lasts before it is dull, in blows. Fatigue alone gives a glass edge
/// (obsidian, K_IC 0.75) less than one blow; a knapped blade does cut a few times before its edge
/// has chipped away, so the most brittle edges are held to this.
pub const EDGE_FLOOR: f32 = 8.0;

/// Drag coefficient of a spear in flight, unitless.
pub const DRAG: f32 = 0.8;

/// Distance a thrown spear is judged at, in metres.
pub const THROW_RANGE: f32 = 15.0;

/// Air density at home sea level, in kilograms per cubic metre.
pub const SEA_AIR: f64 = 1.225;

/// Shaft length from which an edge on a haft is a glaive, in metres: longer than the blade of
/// a greatsword.
pub const POLE: f32 = 1.2;

/// Grip length of a plain design, in metres.
pub const GRIP: f32 = 0.12;

/// Shaft diameter per metre of shaft of a plain design, unitless, kept within [`BORE`].
pub const SLENDER: f32 = 1.0 / 30.0;

/// Thinnest and thickest shaft, in metres.
pub const BORE: [f32; 2] = [0.012, 0.04];

/// Share of the mass of the logs that sawing planks and sticks loses to kerf, slabs and trim: a
/// sawmill recovers about half of a log as lumber.
pub const SAW: f32 = 0.5;

/// Share of the mass of the wood that charring loses as water, tar and gas: a kiln leaves about a
/// quarter of the dry wood as charcoal.
pub const CHAR: f32 = 0.75;

/// Share of the mass that milling and mixing powder loses as dust.
pub const MILL: f32 = 0.05;

/// Share of the mass of the boards and the metal that joinery loses as offcuts and shavings.
pub const JOIN: f32 = 0.1;

/// Share of the hide that cutting and sewing a bag trims away.
pub const SEW: f32 = 0.15;

/// Share of the metal that casting loses to the sprue, the runners and the flash.
pub const CAST: f32 = 0.1;

/// Share of the ore that smelting and forging lose as slag, scale and filings: a weapon, a tool or
/// a plate of armour.
pub const FORGE: f32 = 0.2;

/// Share of the ore that smelting and machining a fitting of the ship lose as slag and swarf.
pub const MACHINE: f32 = 0.1;
