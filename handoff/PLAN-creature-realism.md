# Plan: creature and plant realism

Written 2026-12-03 from commit `5a0979dd`, branch `plan-creature-realism`. Research and planning only: no game code changed, nothing compiled.

## The answer

Animals read as kid drawings because each body part is its own rigid, closed primitive, painted on its own, and the parts only touch. The fix is one continuous skin per body, grown from the skeleton and bent by the existing part entities as Bevy joints, then painted by body region instead of by part. Monster Hunter is the art reference: real animal anatomy blended, plates over flexible hide, one strong silhouette feature, a dark back and a pale belly, and roars built from layers. Voices are already physically modelled, but too clean and too often a hoot or a whistle. Plants are in better shape than animals; they need per-plant variation and less regular branching.

The plan has five tracks with disjoint files: R1 skin, R2 anatomy and silhouette, R3 coat and materials, R4 voices, R5 plants. R1 and R2 change what attacks and hits measure, so they meet the monster combat plan at named points (see "Where this meets the combat plan").

## 1. What exists, and why it reads as assembled primitives

### Bodies

- A body is a list of `Part`s, parents first, each with a `ShapeKind` of `Block`, `Taper`, `Ball`, `Fan` or `Spike`, a size, a rest rotation, one tissue index and a side (`src/life/body/mod.rs`). `MAX_PARTS` is 24 (`src/life/body/kit.rs`).
- Skeletal plans have 14 archetypes (`src/life/body/skeletal.rs` `build`): quadruped, browser, runner, flyer or strider, charger, theropod, basilisk, behemoth, sprawler, weasel, brute, shelled, deer, arachnid.
- Far shapes are faceted soups: an 8-sided chamfered box, a 4-ring ellipsoid, a 3-ring taper with a domed socket cap, a 2-ring cone, a 6-segment fan (`src/life/body/shape.rs`). Each face gets a random brightness jitter of plus or minus 5 percent (`src/life/body/paint.rs` `jitter`), which reads as a low-poly toy.
- Near shapes are smooth tubes over rings (`src/life/body/fine/forms.rs`, `sheet.rs`, `pipe.rs`), with real eyes, lids, horns, antlers, jaws, teeth, beaks and fur shells (`src/life/body/fine/*`). They are still one closed tube per part.

### How a body is drawn and moved

- `src/fauna/beast.rs` `limbs` spawns one child entity per part, each with its own `Mesh3d`, `MeshMaterial3d` and `Transform`. The root holds the `Beast`.
- `Motion::pose` (`src/fauna/motion/pose.rs`) returns `(Vec3, Quat, Vec3)` per part in the root frame, scale included (the torso breathes and swells, a squash part squashes). `src/fauna/walk/mod.rs` writes these into the part `Transform`s. Parts are rigid; nothing is skinned. No file in `src/` uses `SkinnedMesh`.
- `src/fauna/looks.rs` makes far meshes per species and part, shared by every individual, with one material of roughness 0.8 for all parts. `src/fauna/detail.rs` `refine` swaps every part to its near skin within `FINE_NEAR` 35 m plus 4 m per metre of body, every 0.5 s, with a covering material from `src/fauna/cover`.
- `src/fauna/glow.rs` gives glowing parts their own emissive material.
- Hits read the part entities: the gun (`src/craft/gun/ballistics.rs` through `avatar::strike::sense::first`), melee (`src/avatar/strike/sense.rs`), aim (`src/fauna/attack/aim.rs`) and bleeding (`src/fauna/bleed/cut.rs`) all query `(GlobalTransform, Aabb)` with `With<Part>`. The `Aabb` comes from the part mesh. Collision against the world uses spheres and capsules from the body (`src/fauna/collide/solid.rs`, `src/fauna/bulk.rs`). Attack reach uses posed part rods (`src/fauna/attack/touch.rs`, `span.rs`).

### Colour and covering

- A species has two or three tissues (`src/life/tissue.rs`); each has one colour and one of five patterns: `Plain`, `Stripes`, `Bands`, `Spots`, `Countershade` (`src/life/tissue/look.rs`).
- Every part takes one whole tissue. An accent tissue paints whole parts, so a leg or a head is a different colour from the trunk at a hard seam.
- The coat colour is computed in the frame of each part, scaled by that part's own extent (`src/life/body/fine/coat.rs` `Coat::tone`, `q = p / extent`). Stripes and spots restart and change size at every joint. This alone makes a body look like a patchwork of separate pieces.
- `marks.rs` adds a dark back and light belly per covering (`COUNTER` 0.18 to 0.3), cloudy patches on fur, saddles on scales, blotches on skin. There are no points (dark legs, face mask, tail tip), no pale throat or chin, no crest colour, no warning colour.
- Coverings were 256 px tiling maps. The wiki finding of 2026-12-02 "0.14 creature coverings: why they were flat" says the mips average them to grey: the game renders 540 rows at fov 75, so one pixel is 2.8 cm at 10 m and 8.5 cm at 30 m. Rule from that finding: only features over about 5 cm and tone steps over 10 percent read. Note: the brief says about 360 rows; `src/render/tune.rs` `REFERENCE_ROWS` is 540.
- The renderer bands colours to 40 levels per channel with a dither (`src/render/pixelate.rs`, `LEVELS`). The outline pass draws only the aimed thing (`src/render/outline/mod.rs`). Lighting is Bevy `StandardMaterial` PBR.

### Why it reads as "choose shape, apply skin"

1. Joints are two closed shells pushed into each other. A bent knee shows the domed cap on the outside and a crease of intersecting surfaces on the inside. Nothing bridges the joint.
2. Shapes are convex and symmetric. A torso is one ellipsoid: no shoulder hump, no haunch, no belly sag, no neck that thickens into the chest. A limb is a straight 3-ring taper: no thigh muscle, no hock, no wrist.
3. Colour follows parts, not anatomy. Patterns reset per part and accent tissues colour whole parts.
4. Fine detail lives in maps that the low resolution averages away.
5. Far bodies are faceted with random face brightness.

### Voices

