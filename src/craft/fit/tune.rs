//! Tuning constants of the fittings and of the bare hull they mount on.

/// Stefan-Boltzmann constant in watts per square metre per kelvin to the fourth.
pub const SIGMA: f32 = 5.670_374e-8;

/// Emissivity of a radiator face, from 0 to 1: a white ceramic or a black anodised coating
/// radiates about nine tenths of what a black body does.
pub const EMISSIVITY: f32 = 0.9;

/// Faces of a radiator panel that see open space: both.
pub const FACES: f32 = 2.0;

/// Electric power of the reactor of the bare hull in watts: what every fitting draws from.
pub const REACTOR: f32 = 40_000.0;

/// Waste heat of the bare hull in watts: the losses of its reactor, its cockpit and its
/// avionics, which its skin radiator sheds.
pub const HULL_HEAT: f32 = 12_000.0;

/// Area in square metres and temperature in kelvin of the radiator panels of the bare hull, set
/// in its skin: 6 m2 at 400 K shed about 15.7 kW from both faces.
pub const HULL_RADIATOR: (f32, f32) = (6.0, 400.0);

/// Cargo slots of the hold of a bare hull: two chests of room.
pub const BASE_CARGO: usize = 48;

/// Cargo slots one cargo bay adds to the hold.
pub const BAY_CARGO: usize = 16;

/// Mass in kilograms of an empty cargo bay: an aluminium box of about 6 m3 with its frame and
/// its doors.
pub const BAY_MASS: f32 = 1_200.0;

/// Area in square metres, temperature in kelvin and areal mass in kilograms per square metre of
/// a radiator panel: aluminium fins and heat pipes at 500 K.
pub const RADIATOR: (f32, f32, f32) = (4.0, 500.0, 10.0);

/// Area in square metres, temperature in kelvin and areal mass in kilograms per square metre of
/// a hot radiator: tungsten fins that glow at 1,000 K and weigh three times as much.
pub const HOT_RADIATOR: (f32, f32, f32) = (2.0, 1_000.0, 30.0);

/// Mass in kilograms of the boom, the pump and the pipes that every radiator carries besides its
/// panel.
pub const RADIATOR_PLANT: f32 = 30.0;

/// Electric power in watts the coolant pump of a radiator draws.
pub const PUMP: f32 = 400.0;

/// Most mass in kilograms a fixed mount carries: it is bolted to the frame of the hull.
pub const FIXED_BEARS: f32 = 3_000.0;

/// Most mass in kilograms a turret carries: its ring turns, and takes less.
pub const TURRET_BEARS: f32 = 800.0;
