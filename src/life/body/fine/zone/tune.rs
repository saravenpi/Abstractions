//! Tuning of the paint of a body by region. Shares are of a colour or of its brightness, from 0 to 1;
//! a tone step under 0.1 vanishes in the 40 levels per channel the renderer keeps, and at 540 rows a
//! mark under about 5 cm is lost (2.8 cm per pixel at 10 m).

/// Share of its brightness a back loses, and a belly gains, on every species before its habits. Kept
/// moderate so the self-shadow is flattened but the body still reads (Rowland 2009,
/// https://www.ncbi.nlm.nih.gov/pmc/articles/PMC2674085/).
pub const COUNTER: f32 = 0.2;

/// Countershading a prey of open ground adds, as a share of brightness.
pub const COUNTER_PREY: f32 = 0.12;

/// Countershading a swimmer or a flyer adds, lit from above against a bright sky or surface.
pub const COUNTER_OPEN: f32 = 0.08;

/// Countershading a species out at night loses: the sun it cancels is down.
pub const COUNTER_NIGHT: f32 = 0.08;

/// Least and most countershading, as a share of brightness.
pub const COUNTER_RANGE: (f32, f32) = (0.15, 0.35);

/// Times as strong the countershading of a strongly defended species is once reversed, dark belly
/// down and pale back up: a warning is shown, not hidden.
pub const REVERSED: f32 = 1.3;

/// Odds that a venomous species without spines still wears a dark belly.
pub const REVERSE_ODDS: f32 = 0.5;

/// Share of the countershading a shell or a carapace shows.
pub const SHELL_COUNTER: f32 = 0.5;

/// Lift of a surface, from -1 facing down to 1 facing up, over which it is back, and under minus
/// which it is belly or throat.
pub const BACK_LIFT: f32 = 0.35;

/// Lift over which a surface of the trunk, the neck or the tail is the crest along the spine.
pub const CREST_LIFT: f32 = 0.85;

/// Share of the crest colour on the very top of the spine; it fades out down to [`CREST_LIFT`], so
/// the stripe has no edge.
pub const CREST: f32 = 0.5;

/// Share of the way to white a throat and a chin take.
pub const THROAT: f32 = 0.3;

/// Share of the countershading an inner limb takes, pale under a dark back, dark under a pale one.
pub const INNER: f32 = 0.8;

/// How far toward the body midline a limb surface faces, as a cosine, to count as its inner side.
pub const INNER_FACING: f32 = 0.5;

/// Share along a shin past which it is a foot, the lower leg that takes the points.
pub const LOW_LEG: f32 = 0.55;

/// Share along the tail chain past which it is the tail tip.
pub const TAIL_TIP: f32 = 0.7;

/// Share of its brightness the points of a warm-world species change by: just over the 10 percent step
/// in value that reads.
pub const POINTS: f32 = 0.25;

/// Share of brightness the points of the coldest species add on top of [`POINTS`] (acromelanism).
pub const POINTS_COLD: f32 = 0.3;

/// Coldest tolerated temperature, kelvin, at which the points start to grow and at which they are
/// full.
pub const POINTS_SPAN: (f32, f32) = (290.0, 220.0);

/// Share of the points a face mask takes, against a foot and a tail tip.
pub const FACE_POINTS: f32 = 0.85;

/// Share of its brightness the tip of a weapon of a defended species loses: a dark point of keratin,
/// as on a quill.
pub const DARK_TIP: f32 = 0.6;

/// Share along a weapon where its tip colour starts, and the share over which it comes in.
pub const TIP: (f32, f32) = (0.3, 0.5);

/// Share of the way to white the tip of a worn horn takes at full age.
pub const WORN_TIP: f32 = 0.35;

/// Value, from 0 to 1, under which a ground colour wears pale marks instead of dark ones.
pub const DARK_GROUND: f32 = 0.35;

/// Share of the luminance of the ground a dark mark keeps: a step of about 27 percent in value, so a
/// mark reads and still blends with the hide.
pub const MARK_DARK: f32 = 0.5;

