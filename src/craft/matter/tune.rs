//! Tuning constants of matter: thresholds and shares no measurement pins down yet.

/// Share of strength and toughness a tissue keeps per kill grade (clean, good, poor), unitless.
pub const GRADE: [f32; 3] = [1.0, 0.85, 0.6];

/// Starlight a hide needs to sun-dry, the home planet receiving 1, unitless.
pub const SUN_FLUX: f64 = 0.5;

/// Mean ground temperature in kelvin above which the ground chars tissue like a fire: wood starts
/// to char near 570 K.
pub const FIRE_KELVIN: f64 = 600.0;

/// Mean ground temperature in kelvin under which a tissue freezes through and sets.
pub const FROST_KELVIN: f64 = 250.0;

/// Stiffness factor of freeze-setting, unitless: ice in the tissue stiffens it.
pub const FREEZE_STIFFNESS: f32 = 1.5;

/// Toughness factor of freeze-setting, unitless: frozen tissue cracks more easily.
pub const FREEZE_TOUGHNESS: f32 = 0.7;

/// Volume of one unit of loose matter in cubic metres: a tenth of a litre, a piece the size of a
/// fist. A unit of stone, ore, tissue or fungus weighs this volume of its material, so a unit of
/// ice weighs 92 g, of basalt 300 g and of ironstone 526 g.
pub const UNIT_VOLUME: f32 = 1.0e-4;

/// Torches one slot of the pack holds, a count: a bundle of sticks with their heads, bulkier than
/// loose wood.
pub const TORCH_STACK: u16 = 16;

/// The numbers of a glowcap, the flesh of a giant cave fungus: as dense as fresh mushroom, its mycelium a
/// soft, fibrous mat of a few megapascals, like the mycelium composites grown as leather and packing.
pub const GLOWCAP: super::Material = super::Material {
    density: 550.0,
    stiffness: 0.03,
    strength: 2.0,
    toughness: 0.3,
    hardness: 0.5,
    conductivity: 0.3,
};

/// Volume of one chopped log in cubic metres: two thirds of a litre, a split billet that weighs
/// 0.4 kg at the 600 kg per cubic metre of green softwood.
pub const LOG_VOLUME: f32 = 6.7e-4;

/// Lead cells one slot of the pack holds, a count: boxed cells, heavy and bulky.
pub const CELL_STACK: u16 = 16;