- Every animal call is synthesised live: no sound files exist in `assets/` (one `otf`, one `ttf`, two `png`). `src/audio/throat` is a source-filter voice (Rosenberg glottal pulses with jitter, shimmer, subharmonics and logistic chaos; a syrinx tone; a stridulation file; breath) through three band-pass formants (`tract.rs`: Q 4, 6, 8, gains 1, 0.6, 0.35, plus 15 percent direct). `src/audio/voice` adds size: loudness by mass, a sub an octave down from 250 to 4000 kg, an amplitude buzz of 40 to 120 Hz for screams, a phase-modulated screech. Six voices at once.
- Pitch and formants come from physics (`src/life/signs/voice.rs`): pitch about 1000 Hz times mass to the -0.4 (Fletcher 2004), formant spacing from a tract of 0.15 of body length plus the neck (Fitch 1997).
- Timbre is picked by guild and habitat (`voice.rs` `timbre`): hunters growl, ambushers hiss, browsers hoot, grazers moan low, and air, water and the default whistle. One source per call.
- Why it sounds cute: one clean source through three resonances is a vowel, not a beast. Most species are hoots or whistles. Roughness only rises in threat and pain cries. Nothing layers a high scream over a low body, no inhale precedes a roar, and the sub needs 250 kg. The voice is RMS-normalised before its envelope, so a big animal is louder but not denser.

### Plants

- Eight architectures (`src/life/flora.rs`), dials from climate (`flora/shape.rs`), colours from pigment and season (`flora/colour.rs`), far meshes (`src/world/propmesh/grown/*`), near meshes with root flare, golden-angle forks, clump crowns, conifers, palms, shrubs, rosettes (`src/world/propmesh/fine/*`), bark and leaf atlas (`propmesh/cover/*`), leaf sway shader (`cover/leaf.wesl`).
- Each species has 3 ages times 3 kin variants (`grown.rs` `AGES`, `KIN`), so a forest repeats nine trees. Leaves vary per card (`fine/grower.rs` `tint`), but every tree of a species has the same base colour, and water-carbon bark is one constant (`flora/colour.rs` `BARK`). Near props are merged per chunk (`fine/near.rs`), so per-plant tint can be baked at merge time for free.
- Why plants look basic (inference): branching is rule-regular (golden angle, three branches per bough), so crowns are symmetric blobs; all trees of a species are nine copies in one colour.

## 2. Findings

Labels: claims with two independent sources are plain. "Single source" names its source. "Inference:" marks my own reasoning.

### 2.1 Monster Hunter: how Capcom builds its monsters