/// Times the display brightness of a dark ground its pale marks have, and the most display
/// brightness of a pale mark: a lighter tint of the hide, cream or buff, never white.
pub const MARK_PALE: (f32, f32) = (1.7, 0.75);

/// Share of the mark colour in the middle of a blotch.
pub const BLOTCH: f32 = 0.55;

/// How far a mottle moves the brightness of a hide either way, as a share.
pub const MOTTLE: f32 = 0.05;

/// Mottles along one body length.
pub const MOTTLES: f32 = 12.0;

/// Share of the hue of the accent tissue a mark takes; the rest is the hue of the hide, so marks are a
/// relative of the base colour (Grant Duncan, GDC 2015, https://www.youtube.com/watch?v=vcEA41eBOGs).
pub const MARK_HUE: f32 = 0.25;

/// Most saturation of a mark, as a share of the saturation of its hide: marks are duller than the
/// ground, so they read as natural.
pub const MARK_SAT: f32 = 0.8;

/// Least cosine between the chroma of a mark and the chroma of its hide, no unit: about 18 degrees
/// of hue. A tint that would turn the mark further is halved until it fits.
pub const MARK_LEAN: f32 = 0.95;

/// Exponent that turns a linear channel into a display one and back, no unit. Hue, saturation and
/// value of a hide are set on display channels, where an artist reads them.
pub const GAMMA: f32 = 2.2;

/// The earth hues a tissue colour is read as, before the band of its planet places it, a design
/// rule after the pigments of mammal hair, which are only the black to brown eumelanin and the red
/// to yellow pheomelanin (Caro 2005, "The adaptive
/// significance of coloration in mammals", BioScience 55(2):125-136). Each knot is a hue of the
/// tissue in degrees, the hue of the hide in degrees, and the share of its saturation the hide keeps;
/// between two knots all three run straight. Reds become rust, yellows ochre, greens olive, mint and
/// teal a grey green, blues a slate grey, violets a taupe, pinks a rufous brown.
pub const EARTH: [(f32, f32, f32); 10] = [
    (0.0, 12.0, 1.0),
    (60.0, 46.0, 1.0),
    (120.0, 78.0, 0.8),
    (170.0, 100.0, 0.55),
    (200.0, 120.0, 0.3),
    (200.0, 210.0, 0.3),
    (275.0, 225.0, 0.3),
    (275.0, 350.0, 0.45),
    (330.0, 365.0, 0.9),
    (360.0, 372.0, 1.0),
];

/// Earth hue in degrees of the first and of the last hide of [`EARTH`] but the slate greys, counted
/// through 0: a rufous brown at -10, a grey green at 120.
pub const EARTH_SPAN: (f32, f32) = (-10.0, 120.0);

/// Earth hue in degrees of the first and of the last slate grey of [`EARTH`].
pub const SLATE_SPAN: (f32, f32) = (210.0, 225.0);

/// Width in degrees of the band of hide hues of one planet. A design rule: the animals of one world
/// are relatives, about a fifth of the hue circle apart at most.
pub const BAND: f32 = 70.0;

/// Hue in degrees at which the band of a planet starts, at the least and at the most. It ends at 90
/// degrees at the most: rufous, rust, tan, ochre and a yellow olive, never the green of grass.
pub const BAND_START: (f32, f32) = (-10.0, 20.0);

/// Display values no hide takes, from and to, those of open ground and grass: a species is darker
/// or paler. A design rule; the colour of the ground is not known where a hide is painted.
pub const VALUE_GAP: (f32, f32) = (0.42, 0.62);

/// Share of the species of a planet that are dark, and share of its own dice in how dark or pale a
/// species is; the rest follows the value of its tissue.
pub const SHADES: (f32, f32) = (0.45, 0.7);

/// Degrees a species may turn its accent from the accent hue of its planet, either way, and the
/// least display saturation of an accent.
pub const ACCENT: (f32, f32) = (15.0, 0.45);

/// Share of the display saturation of its tissue a hide keeps, on the dullest and on the boldest
/// species. A design rule.
pub const HIDE_SAT: (f32, f32) = (0.85, 0.95);

