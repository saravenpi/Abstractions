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

/// Wavelength of the mining laser in metres: an ytterbium fibre laser near 1 µm.
pub const WAVELENGTH: f32 = 1.0e-6;

/// Diameter in metres of the mirror that focuses the mining laser on the rock.
pub const MIRROR: f32 = 0.15;

/// Electric power in watts the mining laser draws while it fires.
pub const LASER_DRAW: f32 = 30_000.0;

/// Share from 0 to 1 of the electric power a fibre laser turns into light: about half. The rest
/// is waste heat the radiators must shed.
pub const LASER_EFFICIENCY: f32 = 0.5;

/// Mass in kilograms of the mining laser: its fibre modules, its mirror, its gimbal and its cold
/// plate.
pub const LASER_MASS: f32 = 600.0;

/// Intensity in watts per square metre under which rock conducts the heat of a beam away faster
/// than it spalls: 1 kW per square centimetre, the low end of the 1 to 5 kW/cm² that a continuous
/// laser needs to spall sandstone and shale without melting them, dwell time held short (US patent
/// 7,487,834 B2, Batarseh and others).
pub const ONSET: f32 = 1.0e7;

/// Energy in joules a laser spends to spall one cubic metre of rock: about 1 kJ per cubic
/// centimetre, the low end of laser rock drilling, where the rock cracks off in flakes instead of
/// melting.
pub const SPALL: f32 = 1.0e9;

/// Mass in kilograms of the collector: a boom, a net and its winch.
pub const COLLECTOR_MASS: f32 = 250.0;

/// Electric power in watts the winch of the collector draws, all of it waste heat in the end.
pub const COLLECTOR_DRAW: f32 = 1_500.0;

/// Farthest in metres from the middle of the ship the collector reaches for a loose heap.
pub const COLLECTOR_REACH: f32 = 30.0;

/// Joules that boil one kilogram of sea water off from 288 K: 85 K at 4,186 J/(kg K), then 2.257 MJ
/// to vaporise it. Water absorbs 1 µm light within centimetres, 0.36 per centimetre (Hale and
/// Querry 1973), so the beam stops at the surface of the sea.
pub const WATER_BOIL: f32 = 4_186.0 * 85.0 + 2.257e6;

/// Joules that warm one kilogram of ice from 250 K to its melting point: 23 K at 2,100 J/(kg K).
pub const ICE_WARM: f32 = 2_100.0 * 23.0;

/// Latent heat of fusion of ice in joules per kilogram.
pub const ICE_FUSION: f32 = 334_000.0;

/// Latent heat of sublimation of ice in joules per kilogram, near 250 K.
pub const ICE_SUBLIMATION: f32 = 2.834e6;

/// Air pressure, in Earth atmospheres at sea level, of the triple point of water: 611.657 Pa over
/// 101,325 Pa. Under it ice turns to vapour without melting.
pub const TRIPLE: f64 = 611.657 / 101_325.0;
