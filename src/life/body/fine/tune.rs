//! Tuning of the coverings of a near body: the length and the layers of fur, the rows of scales, the
//! folds of bare skin and the strength of the large marks of a hide.

/// Metres of fur on the trunk of an animal one metre long; fur grows with the square root of the
/// body length. Longer than on a real animal, so the coat still breaks the outline ten metres away.
pub const FUR: f32 = 0.05;

/// Times as long the fur of a species that stands frost is.
pub const FUR_COLD: f32 = 1.5;

/// Longest fur of a part, as a share of half its thickness.
pub const FUR_GIRTH: f32 = 0.8;

/// Times as long the fur of a mane, a crest or a belly skirt is.
pub const MANE: f32 = 2.2;

/// Shells of fur over the trunk, the neck, the head and the tail; limbs have one less, and every part
/// of a body of more than [`CROWD`] parts one less again.
pub const SHELLS: usize = 3;

/// Parts over which a body grows one shell less on every part.
pub const CROWD: usize = 24;

/// Height in the fur texture of the outermost shell, from 0 at the skin to 1 at the longest strand.
pub const FUR_TOP: f32 = 0.85;

/// How far the outermost shell leans along the lie of the coat, as a share of its height.
pub const LEAN: f32 = 0.6;

/// How far the lie of the coat hangs down, as a share of how far it runs along the part.
pub const DROOP: f32 = 0.5;

/// Repeats of the hide detail that one repeat of the fur texture spans.
pub const FUR_TILE: f32 = 4.0;

/// Clumps of fur across one repeat of the fur texture.
pub const CLUMPS: usize = 8;

/// Rows of the fur texture: one per height, and the last for what is not fur.
pub const LAYERS: usize = 16;

/// How far the free edge of a row of scales stands out, as a share of the radius of the part.
pub const SCALE_LIP: f32 = 0.07;

/// How far the edge of a growth ridge of a shell stands out, as a share of the radius of the part.
pub const SHELL_LIP: f32 = 0.04;

/// Where the next row starts under the edge of a row, as a share of the way to the next ring.
pub const ROW_STEP: f32 = 0.15;

/// Brightness of the free edge of a row and of the gap under it; their mean is 1.
pub const ROW_TONES: (f32, f32) = (1.15, 0.85);

/// Depth of a fold of bare skin, as a share of the radius of the part.
pub const FOLD_DEEP: f32 = 0.1;

/// Where the lips of a fold stand, as a share of the way to the rings on both sides.
pub const FOLD_WIDE: f32 = 0.25;

/// Brightness of the bottom of a fold.
pub const FOLD_TONE: f32 = 0.66;

/// Share of the mark colour in the cloudy patches of a coat of fur.
pub const PATCH: f32 = 0.35;

/// Share of its brightness a coat of fur loses along the ridge of the back.
pub const RIDGE: f32 = 0.15;

/// Share of the mark colour in the saddles across a scaled back.
pub const SADDLE: f32 = 0.6;

/// Saddles along one length of a scaled part.
pub const SADDLES: f32 = 3.0;

/// Share of the mark colour in the blotches of bare skin.
pub const BLOTCH: f32 = 0.3;

/// Share of its brightness a hide loses on the back and gains on the belly: fur, scales, bare skin.
pub const COUNTER: [f32; 3] = [0.22, 0.3, 0.18];
