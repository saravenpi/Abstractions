//! Declarative table of approved aerospace `.glb`/`.gltf` props for the home base.

/// Where a prop's coordinates are anchored before placement in the base frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropSite {
    /// Inside the habitat, in habitat-local metres, hidden when the player is far.
    Inside,
    /// Attached to the habitat exterior, in habitat-local metres, always visible with the base.
    Habitat,
    /// On the yard terrain (`pos.xz()` is habitat-local XZ, `pos.y` is height above local ground).
    YardGround,
    /// Mounted on the top of the yard comms mast (`pos` is offset from the mast top).
    MastTop,
}

/// Declarative entry describing an optional `.glb`/`.gltf` aerospace prop for the base.
#[derive(Debug, Clone, Copy)]
pub struct BaseProp {
    /// Asset-relative path under `assets/`.
    pub path: &'static str,
    /// Coordinate anchor for this prop.
    pub site: PropSite,
    /// Local position in metres relative to `site`.
    pub pos: [f32; 3],
    /// Rotation around +Y in degrees.
    pub yaw_deg: f32,
    /// Desired real-world height in metres after normalization.
    pub target_height: f32,
    /// Whether the prop's bottom Y rests flush at local `0.0` (true) or centres vertically (false).
    pub grounded: bool,
}

/// Builds a grounded [`BaseProp`] declaration.
const fn prop(
    path: &'static str,
    site: PropSite,
    pos: [f32; 3],
    yaw_deg: f32,
    target_height: f32,
) -> BaseProp {
    BaseProp {
        path,
        site,
        pos,
        yaw_deg,
        target_height,
        grounded: true,
    }
}

/// Declarative table of approved aerospace props spawned automatically when present on disk.
pub const PROPS: &[BaseProp] = &[
    prop(
        "models/base/metal_office_desk/metal_office_desk.gltf",
        PropSite::Inside,
        [1.1, 0.0, -3.85],
        0.0,
        0.78,
    ),
    prop(
        "models/base/classic_laptop/classic_laptop.gltf",
        PropSite::Inside,
        [0.95, 0.78, -3.8],
        12.0,
        0.28,
    ),
    prop(
        "models/base/bench_vice_01/bench_vice_01.gltf",
        PropSite::Inside,
        [-6.22, 0.92, 1.05],
        90.0,
        0.22,
    ),
    prop(
        "models/base/pistol_grip_tool.glb",
        PropSite::Inside,
        [-6.25, 0.92, -0.35],
        -35.0,
        0.22,
    ),
    prop(
        "models/base/crew_lock_bag.glb",
        PropSite::Inside,
        [5.43, 0.04, 3.85],
        0.0,
        0.55,
    ),
    prop(
        "models/base/crew_lock_bag.glb",
        PropSite::Inside,
        [-1.85, 0.0, -3.25],
        15.0,
        0.55,
    ),
    prop(
        "models/base/exterior_aircon_unit/exterior_aircon_unit.gltf",
        PropSite::Habitat,
        [-4.9, 0.4, -4.85],
        180.0,
        0.85,
    ),
    prop(
        "models/base/tall_dish.glb",
        PropSite::MastTop,
        [0.0, -0.2, 0.0],
        35.0,
        2.4,
    ),
    prop(
        "models/base/server_rack.glb",
        PropSite::Inside,
        [6.1, 0.0, -3.78],
        0.0,
        2.1,
    ),
    prop(
        "models/base/oxygen_tank.glb",
        PropSite::Inside,
        [4.88, 0.04, 3.85],
        0.0,
        1.35,
    ),
    prop(
        "models/base/oxygen_tank.glb",
        PropSite::YardGround,
        [15.5, 0.0, -24.5],
        0.0,
        1.35,
    ),
    prop(
        "models/base/tool_chest.glb",
        PropSite::Inside,
        [-6.35, 0.0, -2.65],
        90.0,
        0.95,
    ),
    prop(
        "models/base/crate.glb",
        PropSite::Inside,
        [-4.45, 0.0, 3.65],
        12.0,
        0.65,
    ),
    prop(
        "models/base/crate.glb",
        PropSite::YardGround,
        [8.2, 0.0, 3.0],
        -18.0,
        0.65,
    ),
    prop(
        "models/base/pelican_case.glb",
        PropSite::Habitat,
        [0.55, 0.0, 4.85],
        22.0,
        0.35,
    ),
    prop(
        "models/base/solar_panel.glb",
        PropSite::YardGround,
        [-10.5, 0.0, -10.0],
        0.0,
        1.8,
    ),
    prop(
        "models/base/hydroponics_facility.glb",
        PropSite::YardGround,
        [17.0, -0.06, 0.0],
        -90.0,
        4.5,
    ),
];