- Monsters start from real animals and real places. The team visits zoos and aquariums and watches documentaries; every monster is animated by hand (Kaname Fujioka, Siliconera, 2015-02-03: https://www.siliconera.com/challenges-designing-animating-monsters-monster-hunter/). Concepts "often evolve around other living animals, such as cats and dogs", and staff were motion-captured imitating animal walks as reference only (Fujioka, Gamebanshee from Eurogamer, 2017-11-11: http://www.gamebanshee.com/k4ak6).
- Monsters are designed "with the world in mind and not in a vacuum", for "verisimilitude of depiction of creatures"; Capcom limits itself "to a number of base skeletal structures" so animations are reused (Fujioka, Vice, 2019-06-18: https://vice.com/en/article/the-developers-of-monster-hunter-explain-what-its-like-to-build-monsters). No Man's Sky made the same choice: "it's quite surprising how few different types of skeletons there are", with limb length and vertebra counts varied on top (Grant Duncan, Game Informer, 2014-12-24: https://gameinformer.com/b/features/archive/2014/12/24/a-look-at-no-mans-skys-creature-features.aspx). This matches our 14 archetypes.
- One gameplay idea drives the shape. Banbaro was meant to pick up trees while charging, which led to "two sets of big antlers" (Vice, above). Lala Barina's silhouette resembled a ballerina, which was judged not strong enough alone, so a hidden rose-like abdomen revealed in attacks was added (Fujioka, Siliconera, 2024-12-03: https://www.siliconera.com/interview-preparing-monster-hunter-wilds-monsters-and-environments/).
- Silhouette first, detail second. The film studio's first asset stage "focused on silhouette, proportions, and a low-to-medium level of detail in textures"; they made Diablos tuck its wings "for a more streamlined silhouette in motion"; they returned "time and time again" to "weight and scale"; and "if the eyes don't work the whole creature suffers" (befores & afters, 2021-01-25: https://beforesandafters.com/2021/01/25/everything-you-need-to-know-about-making-the-monsters-of-monster-hunter/). Single source for the staging; the silhouette-first rule is also in Capcom's own interviews above.
- Plates sit on flexible hide. Rathalos's shell is "large armor plates that sit on top of flexible hide, which itself is covered in small scales. The shells are not fused together and thus do not impede the wyvern's range of movement" (fan wiki citing the official Complete Works: https://monsterhunterwiki.org/wiki/Rathalos). Same page: New World Rathalos has "notably thicker and stronger" thighs for take-off; the male lacks the female's toxic barbs; a chin spike grows in the breeding season. Single source (fan wiki of an art book).
- Sound starts from real animals, then is bent. Hideki Hosoi: a mouse recording was morphed to the needed length and tempo, and vacuum cleaner pipes inspired Paolumu; the goal was "unusual, discomforting sounds" mixed with realistic animal sounds (Gamebanshee 2017, above). In Wilds, voices "shift between normal and angry", a growl at rest and a roar when angry, from nature documentaries showing animals are not always aggressive (Hosoi, ESA, 2025-07-30: https://www.theesa.com/behind-the-scenes/designing-the-wilds-how-hideki-hosoi-created-the-soundscape-for-monster-hunter/).

What we can and cannot reach at 540 rows, procedurally, without textures from artists (inference from the pixel sizes above):

| Monster Hunter trait | Reachable here | How |
| --- | --- | --- |
| Anatomy blended from real animals | Yes | Donor animals per archetype drive proportions and muscle masses (R2) |
| One continuous, muscled body | Yes | Blended skin over the skeleton, skinned to the part joints (R1) |
| Strong silhouette with one signature feature | Yes | Secondary shapes in the body plan, one focal feature per species (R2) |
| Plates over hide over small scales | Partly | Plates as geometry on big animals; small scales only as tone steps; scale rows only where a row is over 5 cm (R2, R3) |
| Colour zoning: back, belly, throat, points, crest, weapon colour | Yes | Body-space zones in vertex colours (R3) |
| Scars, wear, chipped horns | Partly | Seeded light streaks and darker tips in vertex colours, larger on bosses (R3) |
| Fur clumps and manes | Partly | Existing shells plus longer mane regions; no strands (R3) |
| Hand-made micro detail, sculpted pores, per-scale normals | No | Below one pixel at 10 m; the old maps proved it averages to grey |
| Hand animation of each monster | No | Out of scope; poses stay procedural (combat plan owns them) |
| Recorded animal voices | Owner decision | Needs sample files and licences; synthesis can borrow the layering (R4) |

### 2.2 One skin over a procedural skeleton

- A smooth minimum of signed distances blends shapes "like clay"; the parameter `k` is the blend radius in distance units and equals the thickness of the neck between two shapes; the polynomial versions leave shapes untouched beyond the band, and return a blend factor to mix materials by (Inigo Quilez: https://iquilezles.org/articles/smin/). Single source, but standard practice.
- Naive surface nets put one vertex per cell at the mean of its edge crossings and one quad per crossed edge. On a sphere: 272 vertices and 270 faces against 1140 and 572 for marching cubes, "really easy to code", comparable in speed on small grids (Mikola Lysenko, 0fps: https://0fps.net/2012/07/12/smooth-voxel-terrain-part-2/). Caveat on the same page: it bevels sharp features and can make non-manifold vertices.
- Spore's skin is reported as a blobby implicit surface. I could not read the primary page (see failed fetches), so this stays unverified and is not used as evidence.
- Bevy 0.20 supports hand-built skinned meshes: `SkinnedMesh { inverse_bindposes, joints: Vec<Entity> }` where joints are ordinary entities with `Transform`s; joint indices are `Uint16x4`, weights four `f32` summing to 1; `with_generated_skinned_mesh_bounds()` plus `DynamicSkinnedMeshBounds` keep culling right (Bevy example: https://github.com/bevyengine/bevy/blob/main/examples/animation/custom_skinned_mesh.rs). Read in the registry: `bevy_mesh-0.20.1/src/skinning.rs` (`SkinnedMesh`, `SkinnedMeshInverseBindposes: From<Vec<Mat4>>`, `SkinnedMeshBounds::from_mesh`), `bevy_pbr-0.20.1/src/render/skin.rs` (`MAX_JOINTS` 256), `bevy_camera-0.20.1/src/visibility/mod.rs` (`DynamicSkinnedMeshBounds`).
- Inference: our part entities already are a joint hierarchy in one frame (children of the root, posed by `Motion::pose`), so the skin needs no new animation system. Joint matrices carry the pose scale, so breathing and squash still show.

### 2.3 Coat patterns and colour zones

- Countershading (Thayer's law) is a darker upper side and lighter underside that cancels the self-shadow of top light and flattens the body; it is found in mammals, reptiles, birds, fish and insects, in predators and prey; reversed countershading (dark belly) appears in well-defended animals such as skunks and honey badgers, as a warning (https://en.wikipedia.org/wiki/Countershading). A 2012 study of 114 ruminants matched self-shadow concealment (same page).
- Point colouration: pigment only in cooler body areas (acromelanism): face, ears, feet and tail in Siamese cats; mane, tail, lower legs and ear rims in horses; head and legs in sheep (https://en.wikipedia.org/wiki/Point_coloration). Inference: our planets give a physical driver for this: species of cold worlds get stronger points.
- Warning colours: "The most common and effective colours are red, yellow, black, and white"; "defensive animal spines are often conspicuous (shape and colour)" (https://en.wikipedia.org/wiki/Aposematism). Inference: this is the physical licence for Monster Hunter-style coloured weapons: venom glands, barbs, horns and tail clubs of defended species.
- Reaction-diffusion makes "a variety of spot and stripe patterns, much like those found on many animals" by simulating on the surface of the model; Turk shows jaguar rosettes, giraffe reticulation with spot size guided by curvature, and zebra stripes started on hooves and head (Greg Turk: https://faculty.cc.gatech.edu/~turk/reaction_diffusion/reaction_diffusion.html; paper SIGGRAPH 1991, https://faculty.cc.gatech.edu/~turk/my_papers/reaction_diffusion.pdf, not read in full). Inference: our skin vertices (R1) are a good simulation mesh: a few thousand vertices, a few hundred steps, once per species.
- No Man's Sky gives identical geometry "completely different colors, marks, shapes" through descriptor files and palettes (GameDeveloper, 2016-10-17: https://gamedeveloper.com/programming/what-the-code-of-i-no-man-s-sky-i-says-about-procedural-generation). Single source, secondary.

### 2.4 Materials at low resolution

- Bevy 0.20 `StandardMaterial` has `clearcoat` and `clearcoat_perceptual_roughness`, `anisotropy_strength` and `anisotropy_rotation`, `diffuse_transmission`, `specular_tint`, `reflectance`, and `ExtendedMaterial` for a custom fragment (read in `bevy_pbr-0.20.1/src/pbr_material.rs`, `extended_material.rs`). It has no sheen term.
- Inference: at 2.8 cm per pixel at 10 m, a material reads through three things only: its value and hue zone, its gloss (a highlight is a few pixels wide on a curved body), and its outline. So fur reads as matt plus a soft bright rim; scales and chitin as a tight clearcoat highlight; wet skin as low roughness; thin membranes (ears, wings, frills) as diffuse transmission when backlit.
- The imageworks sheen paper was the intended source for a fuzz rim; it could not be read (failed fetch), so the fur rim below is labelled inference.

### 2.5 Creature voices

- The Jurassic Park T. rex roar is layered: a low base like a tiger, and "the key element is the high-frequency scream element, which is a baby elephant"; raptors mix cranes, tortoises, horses and a human throat sound (Gary Rydstrom, NPR via WLRN, 2013-04-13: https://www.wlrn.org/2013-04-13/jurassic-bark-how-sound-design-changed-our-imaginations).
- Capcom layers too (Hosoi, 2.1 above), separates roars from small movement sounds, and ducks low-priority sounds when the monster mix gets loud so a growl before an attack stays audible (ESA 2025, above).
- Nonlinear phenomena (deterministic chaos, subharmonics, frequency jumps) mark fear and distress in animal calls, and film soundtracks use analogues of them to move emotion (Blumstein, Davitian and Kaye 2010, "Do film soundtracks contain nonlinear analogues to influence emotion?", Biology Letters 6(6) 751-754, https://doi.org/10.1098/rsbl.2010.0333). I could not open the paper (failed fetch); the citation comes from search results only, and the code already cites the same mechanism (Tokuda 2018 in `src/audio/throat/shape.rs`).
- The code already applies Fitch 1997 (formants from tract length), Fletcher 2004 (pitch from mass), Fitch and Reby 2001 (lowered larynx for roars) and Arnal 2015 (30 to 150 Hz roughness in screams); see `src/life/signs/voice.rs`, `src/audio/throat/shape.rs`, `src/audio/voice/layers.rs`. I did not re-read those papers (Arnal's page refused).

### 2.6 Plants

- Space colonisation grows branches toward attraction points in an envelope, with parameters tied to "visually relevant tree characteristics identified in landscaping" (Runions, Lane, Prusinkiewicz 2007, abstract page: https://algorithmicbotany.org/papers/colonization.egwnp2007.html; the PDF was too large to fetch). Inference: competition for space breaks the symmetry that golden-angle rules give, which is what our crowns lack.
- Autumn colour: carotenoids (yellow, orange) are present all year and show when chlorophyll fades; anthocyanins (red) are made in late summer, more under bright light, most vivid with bright cool days and chilly, non-freezing nights; veins can stay green after the leaf turns (https://en.wikipedia.org/wiki/Autumn_leaf_color). Inference: this gives a per-tree, per-side rule: sunlit sides redden first.
- Weber and Penn 1995 ("Creation and rendering of realistic trees", SIGGRAPH 95, 119-128) is the reference for intuitive tree parameters; I read only the course index (https://graphics.stanford.edu/courses/cs348c-95-fall/reader/creation/), not the paper.

## 3. Rules from the Monster Hunter reference

These rules feed the tracks. Each is something code can check.

### Anatomy and silhouette (R2, R1)

1. Every skeletal archetype names two real donor animals, and its proportions and muscle masses come from them:

| Archetype (`skeletal.rs`) | Donors |
| --- | --- |
| 0 quadruped | big cat, wolf |
| 1 browser | bovid, camel |
| 2 runner | cheetah, greyhound |
| 3 flyer | bat, pterosaur |
| 3 strider | ostrich, heron |
| 4 charger | rhino, bison |
| 5 theropod | cassowary, crocodile head |
| 6 basilisk | crocodile, monitor lizard |
| 7 behemoth | elephant, ankylosaur |
| 8 sprawler | monitor lizard, salamander |
| 9 weasel | mustelid, otter |
| 10 brute | gorilla, bear |
| 11 shelled | tortoise, armadillo |
| 12 deer | cervid, antelope |
| 13 arachnid | spider, scorpion |

2. Muscle masses: shoulders over the fore limbs, haunches over the hind limbs, a neck that widens into the chest, a belly that sags under the trunk by mass (heavier sags more), thighs thicker than shins by at least 1.6 times. Heavy runners and flyers get thicker thighs (the Rathalos take-off note).
3. One focal feature per species, at most two secondary ones. Focal candidates: horn set, crest, tail club, spine row, mane, frill, chin spike, shoulder plates, tusks. A boss always has a focal feature and its focal feature is 1.5 times larger than its species norm.
4. Features come from the plan and the physics, never at random alone: a charger gets a horn set, an ambusher a crest or frill it can raise, an armoured `Old` rung animal plates, a cold-world animal a mane, a venomous species barbs.
5. Silhouette check at 30 m (8.5 cm per pixel): head, neck, trunk and tail must each be at least 3 pixels thick on a side view of a boss; the focal feature must change the outline by at least 4 pixels. Animals under 1 m skip the check.
6. Plates never span a joint. Plates sit on the trunk, the back of the neck, the tail top and the limb fronts, with a gap of hide at every joint.

### Covering by region (R3, with R2 for plates)

7. Each body region gets a covering, not each part: back and tail top take the largest scales or plates, flanks medium, belly, throat and inner limbs small scales or bare skin, joints flexible hide, neck and shoulders fur on furred species.
8. Scale rows are geometry only where a row is at least 5 cm (big animals near the camera). Below that, scales are a tone step of at least 10 percent between regions, never a map.

### Colour zones (R3)

9. Countershading always, stronger for prey of open ground, reversed only for strongly defended species (venom, spines).
10. A pale throat and chin patch, a pale or dark inner limb.
11. Points: darker or paler feet, face mask, ear rims and tail tip; stronger on cold worlds.
12. Weapons in warning colour (red, yellow, black, white) on defended species: horn tips, tail clubs, barbs, crest edges, glands.
13. One base pattern per species (stripes, spots, rosettes, saddles, blotches, plain), flowing across the whole body in body space, with its scale set by body length, never by part size.
14. Wear: seeded scars (light streaks across the back and flanks) and worn horn tips, scaled by age and boss status.

### Voice (R4)

15. Every big call is at least three layers: a low body, a rough mid, and a high scream for roars.
16. Each species has a calm voice and an angry voice; threat, attack and chase use the angry one.
17. Size sets pitch and formants by physics, and predators exaggerate size by lowering formants further when threatening.

## 4. The tracks

Every agent reads `AGENTS.md`, cannot compile, runs only `cargo fmt --all` and `filet check .`, and reports exact test filters and probe stages. Disk is tight (about 4.5 GB free when this was written): no new dependency in any track.

Merge order: R3 first (it defines the `Spot` contract and improves the current part meshes on its own), then R2, then R1. R4 and R5 are independent.

### Shared contract: `Spot` (owned by R3, used by R1)

R3 creates `src/life/body/fine/zone.rs` with exactly this, so R1 can code against it before R3 merges:

```rust
/// Where a point of a body lies, in body terms, at rest.
pub struct Spot {
    /// Position in the body frame at rest, metres.
    pub at: Vec3,
    /// Outward unit normal in the body frame at rest.
    pub normal: Vec3,
    /// Index of the part whose bone this point follows most.
    pub part: u8,
    /// Share along that part from its socket (0) to its tip (1).
    pub along: f32,
}

/// The paint of one point: linear RGB colour and the finish index of its covering.
pub struct Paint {
    pub colour: [f32; 3],
    pub finish: u8,
}

/// Returns the paint of `spot` on the species of `look`.
pub fn paint(look: &Look, spot: &Spot) -> Paint;
```

`lift` (belly to back) and the region are derived inside `paint` from `at`, `normal`, the part kind and the body up, so R1 never decides colour.

### R1: one continuous skinned hide

**Goal.** Replace the per-part meshes of every drawn animal with one skin per species, blended at the joints, with muscle masses, bent by the part entities as joints. Eyes, teeth, horns, antlers, beaks, plates and fur shells stay rigid pieces carried by one joint each.

**Skill to follow.** `bevy-animation` for `SkinnedMesh` and joint entities; `bevy-pbr-materials` for the mesh attributes; `threejs-visual-validation` for clay views and seed sweeps of the probe shots.

**Method.**

1. Distance field of the body at rest: each solid part (`Block`, `Ball`, `Taper`; not `Fan`, `Spike`, `Eye`, `Horn`, `Plate`, `Crystal`) becomes a rounded capsule or ellipsoid in the body frame, from `frame(parts, i)` (`src/life/body/frame.rs`). Join them with the polynomial smooth minimum, blend radius `k` = 0.35 times the smaller radius at the joint (tunable in `tune.rs`). Add R2's muscle masses (`Body::masses`, empty until R2 lands) with the same blend.
2. Mesh: naive surface nets on a grid fitted to the body, cell size = body length / 48 near (about 4 cm on a 2 m animal, near the 5 cm readable limit) and body length / 20 far. Pure Rust, in the tree.
3. Weights: for each vertex, distance to every bone segment (socket to tip of each part); keep the nearest four, weight by a smooth falloff of distance over the blend radius, normalise to 1. A vertex deep inside one part's own volume takes weight 1 on it. Fins and wings stay rigid pieces.
4. Paint: each vertex gets a `Spot` (rest position, normal, its heaviest part, share along it) and `zone::paint` from R3. Until R3 merges, call the existing `Coat::tone` with the point moved into the part frame.
5. Bevy: the mesh gets `ATTRIBUTE_JOINT_INDEX` (`Uint16x4`), `ATTRIBUTE_JOINT_WEIGHT`, normals, vertex colours with alpha 1 (see the vertex alpha trap in the wiki finding of 2026-12-02), and generated skinned bounds. The inverse bind poses are the inverses of each part's rest matrix from `Motion::pose` of a rest motion. The skin entity is a child of the root with `SkinnedMesh { joints: beast.parts }`, `DynamicSkinnedMeshBounds`, the fade dither of `beast.rs` and the material of R3.
6. Part entities keep their `Transform` and `Part` marker, lose their `Mesh3d`, and get an explicit `Aabb` from the plain part shape (`life::body::shape::geometry` corners), so every hit test that reads `(GlobalTransform, Aabb)` with `With<Part>` keeps working. Rigid pieces (eyes, horns, teeth, plates, fins) stay meshes on their part entity, as now.
7. Build off the main thread: one task per species on `AsyncComputeTaskPool`, cached per planet in `Looks` and `Finery`. Until a species' hide is ready, its animals use the old part meshes.
8. Near and far: two hides per species, near and far resolution, swapped by `refine` as now.

**Files owned.**
- New: `src/life/body/hide/` (pure: `field.rs` distance field, `nets.rs` surface nets, `weights.rs`, `spot.rs` building `Spot`s, `tune.rs`, tests).
- New: `src/fauna/skin/` (Bevy: mesh assembly, bind poses, the build tasks, `Aabb` of joints).
- Changed: `src/fauna/beast.rs` (`limbs`, `spawn`), `src/fauna/looks.rs`, `src/fauna/detail.rs`, `src/fauna/mesh.rs`, `src/fauna/fade.rs` (the skin entity fades too), `src/fauna/glow.rs` (glow by vertex region or a second rigid piece; read it first), `src/life/body/mod.rs` (only `mod hide;` and its `pub use`).

**Must not touch.** `src/fauna/motion/**`, `src/fauna/attack/**`, `src/fauna/mind/**` (combat plan), `src/life/body/fine/coat.rs`, `marks.rs`, `zone.rs` (R3), `src/life/body/skeletal*`, `kit*`, `head.rs`, `leg.rs`, `trunk.rs` (R2).

**Tests.**
- `life::body::hide::tests`: every archetype of every plan gives a closed hide (each edge shared by two triangles, or a counted, bounded number of non-manifold edges), within its triangle budget, finite points, unit normals, weights summing to 1 within 1e-4, at most four joints, every joint index under the part count.
- A hide stays within the reach of the plain shapes plus the blend radius (keeps `fauna::attack::Drawn` and `touch::rod` honest).
- A pose test: skin a rest-pose hide with the pose of a trotting body from `fauna::motion::fixtures` on the CPU (linear blend skinning in the test) and check no vertex moves farther than its part's reach from its bone, and the knee region stays connected.
- Existing tests that must stay green: `fauna::tests_detail`, `fauna::tests_near`, `fauna::attack::tests_touch`, `fauna::attack::tests_aim`, `avatar::strike`, `craft::gun`, `fauna::bleed`.
- A cost test: hide build time per species under the budget at test opt-level.

**Probe.** `PROBE_STAGES=zoo` (walk, trot and gallop shots of every species: joints must bend as one surface, no caps or creases at knees, elbows, neck and tail roots), `fauna` stages `animal-8`, `animal-25`, `side`, `night` (glow still right). Review with clay views and a seed sweep of 5 seeds (`threejs-visual-validation`).

**Risks.**
- Surface nets bevel and can make non-manifold vertices; thin parts under one cell vanish. Clamp every solid part to at least 1.5 cells thick, and keep thin limbs of tiny animals on the old meshes (bodies under 0.3 m).
- Candy-wrapper collapse at twisting joints with linear blend skinning. Our joints mostly hinge; keep blend radius small at limb joints, larger at the neck and tail roots.
- Hits move from mesh bounds to explicit `Aabb`s: check each of the four hit paths.
- The outline of the aimed thing copies child meshes (`src/render/outline`): the copies of a skinned mesh need the `SkinnedMesh` too or they stay in rest pose. Read `render/outline/hull.rs` before the change; if it needs edits, ask the lead (render is outside this track).
- Multiplayer followers rebuild rigs through `root::anew`: they use the same part entities, so they should follow; check `fauna::tests_sync`.

**Cost budget.**
- Spawn: hide build under 15 ms per species near and 3 ms far, off the main thread; zero main-thread stall.
- Memory: under 1 MB of mesh per species (near plus far).
- Triangles: near hide plus rigid pieces under 25 000 per animal (today's near budget is 45 000 per body, `src/life/body/tests/fine.rs` `BODY_BUDGET`); far hide under 2 500.
- Frame: draws per animal fall from up to 24 to a handful; skinning is in the vertex shader. Expect a net gain.

### R2: anatomy, muscle and secondary shapes

**Goal.** Make each archetype read as its donor animals and give each species a focal feature, following rules 1 to 6.

**Skill to follow.** `threejs-reference-reading` to turn donor-animal references into an element table per archetype (what each mass is, where it attaches, its proportions); `directing-game-visuals` for the one-focal-feature hierarchy.

**Method.**
1. Add `Body::masses: Vec<Mass>` in `src/life/body/mod.rs`, `Mass { part: u8, at: Vec3, radii: Vec3 }` (ellipsoid in the frame of `part`). R1 blends them into the hide; the far meshes ignore them.
2. Fill masses per archetype: shoulder and haunch masses, neck-to-chest, belly sag by mass and gravity (`rules::gravity`), donor proportions (rule 1).
3. Secondary shapes as real parts of existing kinds: crests (rows of `Spike` or `Fan` along neck and back), horn sets (paired `Horn` spikes, swept), tail clubs (`Ball` of `Shell` on the last tail part), spine rows on the tail, chin spike, shoulder `Plate`s with gaps at joints (rule 6). Pick one focal and up to two secondary by plan, guild, rung, climate and venom (rules 3 and 4); bosses scale the focal by 1.5.
4. Keep the part count under `MAX_PARTS` 24: secondary shapes take spare slots only.

**Files owned.** `src/life/body/skeletal.rs`, `src/life/body/skeletal/*`, `src/life/body/kit.rs`, `src/life/body/kit/*`, `src/life/body/head.rs`, `src/life/body/leg.rs`, `src/life/body/trunk.rs`, `src/life/body/rules.rs`, `src/life/body/mod.rs` (the `Mass` type and field only), `src/life/body/tests/variety.rs`, new `src/life/body/feature/` (focal and secondary picks, tune).

**Must not touch.** `src/life/body/hide/**`, `src/fauna/**`, `src/life/body/fine/**`, `src/life/web/boss.rs` (read only; ask the lead if the boss flag must flow in a new way).

**Tests.**
- Every species has exactly one focal feature; bosses always; features match their causes (a venomous species has barbs, a cold one a mane).
- No plate spans a joint: each plate's extent stays inside its part.
- Masses stay inside the reach of their part plus a set margin.
- Silhouette test (rule 5): project the plain parts of each boss to a side view grid at 8.5 cm cells and check thickness and feature size.
- Existing: `life::body::tests`, `life::body::tests::variety`, `fauna::motion::tests_bodies` (foot slip), `fauna::attack::tests_reach`, `fauna::motion::tests_carcass`.

**Probe.** `PROBE_STAGES=zoo` with seeds 1, 2 and 3: side shots must show shoulders, haunches and a focal feature per species.

**Risks.** Adding parts or growing sizes changes reach, rods, colliders, carcass lie height and roller wheels. Keep existing limb bone lengths unchanged; put new mass in `masses`, not in limb sizes. Secondary parts hang from existing parts and never become legs or chain links.

**Cost budget.** Body build stays under today's cost (it runs once per species at life generation); `life::web::tests_cost` must stay green. No runtime cost beyond R1's triangles.

### R3: coat, colour zones and materials

**Goal.** Paint by body region in body space (rules 7 to 14), and give each covering a material that reads at 540 rows.

**Skill to follow.** `bevy-pbr-materials` for `StandardMaterial` fields and an `ExtendedMaterial` fragment in `.wesl`; `directing-game-visuals` for value contrast and palette roles; `threejs-visual-validation` to measure zone contrast on probe shots.

**Method.**
1. `zone.rs` with the `Spot` contract above. Region from the part kind, the share along it and the lift: back, flank, belly, throat, inner limb, foot, face, ear, tail tip, crest, weapon.
2. Species coat genes, seeded and driven by physics: base hue from the existing tissue colour; countershade strength from habitat light and openness; points strength from the cold tolerance (acromelanism); warning colour on weapons when a gland is toxic (`Reaction::Venom`, `Acid`, `Charge`) or the species carries barbs or spines; reversed countershading only for defended species.
3. One pattern per species in body space: stripes across the body axis, spots and rosettes from a reaction-diffusion run on the R1 hide vertices once per species (Gray-Scott with two parameter sets for spots and stripes; about 300 steps on a few thousand vertices), or from 3D noise in body space on the part meshes until R1 lands. Scale from body length, never part size.
4. Wear: seeded scar streaks and worn tips, more on old and boss individuals.
5. Far meshes use the same `paint` at face centres, and drop the per-face jitter so far bodies stop reading as faceted toys.
6. Materials, one per covering, all parameters, no micro maps: fur matt (roughness 0.9) with a soft rim term in an `ExtendedMaterial` fragment (inference: a fuzz proxy, since Bevy has no sheen); scales roughness 0.5 with `clearcoat` 0.3; shell and chitin `clearcoat` 0.6, tight; bare skin roughness 0.6, wet species 0.35; horn and bone matt with a lighter tip; membranes (ears, wings, frills) `diffuse_transmission` 0.3. The `finish` index in `Paint` picks per-vertex gloss through a second UV channel or the R1 hide splits into one sub-mesh per finish (choose the one the fragment shader reads cheapest; read `cover/mod.rs` and the vertex alpha finding first).

**Files owned.** `src/life/body/fine/coat.rs`, `marks.rs`, `tune.rs`, `math.rs`, new `src/life/body/fine/zone.rs` and `src/life/body/fine/zone/*`, `src/life/body/fine/far.rs`, `src/life/body/paint.rs`, `src/life/tissue/look.rs`, `src/fauna/cover/**` (new `.wesl` beside it), `src/life/body/tests/cover.rs`.

**Must not touch.** `src/life/body/hide/**`, `src/fauna/skin/**`, `beast.rs`, `detail.rs`, `looks.rs` (R1), body plans (R2).

**Tests.**
- Belly paler than back by at least 10 percent in value on every countershaded species, darker on reversed ones.
- Pattern continuity: two `Spot`s 1 cm apart across a joint differ in colour by less than a set step.
- Points stronger on cold-world species; weapons in warning colours only on defended species.
- Every colour finite and in 0 to 1; zone contrasts at least 10 percent where a zone is meant to read.
- Existing: `life::body::tests::cover`, `life::body::tests::fine`, `fauna::cover::tests`, `life::tissue::tests`.

**Probe.** `PROBE_STAGES=zoo` and `fauna` (`animal-8`, `side`, `night`): belly and throat visibly paler, legs and tail tips darker where expected, patterns flow over joints. Measure back against belly value in the shots.

**Risks.** Value steps under the 40-level banding vanish; keep zone steps over 10 percent. A rim shader must keep fog, the season tint and the dither of the ground material.

**Cost budget.** Reaction-diffusion under 10 ms per species off the main thread (run inside R1's build task once both land). One fragment shader variant per covering. No textures.

### R4: voices that sound like animals

**Goal.** Big animals and predators sound heavy, rough and menacing; small grazers stay soft. Rules 15 to 17.

**Skill to follow.** `bevy-audio` for the boundary with Bevy's audio (the game mixes its own DSP; stay on it, no `bevy_seedling`, which pins Bevy 0.19).

**Method.**
1. Layers in `throat`: keep the larynx body; add a rough mid layer (band-limited noise gated by the glottal pulse, the "growl" of vocal fry) and, for threat, attack, chase and roars of animals over about 30 kg, a high scream layer a ratio of about 2.5 to 4 over the body with strong roughness (the Rydstrom pattern). Each layer has its own gain from size and cry.
2. Inhale and exhale: a short breath noise before roars and after big calls, filtered by the formants.
3. Calm and angry voices per species (Hosoi): contact calls of big predators become low huffs and rumbles; threat and attack use the angry layers. More nonlinear phenomena (subharmonics, chaos, frequency jumps) in angry calls.
4. Size cheat: threat cries lower formants further for hunters and bosses (existing `lowered` plus a boss factor), and the sub starts at 120 kg for hunters.
5. Timbre map: fewer hoots and whistles; browsers bellow (`Low`), big air animals screech (`Syrinx` with screech), birds-sized fliers keep whistles. Changes in `life/signs/voice.rs` `timbre`.
6. Big calls send more to the existing reverb (`src/audio/dsp/reverb.rs`) when the room model allows it; read `src/audio/spatial/room.rs` first.

**Files owned.** `src/audio/throat/**`, `src/audio/voice/**`, `src/life/signs/voice.rs`, `src/life/signs/tests_voice.rs`.

**Must not touch.** `src/audio/impact/**` (hits, including `boss.rs`), `src/audio/spatial/**` (read only), `src/fauna/**`, `src/life/signs/calls.rs` (cry timing belongs to the fauna and combat plans; ask the lead if a new `Cry` is needed).

**Tests.** Existing `audio::throat::tests`, `audio::voice::tests`, `audio::voice::tests_reach`, `life::signs::tests_voice`, `audio::tests_speed`. New: an angry call of a 500 kg hunter has more energy under 150 Hz and over 2 kHz than its contact call; a 5 kg grazer's contact call has no scream layer; the voice cost per sample stays under twice today's in `tests_speed`.

**Probe.** No visual. The lead or owner listens in `PROBE_STAGES=fauna` (`animal-8`) and `PROBE_STAGES=play` (`play-fight`, near a boss). Render a few calls to WAV in a test helper only if one already exists; do not add a dependency.

**Risks.** Six voices at once with more layers: CPU in the audio thread. Clipping: keep the RMS normalisation and the limiter (`src/audio/dsp/limit.rs`).

**Cost budget.** At most 2 times today's per-voice cost; no allocation in the audio callback.

### R5: plants with variety

**Goal.** Forests of individuals, not nine copies; crowns that read as grown, not stamped.

**Skill to follow.** `threejs-reference-reading` for tree reference photos (crown shape, bark value, colour spread); `threejs-visual-validation` for seed sweeps of forest shots.

**Method.**
1. Per-plant variation at merge time in `fine/near.rs` (props are merged per chunk): a seeded hue, value and lean per plant, sunlit side warmer and, in autumn, redder first (anthocyanin rule).
2. More kin: `KIN` from 3 to 5 if memory allows (measure the near look cache first).
3. Space colonisation for broadleaf crowns in `fine/broad.rs`: attraction points in the crown envelope, a few hundred points, segments of the branch step, pipe-model girth, run once per look. Keep the golden-angle code for conifers and palms.
4. Bark colour per species from the planet (a hue range around `BARK`, greyer on old trees), and bark value steps over 10 percent so it reads.
5. Leaf colour spread within a crown: inner leaves darker and cooler, outer warmer.

**Files owned.** `src/world/propmesh/fine/**`, `src/world/propmesh/grown/**`, `src/world/propmesh/tune.rs`, `src/life/flora/colour.rs`, `src/world/propmesh/cover/**`.

**Must not touch.** `src/world/scatter/**` (forest placement; `flat_output_is_frozen` guards it), `src/world/chunks/**` (read only), `src/world/blades/**` (grass).

**Tests.** Existing `world::propmesh::fine::tests*`, `world::propmesh::grown::tests*`, `life::flora::tests*`, `world::propmesh::fine::tests_joined::every_near_look_has_wood`. New: two plants of one look in one chunk differ in tint; a space-colonised crown stays inside its far clump volume (so the far-near swap holds); near triangles stay under `NEAR_TRIS`.

**Probe.** `PROBE_STAGES=grass` (`leafy-tree`, `bare-tree`, `grass-far`) with seeds 1 and 2.

**Risks.** The far-near swap must keep crown mass and outline (`fine/crown.rs` docs). Space colonisation cost grows with points times nodes.

**Cost budget.** Near look build under 5 ms per look; chunk merge cost up under 10 percent; `NEAR_TRIS` 120 000 unchanged.

## 5. Where this meets the combat plan

`handoff/PLAN-monster-combat.md` (being written) owns `src/fauna/attack`, `src/fauna/mind` and the motion poses.

- R1 follows the poses, it does not make them. The skin reads the part `Transform`s that `fauna::walk` writes from `Motion::pose`. Any new attack pose works on the skin with no change, as long as it moves part entities. A pose that scales a part strongly (squash, swell) stretches the skin around it: that is wanted.
- R1 keeps hits working by giving part entities explicit `Aabb`s. The combat plan's attack VFX that read part meshes (`fauna/attack/boss_fx.rs`, `wave.rs` use `Mesh3d`) must not rely on part meshes existing. The two leads agree this before R1 merges.
- R2 must not change limb bone lengths, so `attack::Drawn`, `touch::rod` and reach stay valid. New features (horns, tail clubs, barbs) are where the combat plan may hang new attacks: R2 lists them as `FeatureKind`s in the body (`Horn`, `Tail`, `Spike`, `Plate` already exist).
- R3 warning colours sit on the same weapons the combat plan animates, so attacks read before they land.
- R4 needs no new cries; angry voices use the existing `Threat`, `Attack` and `Chase`.

## 6. Owner decisions

1. **Recorded animal sounds or pure synthesis?** Monster Hunter and Jurassic Park start from recordings. We have none, and adding them needs licences, disk and an asset pipeline. Recommendation: pure synthesis with layering now (R4), revisit samples after hearing it.
2. **Monster Hunter as the target for all animals, or bosses and predators only?** Recommendation: the anatomy, skin and colour rules for all; signature features large on bosses, modest on grazers.
3. **Warning colours.** Bright red, yellow, black and white zones on defended species break the muted palette. Accept as physics-driven, or cap saturation?
4. **Reversed countershading** (dark belly) for strongly defended species: allowed?
5. **Scars and wear** on individuals, more on bosses: wanted?
6. **Plants:** raise `KIN` from 3 to 5 (memory) and change broadleaf crowns to space colonisation (look changes for every broadleaf tree).
7. **Far bodies:** drop the faceted low-poly far look for a smooth far hide (R1 step 8). This changes the look at every distance.

## 7. Open questions and gaps

- The Spore skin method could not be read from its primary page; R1 does not depend on it.
- No primary source was read on fur or sheen shading at low resolution; R3's rim is inference to be judged on probe shots.
- The Blumstein 2010 paper and Arnal 2015 were not opened; R4's rules rest on Rydstrom and Hosoi plus the papers the code already cites.
- No primary Capcom source on colour zoning was found; rules 9 to 14 rest on biology sources and the Rathalos page, labelled as such.
- R1 must check `render/outline/hull.rs` and `fauna/glow.rs` with skinned meshes before writing the change.

## Sources

Read:
- Siliconera, "The challenges of designing and animating monsters for Monster Hunter", 2015-02-03: https://www.siliconera.com/challenges-designing-animating-monsters-monster-hunter/
- Vice, "The developers of Monster Hunter explain what it's like to build monsters", 2019-06-18: https://vice.com/en/article/the-developers-of-monster-hunter-explain-what-its-like-to-build-monsters
- Gamebanshee, "Monster Hunter: World interview: monster design", 2017-11-11: http://www.gamebanshee.com/k4ak6
- ESA, "Designing the Wilds: how Hideki Hosoi created the soundscape for Monster Hunter", 2025-07-30: https://www.theesa.com/behind-the-scenes/designing-the-wilds-how-hideki-hosoi-created-the-soundscape-for-monster-hunter/
- Siliconera, "Interview: preparing Monster Hunter Wilds monsters and environments", 2024-12-03: https://www.siliconera.com/interview-preparing-monster-hunter-wilds-monsters-and-environments/
- befores & afters, "Everything you need to know about making the monsters of Monster Hunter", 2021-01-25: https://beforesandafters.com/2021/01/25/everything-you-need-to-know-about-making-the-monsters-of-monster-hunter/
- Monster Hunter Wiki, Rathalos (fetched with sonar): https://monsterhunterwiki.org/wiki/Rathalos
- CGWorld interview repost (little technical content): https://www.tumblr.com/thearkhound/188842215958/cgworld-monster-hunter-world-interview
- Game Informer, "A look at No Man's Sky's creature features", 2014-12-24: https://gameinformer.com/b/features/archive/2014/12/24/a-look-at-no-mans-skys-creature-features.aspx
- GameDeveloper, "What the code of No Man's Sky says about procedural generation", 2016-10-17: https://gamedeveloper.com/programming/what-the-code-of-i-no-man-s-sky-i-says-about-procedural-generation
- Inigo Quilez, smooth minimum: https://iquilezles.org/articles/smin/
- 0fps, "Smooth voxel terrain (part 2)": https://0fps.net/2012/07/12/smooth-voxel-terrain-part-2/
- Bevy example, custom skinned mesh: https://github.com/bevyengine/bevy/blob/main/examples/animation/custom_skinned_mesh.rs
- Greg Turk, reaction-diffusion page: https://faculty.cc.gatech.edu/~turk/reaction_diffusion/reaction_diffusion.html
- Wikipedia, Countershading: https://en.wikipedia.org/wiki/Countershading
- Wikipedia, Point coloration: https://en.wikipedia.org/wiki/Point_coloration
- Wikipedia, Aposematism: https://en.wikipedia.org/wiki/Aposematism
- WLRN (NPR), "Jurassic bark: how sound design changed our imaginations", 2013-04-13: https://www.wlrn.org/2013-04-13/jurassic-bark-how-sound-design-changed-our-imaginations
- Runions, Lane, Prusinkiewicz 2007, abstract page: https://algorithmicbotany.org/papers/colonization.egwnp2007.html
- Wikipedia, Autumn leaf color: https://en.wikipedia.org/wiki/Autumn_leaf_color
- Stanford CS 348C reader index for Weber and Penn: https://graphics.stanford.edu/courses/cs348c-95-fall/reader/creation/
- Code read in the Cargo registry: `bevy_mesh-0.20.1/src/skinning.rs`, `bevy_pbr-0.20.1/src/render/skin.rs`, `bevy_pbr-0.20.1/src/pbr_material.rs`, `bevy_pbr-0.20.1/src/extended_material.rs`, `bevy_camera-0.20.1/src/visibility/mod.rs`.

Cited from search results only, not opened:
- Blumstein, Davitian, Kaye 2010, Biology Letters 6(6) 751-754: https://doi.org/10.1098/rsbl.2010.0333
- Turk 1991 paper PDF: https://faculty.cc.gatech.edu/~turk/my_papers/reaction_diffusion.pdf

Failed or blocked:
- https://pcgamer.com/it-took-a-whole-lot-of-smashing-stuff-in-a-basement-to-make-monster-hunter-world-icebornes-sound-effects (no article body returned)
- https://gamebanshee.com/k4ak6 (redirect; read at the http address above)
- https://www.monsterhunter.com/mha/en/mhr_interview/ (HTTP 403)
- https://monsterhunter.fandom.com/wiki/Rathalos (HTTP 402)
- https://www.chrishecker.com/My_Liner_Notes_for_Spore (site down)
- https://chrishecker.com/Real-time_Motion_Retargeting_to_Highly_Varied_User-Created_Morphologies (site down)
- https://web.archive.org/web/2024/https://www.chrishecker.com/My_Liner_Notes_for_Spore (fetch tool refuses the archive)
- https://www.cse.chalmers.se/edu/year/2011/course/TDA361/Advanced%20Computer%20Graphics/027-hecker%20copy.pdf (PDF text not extractable here)
- https://blog.selfshadow.com/publications/s2017-shading-course/imageworks/s2017_pbs_imageworks_sheen.pdf (PDF text not extractable here)
- https://algorithmicbotany.org/papers/colonization.egwnp2007.large.pdf (over 10 MB)
- https://pmc.ncbi.nlm.nih.gov/articles/PMC3001365 (browser check page)
- https://www.cell.com/current-biology/fulltext/S0960-9822(15)00731-3 (HTTP 403)
- https://www.npr.org/transcripts/177153801 (timed out; read the WLRN copy)
- https://www.nature.com/articles/s41598-018-23209-x (login redirect; a wrong guess, not used)
- `sonar search` returned no results from any engine during this session; web search went through the harness search tool instead.

## Owner decisions (2026-12-03)

1. Voices: layered synthesis, no recordings.
2. Every animal gets real anatomy and colour zones; signature features grow with danger, strongest on bosses.
3. Saturated warning colours are allowed.
4. Dark bellies are allowed on strongly defended species.
5. Scars and wear on individuals, more on old animals and bosses.
6. Broadleaf crowns grow by space colonisation, with 5 tree shapes per species.
7. Far animals keep the smooth skin and coat at every distance, with fewer triangles, never faceted.

Tracks start from `fix-caves-leaves` at the commit the lead names. R1 and R3 meet at the paint interface R3
owns: R3 defines it first in its own files, and R1 reads it as the plan fixes it.
