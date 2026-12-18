//! Mipmaps of the ground textures, made on the CPU at load with a box filter: each level averages the four
//! texels under each of its own. Colour is averaged as light, in linear values, so the last level of an
//! albedo is the mean colour of the material, the one the far ground is painted with.

/// Bytes of one RGBA8 texel.
const TEXEL: usize = 4;

/// Returns the linear value of each 8-bit sRGB level.
pub fn linear_table() -> [f32; 256] {
    std::array::from_fn(|level| {
        let s = level as f32 / 255.0;
        match s <= 0.04045 {
            true => s / 12.92,
            false => ((s + 0.055) / 1.055).powf(2.4),
        }
    })
}

/// Returns the 8-bit sRGB level nearest to the linear value `value`.
fn srgb_level(value: f32) -> u8 {
    let v = value.clamp(0.0, 1.0);
    let s = match v <= 0.003_130_8 {
        true => v * 12.92,
        false => 1.055 * v.powf(1.0 / 2.4) - 0.055,
    };
    (s * 255.0).round() as u8
}

/// Returns the number of levels of a square texture of side `side`, from the full size down to one texel.
pub fn levels(side: u32) -> u32 {
    side.max(1).ilog2() + 1
}

/// Returns channel `c` of the texel at `x`, `y` of the level under a level of side `half`, from the four
/// texels of `level` it covers: averaged as light when `table` holds the linear values of sRGB levels and the
/// channel is a colour, else as plain numbers.
fn texel(
    level: &[u8],
    half: usize,
    (x, y, c): (usize, usize, usize),
    table: Option<&[f32; 256]>,
) -> u8 {
    let side = half * 2;
    let at = |dx: usize, dy: usize| level[((2 * y + dy) * side + 2 * x + dx) * TEXEL + c];
    let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
    match table.filter(|_| c < 3) {
        Some(table) => srgb_level(four.iter().map(|&b| table[usize::from(b)]).sum::<f32>() / 4.0),
        None => ((four.iter().map(|&b| u32::from(b)).sum::<u32>() + 2) / 4) as u8,
    }
}

/// Returns `level`, RGBA8 texels of a square of side `side`, halved by the box filter: averaged as light
/// when `table` holds the linear values of sRGB levels, else as numbers.
fn halve(level: &[u8], side: usize, table: Option<&[f32; 256]>) -> Vec<u8> {
    let half = side / 2;
    let mut out = vec![0; half * half * TEXEL];
    for (i, byte) in out.iter_mut().enumerate() {
        let (pixel, c) = (i / TEXEL, i % TEXEL);
        *byte = texel(level, half, (pixel % half, pixel / half, c), table);
    }
    out
}

/// Returns the full chain of levels of `level`, RGBA8 texels of a square of side `side`, one after the other
/// from the full size down to one texel: the colour averaged as light when `srgb`, else as numbers.
pub fn chain(level: Vec<u8>, side: u32, srgb: bool) -> Vec<u8> {
    let table = srgb.then(linear_table);
    let mut side = side as usize;
    let mut all = Vec::with_capacity(level.len() * 4 / 3 + TEXEL);
    all.extend_from_slice(&level);
    let mut current = level;
    while side > 1 {
        current = halve(&current, side, table.as_ref());
        side /= 2;
        all.extend_from_slice(&current);
    }
    all
}