/// Most display saturation of a hide, on the dullest and on the boldest species: past it a rust
/// reads as paint.
pub const HIDE_SAT_MOST: (f32, f32) = (0.36, 0.62);

/// Display value of a tissue that maps to the darkest hide, and the one that maps to the palest.
pub const HIDE_IN: (f32, f32) = (0.4, 0.95);

/// Display value of the darkest hide, of the palest hide of the dullest species and of the palest
/// hide of the boldest, from 0 black to 1 white. A design rule: no hide is as bright as a toy.
pub const HIDE_VALUE: (f32, f32, f32) = (0.2, 0.72, 0.82);

/// How bold the colour of a furred, a bare-skinned and a shelled species may be at most, from 0 for
/// earth tones only to 1 for the hue of its tissue. Scales, feathers and wet tissue reach 1: strong
/// colour is common in small reptiles, birds and amphibians and rare in mammals (Caro 2005). The
/// shares themselves are a design rule.
pub const BOLD: (f32, f32, f32) = (0.3, 0.7, 0.8);

/// Mass in kilograms under which a species is as bold as its covering allows, and over which it
/// wears earth tones only. A design rule: large land animals are drab.
pub const BOLD_MASS: (f32, f32) = (1.0, 100.0);

/// Odds that a species without venom shows the accent of its planet; the others show their mark
/// colour there.
pub const ACCENTED: f32 = 0.5;

/// Share of the hide colour in a horn, a spike or a plate, most display saturation of its keratin,
/// and share of its display value it keeps: bone, grey, dark brown and black. A design rule.
pub const KERATIN: (f32, f32, f32) = (0.25, 0.28, 0.9);

/// Share along a sail, a fan or a mane at which its accent starts, and the share over which it
/// comes in.
pub const SAIL_BAND: (f32, f32) = (0.4, 0.4);

/// Share of the accent colour in the band of a sail, and share of its brightness its rim loses.
pub const SAIL: (f32, f32) = (0.4, 0.3);

/// Repeats along one body length of plain patches, stripes, bands, spots, rosettes, saddles and
/// blotches, in [`super::Motif`] order.
pub const REPEATS: [f32; 7] = [3.0, 9.0, 6.0, 14.0, 9.0, 5.0, 4.0];

/// Least metres of one repeat of a pattern: a mark and the gap after it, each about 5 cm or more.
pub const LEAST_WAVE: f32 = 0.12;

/// Fewest repeats along the body for a pattern to form; a shorter body is plain.
pub const FEW_REPEATS: f32 = 3.0;

/// Mass in kilograms under which an animal is plain, as a mouse (Murray 1988).
pub const PLAIN_LIGHT: f32 = 0.5;

/// Mass in kilograms over which an animal is plain, as an elephant or a hippopotamus (Murray 1988).
pub const PLAIN_HEAVY: f32 = 2000.0;

/// Share of a tail, or of a lower leg, over which the body pattern turns into rings from its root.
pub const RING_IN: f32 = 0.25;

/// Fewest rings a thin part must hold for them to read; a shorter part fades to plain.
pub const RINGS_LEAST: f32 = 1.5;

/// Share of the mark colour in the cloudy patches of a plain coat.
pub const PATCH: f32 = 0.3;

/// Scars of a species of fighters at full age; other guilds have fewer.
pub const SCARS: f32 = 5.0;

/// Most scars one animal carries.
pub const SCARS_MOST: usize = 8;

/// Times as many scars the largest animal of its planet carries.
pub const BOSS_WEAR: f32 = 2.0;

/// Age, from 0 young to 1 old, the paint of a species is shown at when no individual is given.
pub const MEAN_AGE: f32 = 0.5;

/// Half length of a scar as a share of the body length, before its seeded spread.
pub const SCAR_LONG: f32 = 0.08;

/// Half width of a scar as a share of the body length, and its least half width in metres, so it
/// still reads at the low resolution.
pub const SCAR_WIDE: (f32, f32) = (0.012, 0.025);

/// Share of the way to white the middle of a scar takes.
pub const SCAR_LIGHT: f32 = 0.35;
