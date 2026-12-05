//! One impact sound as it crosses to the audio thread: which recipe, on what, how heavy, how loud,
//! how big, which of its variants and the seed that scatters its layers. Where it is travels with it
//! as a [`crate::audio::Sound`].

use super::kind::{Kind, Matter};

/// Width in bits of each packed field, in the order kind, matter, heft, level, size, variant, seed.
const WIDTHS: [u32; 7] = [6, 4, 2, 5, 6, 2, 8];

/// Steps the level is stored in.
const LEVELS: f32 = 31.0;

/// Smallest size a packed strike carries, as a power of two, and the steps per octave above it.
const SIZE_FLOOR: f32 = -3.0;

/// Steps of the size per octave.
const SIZE_STEPS: f32 = 8.0;

/// Variants of every recipe. A variant moves the layers a little, so that a repeat never sounds
/// stamped.
pub const VARIANTS: u8 = 4;

/// One impact sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strike {
    /// Which recipe.
    pub kind: Kind,
    /// What was struck, or what strikes the ground.
    pub matter: Matter,
    /// How heavy the blow is: 0 light, 1 heavy, 2 crushing. A heavier blow adds a low layer.
    pub heft: u8,
    /// How loud, 0 to 1.
    pub level: f32,
    /// How big the bodies are against a person: twice as big sounds an octave lower and longer.
    pub size: f32,
    /// Which variant of the recipe, below [`VARIANTS`].
    pub variant: u8,
    /// The seed that moves the pitch, the timing and the weight of each layer a little, see
    /// [`super::layers`]; 0 leaves the recipe as written.
    pub seed: u8,
}

impl Strike {
    /// Returns a strike of `kind` on `matter` at `level`, light, of a person's size, variant 0 and
    /// seed 0.
    pub fn of(kind: Kind, matter: Matter, level: f32) -> Self {
        Self {
            kind,
            matter,
            heft: 0,
            level,
            size: 1.0,
            variant: 0,
            seed: 0,
        }
    }

    /// Returns the fields as unsigned numbers, in the order of [`WIDTHS`].
    fn fields(self) -> [u64; 7] {
        let size = SIZE_STEPS * (self.size.max(1.0e-3).log2() - SIZE_FLOOR);
        let top = |i: usize| ((1u64 << WIDTHS[i]) - 1) as f32;
        [
            self.kind as u64,
            self.matter as u64,
            u64::from(self.heft.min(2)),
            (self.level.clamp(0.0, 1.0) * LEVELS).round() as u64,
            size.round().clamp(0.0, top(4)) as u64,
            u64::from(self.variant % VARIANTS),
            u64::from(self.seed),
        ]
    }

    /// Packs the strike into 33 bits, so that it crosses to the audio thread in one word.
    pub fn pack(self) -> u64 {
        let mut shift = 0;
        let mut bits = 0;
        for (field, width) in self.fields().into_iter().zip(WIDTHS) {
            bits |= field << shift;
            shift += width;
        }
        bits
    }

    /// Unpacks a strike packed by [`Strike::pack`], or nothing when the bits hold none.
    pub fn unpack(bits: u64) -> Option<Self> {
        let mut shift = 0;
        let mut f = [0u64; 7];
        for (slot, width) in f.iter_mut().zip(WIDTHS) {
            *slot = (bits >> shift) & ((1 << width) - 1);
            shift += width;
        }
        Some(Self {
            kind: *Kind::ALL.get(f[0] as usize)?,
            matter: *Matter::ALL.get(f[1] as usize)?,
            heft: (f[2] as u8).min(2),
            level: f[3] as f32 / LEVELS,
            size: (f[4] as f32 / SIZE_STEPS + SIZE_FLOOR).exp2(),
            variant: f[5] as u8,
            seed: f[6] as u8,
        })
    }
}
