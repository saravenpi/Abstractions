//! Tuning constants of the plants: how slender a tall tree is, how dense a crown must be to carry an inner
//! mass, what that mass is made of, what the near look of one chunk may cost and how far it reaches.

/// Height in metres up to which a tree keeps the stout trunk of its reference mesh.
pub const STOUT: f32 = 4.0;

/// Power by which the girth of a trunk, against its height, falls past [`STOUT`], unitless: the radius of a
/// trunk then grows with its height to the power 0.55, 0.24 m at 4 m, 0.58 m at 20 m and 0.85 m at 40 m.
pub const TAPER: f32 = 0.45;

/// Width of the crown of the most slender tree against its reference crown, and how much more for the
/// stoutest, unitless: a tree of 30 m spreads its crown about 0.7 times as wide for its height as one of 4 m.
pub const NARROW: (f32, f32) = (0.45, 0.55);

/// Share of the height of a tree by which the densest crown starts lower on the trunk, unitless.
pub const CROWN_DROP: f32 = 0.14;

/// Share of the height of a tree by which the crown of the most slender tree starts higher, unitless.
pub const TALL_RISE: f32 = 0.25;

/// Length of the leader bough of a near broadleaf tree against the radius of one clump of its crown,
/// unitless: the leader ends where the top clump of the far look has its heart, sunk a third of a clump over
/// the trunk top, so the near crown is no taller than the far one.
pub const LEADER: f32 = 0.3;

/// Share of its radius a clump of leaves loses under the openest crown, and gains under the densest,
/// unitless.
pub const CLUMP: (f32, f32) = (0.2, 0.3);

/// Share of its brightness the far clumps of the densest crown lose, unitless: the near look shows the dark
/// inside of the crown between its leaves, and the far one must be as dark on the whole.
pub const FAR_SHADE: f32 = 0.3;

/// Share of the way to grey the bark of an old tree goes, and how much paler than the bark that grey is,
/// unitless: weathered bark and lichen. A grown tree goes 0.35 of the share, a young one none.
pub const OLD_GREY: (f32, f32) = (0.45, 1.25);

/// Share of the way to its autumn red the leaves of a far crown go, unitless: about as red on the whole as
/// the near crown, whose sunlit leaves turn first and whose shaded ones stay gold.
pub const FAR_BLUSH: f32 = 0.2;

/// Share of the way to its autumn red the most sunlit leaf of a near crown goes, unitless: the leaves on
/// top and on the outside of a crown make the most anthocyanin.
pub const BLUSH: f32 = 0.9;

/// How much warmer a leaf on the outside of a crown is than one deep inside, as a share of its red against
/// its blue, unitless: the inside of a crown is lit by green light through leaves and by the blue sky.
pub const WARM: f32 = 0.16;

/// Most share by which one placed plant is lighter or darker than the others of its look, unitless: twice
/// it is a step of about 20 percent, well over the banding of the screen.
pub const VALUE: f32 = 0.1;

/// Most share by which the leaves of one placed plant are redder and less blue than the others of its look,
/// or the other way, unitless.
pub const HUE: f32 = 0.08;

/// Most bend of the crown of one placed plant, in metres of its look per square metre of height: 0.012 moves
/// the top of a tree of 4.4 m in its look by 0.23 m, about 5 percent of its height, 3 degrees.
pub const BEND: f32 = 0.012;

/// Crown density, from 0 to 1, from which a crown carries an inner mass and reads as one volume. Under it a
/// crown is leaf cards on its branches alone, and the sky shows through it: kept for the sparsest species
/// only, since loose cards against the sky read as see-through leaves.
pub const OPEN: f32 = 0.12;

/// Crown density, from 0 to 1, from which a crown is full: a mass at its heart too, a third needle card on
/// every conifer branch, one more tier of needles far away.
pub const DENSE: f32 = 0.6;

/// Radius of the inner mass of a clump against the radius of the clump, for the openest crown that has one
/// and how much more for the densest, unitless.
pub const SHELL: (f32, f32) = (0.55, 0.25);

/// Brightness of the inner mass of a crown against its leaves, unitless: the inside of a crown is in shade.
pub const INNER: f32 = 0.6;

/// Share of the radius of its inner mass, from the middle, at which a leaf card of a clump stands: deep
/// enough to start inside the mass whatever its facets, unitless.
pub const ROOTED: f32 = 0.75;

/// Leaf cards on one clump of the openest crown that has an inner mass, how many more on the densest, and
/// how many more again on the most slender tree, whose cards are smaller against its crown. A card is four
/// triangles, so the densest clump of a giant costs about 120 triangles of leaves and 56 of inner mass.
pub const CARDS: (f32, f32, f32) = (8.0, 12.0, 10.0);

/// Length of one step of a twig of a near broadleaf crown against the mean radius of its clumps, unitless:
/// about a sixth of a metre on a small tree, a third on a big one.
pub const STEP: f32 = 0.28;

/// Distance within which a point of a crown pulls on a twig, against the mean radius of its clumps,
/// unitless: from the tip of a bough a twig feels the whole clump round it and little of the next.
pub const SENSE: f32 = 1.6;

/// Distance within which a twig spends a point of its crown, in steps, unitless.
pub const REACHED: f32 = 1.5;

/// Points that pull the twigs into one clump of a near broadleaf crown: a crown of seven clumps grows from
/// about 170 points, which costs well under a millisecond.
pub const ATTRACT: u32 = 24;

/// Most twig nodes a near broadleaf crown grows per bough: with every other node kept as a ring, its twigs
/// cost about as many triangles as the three branches per bough they replace.
pub const TWIGS: usize = 14;

/// Radius in metres of a twig at its tip; a branch is as thick as the twigs it carries by the pipe model.
pub const TWIG: f32 = 0.012;

/// Radius of the inner mass of a conifer against the length of its branches at the same height, unitless.
pub const CORE: f32 = 0.45;

/// Most triangles the near looks of the plants of one chunk add up to. Past it the plants farthest from the
/// focus keep their plain far mesh inside the near meshes of the chunk, so the densest forest never costs
/// more: about 40 dense grown trees at full detail, as many as a chunk of open land held before forests.
pub const NEAR_TRIS: usize = 120_000;

/// Metres of near distance per metre of the tallest tree of a chunk, unitless: a tall crown wears its near
/// look from farther, where the swap would show.
pub const NEAR_PER_HEIGHT: f64 = 1.6;

/// Most metres from the focus to the nearest edge of a chunk within which its plants wear their near look,
/// however tall: past one chunk of 64 m the near looks of a forest would cost more than they show.
pub const NEAR_MOST: f64 = 64.0;

/// Share of its height a crystal of a mineral node keeps once the node is broken: the tips snap off and leave
/// flat stumps, unitless.
pub const BROKEN: f32 = 0.45;

/// Half sizes of the lump of host rock a mineral node grows from, at unit scale, in metres: its middle sits on
/// the plane the node grows from, so half of it lies in the rock.
pub const HOST_LUMP: [f32; 3] = [0.46, 0.2, 0.42];
