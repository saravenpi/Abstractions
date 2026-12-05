//! The size of the HUD over the game, apart from the menus: a share of the size of the interface,
//! so a player can keep the menus readable and the HUD small.

/// The steps of the HUD size, in percent of the size of the interface, from the smallest.
pub const HUD_SIZES: [u8; 6] = [50, 60, 75, 90, 100, 125];

/// The usual HUD size, in percent: the size of the interface.
pub const HUD_USUAL: u8 = 100;

/// Returns the factor a HUD size of `percent` multiplies the scale of the interface by, a size
/// past the steps held to the first or the last.
pub fn hud_factor(percent: u8) -> f32 {
    f32::from(percent.clamp(HUD_SIZES[0], HUD_SIZES[HUD_SIZES.len() - 1])) / 100.0
}

/// Returns the step `dir` places from the step nearest `percent`, staying on the first and the
/// last.
pub fn hud_moved(percent: u8, dir: i32) -> u8 {
    let steps = HUD_SIZES.iter().enumerate();
    let near = steps
        .min_by_key(|(_, step)| step.abs_diff(percent))
        .map_or(4, |(at, _)| at);
    let last = HUD_SIZES.len() as i32 - 1;
    HUD_SIZES[(near as i32 + dir).clamp(0, last) as usize]
}
