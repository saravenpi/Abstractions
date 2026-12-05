//! The files of the ground materials, embedded in the binary in the order of `lands::KINDS`.

/// The albedo of each ground material: 8-bit sRGB PNG, 1024 by 1024 texels.
pub const ALBEDO: [&[u8]; 8] = [
    include_bytes!("../../../assets/ground/rock-albedo.png"),
    include_bytes!("../../../assets/ground/cliff-albedo.png"),
    include_bytes!("../../../assets/ground/soil-albedo.png"),
    include_bytes!("../../../assets/ground/sand-albedo.png"),
    include_bytes!("../../../assets/ground/grass-albedo.png"),
    include_bytes!("../../../assets/ground/snow-albedo.png"),
    include_bytes!("../../../assets/ground/scree-albedo.png"),
    include_bytes!("../../../assets/ground/beach-albedo.png"),
];

/// The pack of each ground material: 8-bit linear RGBA PNG, 1024 by 1024 texels: the normal along the two
/// texture axes in red and green (OpenGL convention, Y up), the roughness in blue and the height in alpha.
pub const PACK: [&[u8]; 8] = [
    include_bytes!("../../../assets/ground/rock-pack.png"),
    include_bytes!("../../../assets/ground/cliff-pack.png"),
    include_bytes!("../../../assets/ground/soil-pack.png"),
    include_bytes!("../../../assets/ground/sand-pack.png"),
    include_bytes!("../../../assets/ground/grass-pack.png"),
    include_bytes!("../../../assets/ground/snow-pack.png"),
    include_bytes!("../../../assets/ground/scree-pack.png"),
    include_bytes!("../../../assets/ground/beach-pack.png"),
];
