# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.21.2] - 2026-12-10

### Changed

- Comet ion tails grow with the square root of activity: near the star they are shorter than before, far away they are longer.
- The torch of a chest flickers more gently.

### Fixed

- Stars no longer flicker or flash when the camera moves. They are placed without the small shift that the smoothing of High and Ultra adds to every frame, and the twinkle of the air is slower and weaker, most of all near the horizon.
- Belt rocks fade out as they grow too faint to see, where they vanished at once, and a rock too small to see is no longer drawn at its true size.

## [0.21.1] - 2026-12-10

### Changed

- Stars differ in brightness by their light: the brightest stars glow clearly brighter than the faint ones, and the diffraction spikes are gone, so every star shows a soft halo.
- Comet dust tails grow with activity, as the ion tails do. A comet far from its star shows a shorter dust tail, and a sleeping comet shows none.
- Each asteroid has one of four shades of its kind's colour, so the rocks of the belt differ in brightness as well as in shape.
- Belt rocks too small and too faint to see are no longer drawn, so they do not shimmer at the edge of sight.
- Distant stars show their true colour: the red stars are more orange and the blue stars more blue, where they were washed out to pale tints.
- The sun stays the brightest point of the sky out to the edge of its system, where it was no brighter than the nearest stars.

### Fixed

- The picture is crisp again on High and Ultra. The temporal smoothing that hides the shimmer of contact shadows had softened the pixels, so the camera now sharpens its picture where that smoothing runs.

## [0.21.0] - 2026-12-09

### Added

- While a route flies to a planet or a moon, the game builds the drainage of that planet before the ship arrives, so the first ground after the drop-out waits less.
- The quest step at the left of the view shows for a few seconds when a new step appears, and again while the board computer key is held on foot. Options has Guide hints: Always, Briefly or Never.
- On the system map, a click on an asteroid belt or a comet selects it. The detail panel shows its name, its kind and its orbit, the diagram glides onto it, and the belt or comet lights up under the pointer.
- The map has a Reset view button in its info line, beside the scale. It shows the whole chart or the whole planet again, zoom and pan both. It is dimmed while the view is already whole.
- Each tab of the map's bar shows a picture beside its name: the planet, the system, the stars and the galaxies.
- Options, Graphics, Quality has four presets: Low, Medium, High and Ultra. Each sets the lighting, the shadows, the grass and the anti-aliasing together, and keeps your display settings. Options shows Custom when your settings match none of them.

### Changed

- Stars in the sky flicker through the air, most near the horizon, and stay steady in space.
- Stars drawn at a distance throw four diffraction spikes over their core.
- Stars in space glow: a far star has a soft halo that grows with its light, and a star seen up close has a corona of its own light past its disc.
- The corona of a star fades in as its disc appears, so it does not switch on at full strength. It fades out as the star fills the view, so a close approach stays readable. A brighter star has a wider corona.
- The middle of a star disc that the exposure clips goes white, and its rim keeps the colour of the star.
- Comets look like real ones: a dark, mottled nucleus with jets from its sunlit side, a coma that grows as it nears the star, an ion tail that points exactly away from the star and grows with activity, and a curved dust tail.
- Asteroids near the camera have three forms, rounded, elongated and contact binary, each with fine pits on its surface. Carbon-rich rock is near black, stony rock grey, and metal reddish. Far rocks draw a coarse mesh.
- Clouds look softer and more real: the bases of the clouds are darker and bluer, the sunlit edges of the clouds shine with a silver lining when you look toward the sun, and light glows through their thin parts. Their colour follows the sun at dawn and dusk.
- Anti-aliasing is off by default, so the pixels stay crisp.
- The autopilot plots its course around the planets and moons in its way, through the tangent corners of each one, in three dimensions.
- The hull of the ship is smooth: its panels meet at soft crease angles, and the seams and the edge wear show as shaded metal.

### Fixed

- The walls at the front and the back of the cockpit meet the roof of the hull without a hairline gap, so a line of sight from the seat no longer slips out through the hull.
- A route to a small moon no longer drops the warp drive and spools it again and again on the way in: the drive allows for the sideways pull of the moon's motion around its planet.
- In a small window the picture no longer shows the colour banding as fine noise: the banding fades out when one game pixel is one window pixel.
- The ship's canopy glass is clear again: seen from outside, the cabin behind it keeps its colours, and the glass shows only its reflections. It had turned into a near-black pane that greyed and dimmed the view.
- The shadows and soft corner shading on High no longer shimmer as grain on the ship's glossy paint and on the ground. The camera smooths them over time.
- On the map, a click on a planet, moon, star or galaxy in the centre pane now selects it and glides onto it, as a click in the list does. The pointer lost the body on release, so centre clicks did nothing.
- Distant clouds no longer blink as small pixels. Far away, and near the horizon, a cloud now holds a steady soft cover instead of the noise each pixel happened to sample, and it fades to that cover as you come closer, without a pop.
- A moon that crosses the star in front of a planet now casts its shadow only on the part of the planet under it, with a soft edge. The rest of the planet stays lit, where it used to dim as a whole.
- Flying into a cloud whitens the view more fully. The whiteout reads the cloud around you, not the one point you stand on, and it fades out over about a second when you leave the cloud.
- A planet's air seen from space is a thin blue rim, not a glowing halo. It is brightest on the sunlit side, fades to nothing on the night side, and reddens toward the terminator, as the sky does.

## [0.20.1] - 2026-12-07

### Changed

- Inventory, workshop, chests, and the ship hold now open on `I` everywhere instead of `E`, eliminating the overlap with turning right (`E`) in the ship. Push-to-talk moved from `I` to `H`, and existing `v0.20` default settings migrate automatically on load.
- System map charts now fill the full inner width and height of the center panel instead of cropping to a centered square, while keeping orbital rings circular.
- System maps now display asteroid belt bands (main, cold, Trojans, Hildas) and comets with anti-solar tail ticks.

### Fixed

- Comets now render with a soft additive Fresnel glow shader, smooth 16-sided outward-wound tails, activity-scaled comas, and capped brightness instead of opaque geometric shapes and solid beams.
- Planet clouds seen from space now use true alpha blending instead of opaque pixel dithering ("confetti").
- Planet lighting and aerial perspective now crossfade smoothly across 1.5 to 2.0 radii instead of popping in a blue atmosphere wash at 1.65 radii.

## [0.20.0] - 2026-12-07

### Added

- Voice chat in multiplayer. Hold I to talk through the air and O to talk on the suit radio; the keys change in Options, Controls. Through the air a voice comes from the speaker's robot and obeys the air around you: it falls with distance, is louder and carries farther in thick air and fainter in thin air, sounds a little duller in slow air and brighter in fast air, and is muffled behind a hill. In a vacuum you hear nothing, except a dull voice through the bodies when two robots touch or sit in the same ship. On the radio a voice is narrow like a telephone, evened out, opened and closed with a click and a hiss, and covered by static that thickens as the signal weakens, until it is lost. How far a radio reaches follows from its power, its antennas and the noise of its receiver: a suit reaches across a valley and up to orbit, a ship's dish across the star system, the base's dish farther. Every planet, moon and the star blocks the line, the ground under you included, so two players past each other's horizon are cut off unless a ship or the base that sees both relays the call. Radio is as late as light: a call from another planet arrives minutes later as a voice message. The top left corner of the HUD lists who is talking, with a speaker for the air or waves for the radio, who sent a message and when it arrives. Options, Audio, Voices sets the volume of the players, an open microphone that talks through the air without a key, and the microphone to use. The Players page of the pause menu sets the volume of each player, up to twice as loud, and mutes them, kept by name between sessions. Without a microphone the game still plays the others. On macOS the game asks for the microphone the first time.
- The ship has a hold. Sitting in the cockpit, E opens it as a chest opens, and the line at the bottom of the screen says so: 48 cargo slots from the start, and under them the six mount points of the hull, the nose, belly, port and starboard as fixed mounts and the dorsal and tail as turrets. The hold goes wherever the ship goes, so it is storage on any planet, and in multiplayer the crew shares it: a friend riding in your ship opens your hold. A mount takes only a fitting it can bear, and a move that breaks that rule is undone.
- Fittings for the mounts, built at the workshop of the home base straight into the hold of the ship landed there, on the first free mount that bears them, never into the pack: no robot carries a tonne. Away from the base the workshop says "The ship is not at the base". A cargo bay (1.2 t, fixed mounts only) opens 16 more cargo slots, a radiator (70 kg, 4 m2 at 500 K) sheds about 26 kW and a tungsten radiator (90 kg, 2 m2 at 1,000 K) about 205 kW, each drawing 400 W for its pump. The workshop shows a fitting's mass, power and heat before you make it, and the hold says the mass aboard and the power and heat the ship has to spare.
- What the ship carries weighs on it. The engines push the same at any mass, so a loaded ship accelerates and brakes less and comes down heavier. A ship heavier than its lift nozzles can hold up on a world stays on the ground, and the line at the bottom of the screen says "Too heavy to lift off here: 2.1 t over".
- In the air over a world, the ship shows its lift-off margin: how many times its weight its lift nozzles lift on the ground below, with what it carries now, such as "1.38 x weight". If that world would hold the ship once it lands, the row says "too heavy" and the line at the bottom says "Too heavy to lift off here with this load" before you land.
- A mining laser for the ship, made at the Base tab of the workbench from corundum, copper and quartz (600 kg, any mount). Hold F in the pilot seat (Options, Controls, "Fire the laser"; the prompt names the key whenever the ship has a laser) and it spalls the rock it points at: along the nose on a fixed mount, where you look on a turret. Its mirror sets its reach by diffraction: it mines about 2.7 kg of basalt a minute up close, half that at about 1.9 km, and nothing past about 2.7 km. Each bite takes a crater of about 1.3 litres as a pick's dig does, so every player sees the hole, and frees its stone as a heap beside it, as heavy as the rock it took out (about 4 kg of basalt, a minute and a half up close). Water takes 1 µm light within centimetres, so the beam stops at the surface of a sea and boils it off, about 0.34 kg a minute, without touching the sea floor. Ice melts by its latent heat, about 2.4 kg a minute, or sublimates in a vacuum, about 0.3 kg a minute, and leaves no heap. It draws 30 kW and makes 15 kW of heat: on a bare hull the coolant loop warms and the laser cuts out after about two and a half minutes, until the loop cools; a radiator lets it fire on. The Laser row of the instruments says what it mines and how far, how long it can go on in its last minute, and turns orange when it cut out for heat or the reactor lacks power. The spot glows with the light of the hot rock, and in air you see the green pilot beam that rides the infrared one.
- A collector for the ship (250 kg, any mount, 1.5 kW). It draws loose heaps within 30 m of the ship into the hold, one at a time, as far as the cargo has room, and the hold weighs what it took.
- An electric breaker and blasting charges, for the digging hands cannot do. At a workbench, 11 siderite (steel body, piston and point) and 3 copper (the motor) make an electric breaker of about 11.3 kg, a real demolition hammer of 23 J blows at 1,670 a minute. Hold it on the ground with the left mouse button and it breaks it as a siderite pickaxe does, as deep, putting some 640 W into the rock: a minute breaks about 30 litres of basalt where a pick breaks a few spoonfuls a blow. It draws 1,700 W from the lead cells of the pack, so a cell runs it about 18 seconds; beside the hotbar it shows its cell, and it stops and says so when the cells are flat. Twelve brimstone powders and a spark powder fuse make a blasting charge of about 0.65 kg. Hold it and left click the ground to lay it: its fuse burns ten seconds, the notice says how far to stand back, and it blows out about 0.45 cubic metres of basalt, more of softer stone and about two of soil, which every player sees open, throws the rubble around the hole in heaps of its weight, and bursts with the flash, dust and shake of a shell, hurting robots and animals within about 3 m.
- Asteroid belts, trojans, and outgassing comets placed by orbital resonance around each system's giants, populated with carbon-rich, stony, and metallic asteroids down to 10 m with their own gravity, surface boulders, and minable mineral yields.

### Changed

- You wear a sealed pressure helmet instead of a screen face. A dark glass visor covers the whole front, so no face shows, and it mirrors the sky, the star and the lights around you. A neck ring locks the helmet onto the suit. Under the visor sit the speaker grille your voice will come from and a breathing vent on each cheek. A small lamp on the right temple holds the light you carry into caves: it shines warm white, and it dims and flickers when your head is hurt, as the screen did. Head armour now lays its plates over the helmet and leaves the visor, the vents and the lamp bare. The faces the screen showed are gone: your head and body already tell where you look and how you land.
- Multiplayer protocol 12: a 0.20 game cannot play with a 0.19 game or server, because the server now relays voice and syncs ship holds. Each player may send 6 kB of voice a second and receive 24 kB, four voices at once; the server drops what goes over and keeps none of it. Worlds load unchanged.
- The ship's engines are real rockets. The two main engines burn 90 kg of methane and oxygen a second at a specific impulse of 330 s, for 291 kN. The four lift nozzles burn 112 kg/s of hypergolic propellant at 240 s, for 264 kN. On the bare 15 t hull that is 1.98 and 1.79 times its weight at standard gravity, the range of real landers, where the ship had 3 and 2.5. The empty ship lifts off every world a game starts on, at most 1.3 standard gravities. A world heavier than 1.79 holds it, and a hull full of ironstone cannot leave a home of 1.3. Without the stabiliser the ship accelerates a third less. In thick air its top speed is about a fifth lower, 223 m/s at sea level where it was 275.
- Mass is kept in every recipe. What the workshop makes weighs what went into it less the waste of the work, stated per craft: sawing loses half the log, the kiln three quarters of the wood, joinery a tenth, sewing 15 %, casting a tenth, smelting and forging a fifth, machining a fitting a tenth. Planks, sticks, charcoal, powder, chests, torches, workbenches, bags, bullets, guns and armour now take their mass from their recipe: a chest of eight planks and two copper weighs about 2 kg, a mineral helmet the plate ore it took less the slag. A fitting takes at least its own mass in ore: a 1.2 t cargo bay takes 2,282 ironstone and 150 copper, about 1.33 t.
- The workshop of the base builds a fitting from the ore in the hold of the ship landed there, not from the pack. The recipe says "Drawn from the hold of the ship at the base", or what the hold lacks: "The hold lacks 1882 ironstone, 150 copper."
- What you dig weighs what that rock weighs. A unit of stone, ore, tissue or glowcap is now a tenth of a litre of its material: ice 92 g, basalt 300 g, ironstone 526 g, osmium 2.26 kg, where every unit weighed 250 g. A dig leaves a heap as heavy as the ground it took out, its volume times the density of the rock: a pickaxe crater of basalt is about 8 t, and you take what you can carry. A level fill takes the basalt its volume holds, 1,250 units for each eighth of a cubic metre.
- Stars look and light as they are. The colour of every star comes from its temperature, as the light of a hot body seen by the eye: the Sun is a faintly warm white, a red dwarf orange, a hot star blue-white. Its light falls with the square of the distance and counts only what the eye sees of it, so a red dwarf, whose light is mostly heat, lights its warm planet with about a fifth of the daylight the Sun gives the Earth, an outer world gets a fraction of the light of an inner one, and flying toward a star its glare grows. The disc is as bright as a star's surface, so it shows as a blinding disc at any distance. Close up, it is a real ball darker toward its rim, covered with boiling granules a thousand kilometres across on a Sun, smaller on a red dwarf, with bright network toward the rim and dark spots on young cool stars, all turning with the star and the same for every player.
- A fresh pit reads its depth. The prompt over a hole opened half a metre at a time said 0 cm until it was 1.5 m deep; it now says how deep the face lies from the first pit.
- Digging removes what a blow really breaks. Each blow puts its energy into the ground: about two litres of soil for a pick swung at 100 J, half a litre of ice, some 30 cubic centimetres of basalt and one or two of corundum, more with a pick tiers above the stone. What it breaks falls at once as a heap of its weight in stone, and the hole opens half a metre at a time once the blows have broken that much, in place of a 3.7 m bowl for every few blows. Work begun on a spot is kept while you strike elsewhere. A block or a level cut takes the blows its whole volume needs, each part by its own stone. A fill takes its real mass of basalt, about 3 t a cubic metre, and says how much it needs and where to get it. Hard rock is now slow work by hand, as it is.
- Screen-space contact shadows and Gaussian shadow filtering on High detail, alongside GPU occlusion culling on the main camera.

### Fixed

- Large planets and gas giants no longer disappear or turn transparent up close (fixed cube-face tangent precision on planets over 15,000 km in radius).
- Planetary atmospheric halos now trace an analytical sphere with a smooth limb transition instead of polygonal edges and a black gap.
- Baked planet surface textures wait for GPU upload before binding, stopping planet textures from flashing or dropping on approach.
- Leaving the home base in multiplayer no longer drops players through the ground or strands them falling: overhead roofs no longer suppress bare-ground fallback or capture rescues, stranded players stay still under controller drive, home-planet loads wait for base colliders, and chunk readiness waits for voxel hosts.

## [0.19.0] - 2026-12-06

### Added

- The largest animal of a world has three new attacks. A crush: it rises tall on its legs, then sits down hard, and its belly crushes you under it, jump or not; run out from under it. A kick: it shifts its weight forward and bucks its hind legs out to its sides and behind, hip high, so a jump does not clear it; step in close under its belly, or keep to its head. A rift: it rears and drives its forefeet into the ground, and a line of rock bursts out toward where you are running, higher than you jump; step aside of it.
- Every attack of the largest animal now asks for its own answer. The stomp slams twice: its right forefoot comes down again a little over a second later and sends a slower second ring, so one jump timed on the first lands you into the second. The second ring of a quake is a wall of dust higher than you jump: get inside it, close under the body, or out of its reach. A charge ends in a skid and a swing of the tail, which sweeps you if you stepped aside to stand by its flank. A spit throws its globs where you will be, some short, some past, some across your way, one of three on a high arc that lands late; each glob leaves a puddle that burns you while you stand in it for 6 s. Hide behind a rock: a glob stops on it. A roar now staggers you all round the body, behind it too. Climb on its back and it slams or rears to buck you off: jump clear as it heaves up.
- Smaller hunters are harder too. A leap lands where you are running to, not where you stood, and bowls you over. A sweep or a spin of the tail that catches you knocks you down. A bite, a snap, a swipe or a rake that lands backs off out of your reach, instead of standing in front of you for a counter.
- A slide. Press crouch (Left Ctrl) while you sprint and the robot drops onto its hip and slides along the ground on its feet, with a scrape, the view lowered. It keeps the speed of the sprint and a little more, loses it to friction in about a second and 7 m on flat ground, and ends in a crouch. Down a slope it lasts longer, up one it stops sooner, and a jump out of it keeps its speed. Hold crouch on a slope steeper than about 31 degrees and you slide down it. A walk never slides. Options > Controls lists it as "Crouch, slide (hold)".
- Cave fungi can be picked. Aim at a cluster of giant fungi and the prompt says "Take glowcaps" with its weight; the use button puts a glowcap in the pack for each fungus of the cluster, and the cluster stays gone after a reload. A pack without room for the whole cluster says so and leaves it standing. A glowcap binds a joint when the robot mends in the field, after sinew and resin.
- A flashlight you build. At a workbench, two copper (the tube), two quartz (the lens, and with charcoal the carborundum emitter) and one charcoal make a hand flashlight, in the Base tab; carrying copper teaches it. It burns lead cells, two to a craft from two galena: roasted, it gives the lead and the acid. Copper, quartz and galena are all dug under the home world. Put it on the hotbar, hold it and right click to switch it on or off: it casts a real 300 lumen beam in a 30 degree cone from your hand along your aim, and it casts shadows under rock as your lamp did. One cell lights it for about an hour and three quarters; it puts in the next cell from the pack by itself, and goes dark when none is left. Beside the hotbar it shows the charge of its cell and the spare cells, "Cell 64%: 3 spare", or says how to get a cell.
- The door of the base is heard. Opening it, the seal lets go with a hiss of air and a puff, then the motor whines up and back down as the heavy leaf rumbles along its rail. Closing it, the motor and the rail run the same way and the leaf lands on its frame with a soft thud and a click of the latch. Both last exactly as long as the door moves, and a door turned back halfway plays from where it is. You hear it from the doorway, to your left or right, quieter farther off and muffled through the walls; another player's robot opening it is heard too. In a world without air you hear nothing of it, as with every other sound you do not touch.
- You can climb onto a giant and ride it. Jump at its tail, a lowered leg or its flank and the robot grips the hide and pulls itself up onto any ledge of it up to about head high, 2.3 m off the ground with the jump, where rock as high still stops it. On its back the robot stands, and while the giant walks, turns and sways it carries the robot along as a moving ship deck does: you stay where you stand unless you walk. If it bucks, rolls steeply or speeds off harder than your soles hold, you slide and fall off.

### Changed

- Bosses fight with their whole body. They used to pick a fixed combo by distance before checking that its moves could reach you, then drop every move that could not, which left the stomp and the spit. Now each step is picked when its turn comes, among the moves that reach you where you stand: in front, on a flank, behind, under the belly or between the legs, or on the back. Each move is scored by where it strikes, by what you did lately, and by how well it follows the last one: a boss you keep jumping over stomps less and slams, rears and bites more, and after a ring of dust it spits where you land. It never makes the same move three times running. Under half its health it strings two or three moves with shorter gaps, under a quarter three or four. When nothing reaches you it moves: it backs off and steps aside from you under its belly, and turns round to bring you in front of it when you stand on its flank or behind it, so a flank is an opening but never a safe place.
- Small animals fight as a pack. On the Normal level a second animal comes in as soon as the first one swings, so two can strike together, a beat apart. An animal you are looking at curves in to strike from the flank instead of walking straight at you. Each blow waits at its peak for a short breath of its own, and each animal backs off for its own while after a blow, so no animal strikes on a steady beat you can count. An animal reads your jumps as it reads your rolls, and prefers the moves a jump does not clear.

- The dodge roll (C) is a real dash. It carries you 4.5 m in 0.6 s, fastest on the first frame and easing out, the way you move against the camera, or ahead where you face when you stand still, never on the spot or backwards. The robot turns to the dash and rolls over its shoulder along it: it tucks in, turns once as far as it really rolls, so its feet do not skate, and rises as you run on. No blow touches you for its first 0.4 s, where it was 0.3 s, and another dodge waits a quarter second after it, on top of its stamina. It stops at a wall, follows slopes and carries off a ledge. In first person the view dips and comes back up, and never turns over. The arms no longer sweep back out of the tuck during a roll.
- The home base looks like a real outpost, not a toy house. Every edge of every panel, frame, leg and drum is bevelled, so light catches it. The walls are insulated composite panels cut by seams, each panel a shade lighter or darker than the next, on a steel frame whose ribs stand out of them; a band covers the edge of the floor and a drip edge runs round the roof. The habitat stands on jacks with foot pads over a foundation set back under the floor. Windows have frames and sills, and the door a jamb, a stop and a housing for its motor. Conduits climb the walls from the cabinets, and the roof carries a radiator, two vents and a cable tray. Metal frames are bare and shiny, paint and cladding are matte, and the chamfers of painted parts are worn to bare metal in places. Dust in the colour of the ground climbs the foot of every wall and lies thin on what faces up. Inside, the floor is tread plate and each ceiling light sits in a metal housing. Colours are quieter: hue stays on the hazard marks, the guide lines and the tank bands.
- Minerals look like the real ones. Every mineral node of a cave and every crystal in dug ground now grows in the habit of its mineral on a lump of dark host rock: quartz, amethyst and ice in six-sided prisms with pointed tips, galena and pyrite in cubes grown through each other, sulfur and chromite in double pyramids, wolframite and ilmenite in thin blades, malachite and kidney hematite in rounded grapes, native copper in branching twigs, and meteoric iron, osmium and basalt in one massive lump. The rocks of the land and the nodes are textured: the host rock has a fine grain with veins and specks of the ore in its colour, malachite shows its growth bands, meteoric iron and jade their crossing lines, clear crystals a milky cloud, and fine relief catches the light. Metal ores shine like metal and clear crystals like glass, each by its real lustre and refractive index, and the faces open to the sky carry a weathered crust: green verdigris on copper, rust on meteoric iron, pink cobalt bloom on cobaltite, a white rind on flint. A node you mine down to half its mass breaks: its crystals snap to flat stumps, and it is solid exactly where it is drawn.
- Sounds ring where you are. Outside, a sound now comes back off the ground and the land round about, a few faint reflections that die within a third of a second, where it used to sound bone dry. A far sound is more echo against what arrives straight, up to four times more, so you hear its distance as well as its loudness. In a cave a sound rings long and dark, about 1.4 seconds, and deep in a cave the wind, the rain and the sea outside come through the rock muffled, as through the walls of the base. Animal calls ring in the room round you too. A world without air rings with nothing.
- Cave walls look like the rock outside. The floor, walls and roof of a cave take the same photographed rock and cliff as the ground under the sky, laid in three directions, with scree on the floors, and the walls are smooth where they bend and keep the edges of the rocks on them. They are lit only by the cave and what little sky comes down the mouth.
- Cave light comes from something you can see. Each light shines from a glowing fungus, crystal or vine, where it hung in the air in the middle of the tunnel, so pools of light gather around the glowing life on the floor and the walls. Glowing fungi, crystals and vines now glow through the camera exposure, so they keep their shading instead of showing one flat colour.
- Giant cave fungi look like fungi. Caps and stems are smooth and finely rounded. A cap rounds down to a rim that rolls under, and no rim is a perfect circle. Forty thin gill plates hang under it, short ones between the long ones, as on a real mushroom. The stem swells to a bulb at its foot and carries a torn ring under the cap. A cluster mixes ages, from closed buttons to old flat caps, with up to five small ones at the foot of the giant. Caps are speckled, the gills are finely lined, and stems are fibrous. Only the gills and the speckles glow, so the light comes from those parts and not from the whole fungus.
- The plants hanging from cave roofs are roots now, not flat triangles. From each crack hangs a clump of three to seven tapered roots of different lengths. Each root bows out from the rock, falls straight down, kinks a little and sways slowly in the draught. Glowing leaves and tufts of moss grow along the roots, and a knot of bark sits where they leave the rock. In the bioluminescent grotto, glow-worm threads hang around each clump, beaded with droplets, each larva glowing where its thread meets the roof.
- Darkness is dark. Deep under rock no daylight reaches you: from 10 m down a cave with no lamp is black, where 4 % of the sky's light used to fill it. Your eyes open for the dark under rock, stop for stop as the sky's light fades, up to the limit of a handheld camera at night (EV100 5), so torches, cave lights, glowing life and your flashlight light a cave as they would to adapted eyes, while starlight alone stays black. The lights and the glowing life of caves give a twenty-sixth of their old light, so to the opened eye a cave keeps its pools of light at its growths and nothing blows out. The night is dark too. Its light is the airglow and the stars, a twenty-fifth of a full moon as on the Earth, where a fixed night light used to outshine a lamp 5 m away, and the full moon is seven times dimmer, so a torch, a flashlight or the ship's headlight lights the ground as it would. Your eyes follow dusk a third of each stop as before, then every stop of the night down to the same limit: a moonlit night reads dim and blue, a moonless one dark but not black, and the night sky keeps its painted look. A world without air has no airglow, so its night is black but for your lamps. The screens of your robot and of your companion are faint glows of about 17 lumens now, not lamps: build a flashlight or carry torches.

- Water looks like water. Its colour now follows its real depth: light fades through it colour by colour, red first, so shallow water shows the sand or rock under it with a green-blue tint and turns smoothly to dark blue by about 12 m. Before, the sea was drawn in six flat bands of colour and jumped from a thin bright shelf to dark blue at 1.4 m. The surface reflects the sky more at a low angle and less straight down, and its ripples are smooth instead of square blocks of 40 cm.
- Coasts look the same from the beach, from the air and from orbit. The edge of the sea fades in softly over its first centimetres, and the sand just above it is darker and wet. From afar the ground paints the sea over itself with the same colours as the near water, with the coast following the shape of the ground instead of the triangles of the terrain, so the jagged pale-blue fringe along coasts seen from high up is gone. The planet seen from orbit has the same dark sea and lighter shallows.

### Fixed

- A cave mouth on a hillside no longer drops a step at its back. The rounded lip started under the lowest ground a third of the way round the hole, up to 2 m under the rim behind it, so a steep wall ran down from the grass to a nearly flat lip, with a sharp crease between them. The lip now starts just under the rim right over it.
- The brow of a cave mouth no longer hangs into the way in. The rounded lip turned down a full quarter turn over the entrance too, so the rock over the way in came down 1.7 m under the ground and about 1.5 m into the hole, low enough to meet your head walking in. The lip over the entrance now turns only a little, and the rock slopes from it down to the roof of the tunnel.
- Sounds stay where they are while you turn your head. A call, a door, a blow or a far thunder clap was placed once when it started, so it turned with the camera for as long as it played. It now keeps its place in the world, and its level glides to the new side within about 10 ms, so a quick turn never clicks.
- Sounds in a cave are no longer muffled. Every sound more than 3 m away in a cave was taken as hidden behind a hill, 6 dB down and dull. Sounds in the cave with you are now heard openly, and sounds on the ground above come through the rock muffled.
- The pan follows the camera of this frame. The ears read where the camera was a frame before, so the pan lagged the view.
- Your own landings and slides are heard in the middle. They leaned a little to the right, as a step of the right foot does.
- A click on the map focuses what it hits. One click on a star, a planet, a moon or a galaxy selects it, shows it in the panel on the right and glides the map onto it in a quarter of a second, centred and framed for its size: a star frames its orbits, a planet itself and its moons. A click on its row in the list on the left does the same, and so does a click on a pin, home, the ship or a player in the list of a surface map. The level stays: Enter or the Open button goes in, where one click used to throw you into a planet's surface. A click on bare map keeps the focus, a second click on the same body moves nothing, and a drag of more than 3 pixels pans instead of focusing.
- The list on the left of the map no longer flickers. It was built anew twice a second whenever a distance in it changed, which while flying or in orbit was all the time, so the fill of the selected row and of the row under the pointer dropped for a frame and a click on a row could be lost. Its rows are now built once and their distances and names written in place.
- Dry ground looks dry again, from the ground, from the air and through the cockpit glass. The photographed ground textures kept the shine of a close-up photo, and their smaller far versions smooth away the bumps that break it up, so within about 2 km soil, grass and rock shone like wet ground whenever you looked across them toward the sun. Dry ground is now matte at every distance, and only the sand the sea soaks at the foot of a beach keeps a sheen. The cockpit glass also stops laying a lit blue haze over everything you see: it is clear, and only adds a faint reflection of the sun and the sky.
- Giants feel solid where you see them. Each part of a giant collided as a box around its plain shape: the corners stood out of the hide, so you snagged on air beside a leg and stood in the air over a round back, and a part swelled by the hide over a joint let you into it. Each part now collides as the drawn hide it carries, to within a tenth of its size. A giant also no longer shoves itself out from under a robot standing on its back.

- No ground stands in a cave alcove any more. A side alcove ran out with no check of the ground over it, so near the sea it could pass just under the turf, and the coarser ground drawn a few chunks away crossed its bore with nothing to stop the robot. An alcove now stops where the ground over it gets too thin, as the tunnel does, and is left out when there is no room for it.
- Stones on high rock are boulders again, not hills. A stone grew 6 % for every metre of rock above the sea with no limit, so on a plateau 3 km up an obsidian shard or a sandstone boulder stood over 100 m tall, faceted and untextured. It appeared only when you were already close, so you could fly into it. High rock now holds stones at most three times the size of lowland ones, a few metres at most.
- Ground dug while its stretch of terrain was being redrawn at another detail level no longer goes back to the undug look over a dug hole. The robot fell into a crater or a mined hole it saw as flat ground, until that ground was redrawn again; this could happen just after landing or when another player dug near you. On every other ground the robot already stands exactly on the surface drawn, dug or not.
- Cave entrances open properly. The ground around a cave mouth is now drawn with its hole whenever the cave itself is there, up to about 190 m away, where a coarser drawing of the ground could lay a sheet over the mouth that you walked through, and leave the rim of the hole hanging in the air beside it. The boulders and rubble around a mouth stand on the ground you see at every distance, sunk into it, instead of floating off a slope, and they keep clear of the hole instead of poking over it. The flat slabs that hung over the brow of a cliff mouth are gone. Caves no longer open in ground too steep to walk up: a mouth sits on a slope the robot climbs without sliding back. The last 6 m of ground up to the mouth can be walked too, where a mouth could open just past the top of a cliff.
- Cave entrances read as rock, not shards. The rock from the lip of a mouth down to its tunnel is cut into pieces under a metre, roughened, and kept under the grass around the hole, where long flat slabs of it stood up out of the ground. The boulders around a mouth are rounded, with three rings of eight corners, and a boulder on steep ground grows at most twice its height, where it grew into a tall spike. The ground now turns down into a mouth over a rounded lip, about 1.5 m in radius, in four rings that shade smoothly, where it broke at a sharp edge; at the back, where you walk in, the lip only eases onto the ramp. The waves in the rock fade out where it meets the lip and the tunnel. Around the hole the grass gives way to bare rock over 1.5 m, thinning out blade by blade, so the ground and the rock of the mouth meet with no edge.
- No more walls in cave tunnels that you walk through. The edges of the ground over a shallow tunnel hung a strip 3 m deep, drawn but not solid, down through its roof. They now stop short of every cave.
- The ground no longer rises through the home base when you respawn. The ground around the base used to be drawn for a moment in the shape of a coarser level, up to your torso, and then ease down. After a respawn or any other jump of the robot, the ground near it now shows its final shape at once.
- Swimming is heard. Each stroke splashes and swishes as the arms catch the water, once a swim cycle, harder and more often the faster you swim. Going into the water and coming out of it splashes, louder the faster you go: a fall from a height lands with a heavy splash, wading in with a light one. Other players' robots stroke and splash where they swim. With your head under the water the world is still heard muffled, as before.

- Swimming in first person shows the view from the robot's own head. The camera stayed at the head height of a standing robot while the body lay along its stroke, so it sat behind and above a headless body and looked down onto its back and backpack. It now sits at the eyes of the swimming head: you see your arms reach and pull at the edge of the view, and the torso and backpack stay behind you. A robot swimming at the surface also rides a little higher, its head and eyes above the water.
- In multiplayer, a friend's robot is solid. You stop against it and can walk round it, as against a wall, where you walked through it; your ship and your companion meet it too. Your swings and shots still hit it as before. A friend sitting in a ship lets you through: the ship is the solid there.
- Joining a friend's server keeps the loading screen up, on "Joining the session", until the ground dug on that server and the other players have arrived, for 10 seconds at most. You no longer start in a world where dug holes and friends pop in a moment later. Hosting or playing alone waits for nothing new.
- Lines and shapes no longer flash on screen and meshes no longer flicker, as they did on Apple Silicon Macs. Bevy kept stale draw batches for a view that lost a render phase; the game now carries the upstream fix. The camera also keeps the same render passes all the time instead of switching them with the height, near water and in an entry. A change of the Ambient occlusion setting now applies at the next load.
- No more stray white splashes in flight. A fast pass throws spray only within about 9 m of the sea, the size of the ship, where at 300 m/s it threw spray from 100 m up, and the spray and its mist no longer spread wider the higher the ship flies. Snow drifts only in freezing air, where it streamed past the camera above 55 m on any warm day, and nothing drifts inside the cockpit. Spray and mist still in the air when the ship leaves the planet's frame disappear instead of hanging frozen in the view.
- On Windows and Linux the game window opens maximised, so it fits the screen above the taskbar at any display scaling. At 125 or 150 % scaling the window was taller than a 1080p screen and the HUD at the bottom sat under the taskbar. A saved fullscreen setting still opens fullscreen, and macOS keeps its window size.
- On Windows the game draws through Vulkan where the graphics driver offers it, and through Direct3D 12 only where it does not. It never falls back to OpenGL. To force one, set `WGPU_BACKEND=vulkan` or `WGPU_BACKEND=dx12` before starting the game. The log says which one it asked for and which GPU it got.
- F1 hides the interface with a word on how to bring it back: a toast says "Interface hidden" and "F1 to show" and leaves after a few seconds. Other toasts that come while it is hidden are not shown. The interface always shows again in a new session.
- No more stray triangles and streaks on screen. Foam, sparks, smoke, clouds, animal signs and the cockpit drops change shape every frame, and a still one kept drawing from where its old shape lay in video memory, through the shape of something else.
- No more crawling lines across the picture. Each game pixel is now drawn the same whole number of screen pixels wide and tall, where a 1440 pixel high screen stretched it 2.67 times and doubled every third row and column. A window is drawn at most 540 game pixels high, cut by less than one game pixel at its edges: a 720p window now shows 360 rows of chunkier pixels, 1440 shows 480 and 4K shows 540.
- No more teal-green screen below sea level on dry land. A camera in a hole dug below sea level, inside the shore or in a deep pit was taken for under water, and the sea's colour filled the view and the sky. Only where the sea is drawn does the view go under water now.
- The heat glow of a fast entry, the clouds and the star streaks no longer divide by zero on their first frame or edge-on, which could leave black or coloured blocks on Metal.
- A knife reaches the smallest animals of every body plan. With the crosshair on an animal it calls in reach, every hand weapon now lands on animals of every body plan and build from 0.4 to 600 kg, where a knife missed 16 small, low ones: short-legged rats, worm-like animals and crystal creatures. The robot crouches lower to a target at its feet. A swing at the feet comes down from overhead whichever way the mouse moved, since a blow across passes over a small animal. A blow is aimed so the tool itself crosses the point under the crosshair, where it was aimed straight ahead of the shoulder and the tool passed 4 to 18 cm off. A fast swing is followed along its arc between two frames, where it cut the corner over a low animal. The crosshair calls an animal in reach only within 95 % of the reach, since the body sinks through a blow and its last few centimetres are not sure.
- The first animal you meet no longer freezes the game for a moment. The boot screen now draws every hide, the fur on it and the trim of its head once, in each covering, so the game has them ready before you see an animal.
- A cloud passing over you darkens only what stands in its shadow. The sun used to dim by the cloud over the camera, so every animal, robot and prop went dark at once while the ground beside them stayed in the sun. Animals are now lit by the light of their own place, like the ground and the grass: an animal under a cloud is in its shadow and one in the sun beside it is not. The picture no longer brightens when a cloud passes over the camera.
- Animals in a cave no longer look green on their shaded side. Lit by the light of their own place, they still took the full sky and the green bounce of the grass over the cave, which the rock around them does not get. Their sky and ground light now dims under the ground as the cave rock's does, and so does the grass seen from a hole. Outdoors nothing changes.
- Pit floors no longer show black specks. The light the walls of a pit send was added after the clamp of the ground light, so in deep shade it could go below black.
- Shadows touch what casts them on Low shadow detail. Low with the 55 m reach drew one coarse cascade over the whole reach, so the robot cast a blob that floated off its feet; Low now keeps two cascades, and the shadow biases follow the size of a shadow texel.
- Shadows fade in after sunrise and out before sunset instead of popping on and off, and a sun that hovers on the horizon no longer switches them on and off.
- Reflections in calm water follow the brightness of the picture: at night and in full sun they were drawn at a fixed exposure.
- Horns grow from the top of an animal's skull, above and behind its eyes, and point up, out or back. Some horns rooted at the mouth and stuck straight forward through the jaw, and a horn could sprout from the middle of the snout. Only rhino-like chargers still carry a nose horn, on top of the snout.
- Tree and bush leaves are solid again. Up close they showed the ground and the sky behind them in odd, inverted-looking colours, because each leaf was lit by the surface behind it instead of its own. Leaves are now lit by their own faces and keep their cut-out shape, against the sky and against the ground.
- Animal fur takes the light of its own shape. Each shell of fur was lit as the ground behind the animal, which tinted coats with the colour and shading of the terrain. Dust, smoke and spray are lit by their own faces in the same way.

## [0.18.2] - 2026-12-06

### Added

- A chat, as in Minecraft. T opens a one-line field at the bottom left, and / opens it with a / typed. Enter sends the line and Esc closes the field. While it is open every key types into it and no key of the game acts. The last 8 lines show above the field for 8 seconds after they are said, then fade; all of them show while the chat is open. A line shows in your own game only for now: chat with other players comes with 0.19. The chat key can be rebound under Controls.
- Development builds take commands in the chat instead of keys on the function row: /help lists them, /tools hands the next starter tool, /arsenal fills the pack with every weapon, /toast shows sample toasts, /gallery opens the gallery of the kit, /give puts stones in the pack, /heal repairs the robot, /home walks it to the repair station, and /debug shows or hides the debug overlay. F8, F9 and F10 no longer do anything. A release build has no commands and says so.
- Some animals carry a ridge of spines down the back, over the torso and on along the neck and the tail, where only the tail had a pair of spines before. The spines are tallest over the shoulders and shrink towards the head and the tip of the tail, swept back like the crest of an iguana. Armoured animals grow a row of plates instead, tallest over the hips like a stegosaur's. Dangerous reptile-like animals grow it (sprawlers, stalkers, theropods, behemoths and shelled animals that hunt, ambush or grow large), and it can be the feature an animal is known by; grazing mammals do not. A ridge has 3 to 9 spines and costs at most one body part per segment that carries it.
- Caves have shadows. The three cave lights nearest you cast shadows, so rocks, plants and creatures in a cave now throw them on the walls. As you walk on, a light hands its shadows to the next over 0.6 seconds, so no light pops. Your own robot lamp casts shadows in caves too, whenever the sun's shadows are on. With shadows off in the settings, caves stay as before.
- A HUD size, under Settings, Accessibility, beside Interface size: 50, 60, 75, 90, 100 or 125 percent of the interface. It sizes only the HUD over the game, markers and the crosshair included; the menus keep the interface size. At 720p the steps round to whole pixels, so 60 shows as 50 and 90 as 100.
- Repair at the base is heard and shown. The station hums while it works, its pitch rising as the robot comes back whole, the condition corner says "Repairing, 4 s", and when the robot is whole a chime rises and a "Fully repaired" toast shows.
- Mining has a sound for every step. Each blow sounds once, in the voice of what it hits: soil thuds and crunches, stone rings short and gritty, crystal rings glassy and long, and copper, galena and other soft ores knock low and dull. Ironstone, chromite and other hard ores clink heavy. A node in a cave wall rings lower than a loose rock. A creak rises with each crack stage. The breaking blow snaps with a low thump, and chips tick down for about half a second. A refused blow or a pick too soft clanks off. Bare hands scoop, and a block or level dig breaks deeper. A piece going into the pack ticks. A better pick hits louder, and no two blows sound alike.
- Death has a sequence and a respawn button. When your robot is destroyed it powers down with a falling whine, the world slows to 30 % (alone in the world; in multiplayer it never slows) and darkens. After 1.5 s a panel says "Robot destroyed", why ("Killed by a <animal>", "Caught in a blast", "Crushed", "Killed by another robot"), how far from the base it fell and whether your gear waits there. "Respawn at base" works from 2.5 s; nothing respawns by itself. The robot then wakes at the base under a black veil that clears.

### Changed

- Animal bodies are rebuilt, so in multiplayer everyone should play 0.18.2: with a 0.18.1 player in the session, a wound or a cut lands on another part of the animal on their screen.
- The surface map has rounded corners like the panels around it.
- A blow throws a light animal back and barely moves a heavy one. The push of a hit followed the length of the animal and the share of its health the blow took; now it follows the speed the blow can give the animal's mass, so a hammer blow knocks a fox back and only rocks a horse.
- A sprinting robot can catch any fleeing animal. A fox fled at 8.6 m/s and a horse at 11, faster than the robot's 8.5 m/s sprint, and on a light world even small animals got away; now no animal flees faster than 7 m/s.
- Every attack an animal starts is told by its cry. An animal cried at most once every 1.5 seconds, so an attack that came soon after another came in silence; now each new attack barks or roars as its wind-up begins, and the chained blows of one combo still cry once.
- The dig mode key moved from T to F, and T now opens the chat. A dig mode you left on T moves to F, unless F already does something else on foot.
- Jellies, swarm members, crystal creatures and small animals have a smooth skin. They were built from separate low-poly balls, boxes and cones, so a jelly looked like a faceted saucer, a crystal creature like a box with prisms stuck on it, and a small animal like a low-poly ball. Now one skin covers the bell and the tentacles of a jelly and squeezes with it as it pulses, covers each swarm member, and covers the core of a crystal creature as a rounded mineral body that rolls with it, its prisms still sharp and hard. Every animal longer than 5 cm grows a skin, where only animals over 30 cm did; an animal under 30 cm gets a skin a little coarser than a large one.
- Necks and heads are shaped like a real animal's. A neck was a stack of equal discs pushed into the middle of the head; now it is broad where it leaves the chest, narrows to a waist and flares again into the jaw, with a smooth top line from the withers to the poll and the throat hanging under it. A long neck like a giraffe's keeps a slimmer waist. The neck meets the head at the back and underside of the skull, so the head hangs forward of and over the end of the neck, and the head tilts with the neck: a grazer on a raised neck lets its head hang, a hunter holds it level. Heads have more masses: a domed cranium, a brow ridge over the eyes, cheekbones that stand out behind the eyes, a lower jaw with a visible angle under the ear, nostrils that swell the tip of the muzzle, and a muzzle that runs from round to square. Hunters have broad cheekbones, a heavy brow, a deep jaw and a boxy snout; grazers a smoother, rounder face with wide nostrils. Every species draws its own mix.
- Animals no longer pass into each other, tails included. A tail used to sink into the animal beside it; now it pushes the two apart, softly so a swaying tail does not make them jitter, and it moves with its body when a collision pushes it. A crowd settles in one frame without overlap, and animals steer round the whole length of a long neighbour, its tail included, not only around its middle.
- Slimes are one soft mass, like a sea slug or a blob of jelly, where they looked like two pillows stacked on each other. A slime spreads on a broad, low pad with a flat underside on the ground, swells into a hump behind its middle, and pushes a raised lobe out in front that carries its eyes, so its front reads from any side. A mounded slime piles one or two smaller lobes toward its back. One skin covers the lobes with no crease between them, and each slime leans a little to one side.
- Animals wear the colours of real animals. Hides were candy pink, mint green, salmon and baby blue; now the colour of an animal's tissue shows as an earth tone: pink becomes a sandy or rufous brown, mint an olive or a grey green, blue a grey, yellow an ochre, and every hide is darker and duller than before. Heavy animals are the dullest. Animals under about a kilogram, and small scaled or feathered ones, keep stronger and brighter colour. The belly is still paler than the back, but on a dark animal it is a paler brown, not a white patch. Loot and crafting read the same tissue colours as before.
- The animals of one planet look like relatives. Each planet has its own band of earth hues, 70 degrees wide, between rufous brown and a yellow olive, and every hide of that world falls inside it. No band reaches the green of grass. Each planet also has one accent colour, which its animals share.
- The animals of one planet share a body type. On one world they all have somewhat longer or shorter legs, longer or shorter muzzles, and a stockier or slimmer build, by up to 8, 8 and 6 percent. Each species still differs more from the next than one planet differs from another.
- Animals stand out on the ground. A species is either dark or pale, never the middle value of grass and soil, so one planet has dark, mid-brown and pale animals. Large animals are duller: no heavy animal is a saturated orange or maroon.
- The largest animal of a planet is no longer a glossy pink balloon. A heavy land animal wears a dull hide whatever it is made of, and wet animals take the hues of their planet. No animal has a mirror shine.
- Pale stripes are a lighter tint of the coat, cream or buff, not white. Stripes, bands, spots and blotches have soft edges, and blotches are fainter. The stripe along the spine fades at its edges.
- Fur is shorter and combed toward the tail: it lies flat along the back and stands out at the chest, the belly and the rump. The lower legs and the feet are almost bare, so a foot is no longer a pom-pom. The zigzag bands in fur seen from far are gone.
- Pale animals are cream, sand or grey, never a naked pink. Fur is at most 6 cm long and 2 percent of the body length, so a giant no longer wears sheets of it, and it vanishes at a distance instead of turning solid. Slimes and radial animals grow no fur. Pale stripes run under the belly, which stays paler than the back.
- Scales have lighter grooves and vary in size along the body. Skin folds are fainter. Gums and tongues are a dull dark red, not lipstick red. Sails and ears carry less of the accent colour.
- The lower legs and the face of an animal are the colour of its body, a little darker, and darker still on cold worlds. No animal has near-white lower legs any more.
- Horns, spikes, back plates and shells of bone are horn-coloured: bone, grey, dark brown or near black, tinted by the hide. A venomous or spined animal has dark tips on them, where it had bright red, yellow or white ones. A sail, a fan or a crest is the colour of the hide with a darker rim, and it is the one place an animal may show a strong colour: the warning colour of a venomous animal, or the accent colour of its planet on about half of the others. A venomous animal still wears its warning colour along its spine.
- Marks keep the hue of the hide. A stripe or a spot could drift toward the colour of another tissue; now it turns by 18 degrees of hue at most.
- Bare skin and fur are matt. Bare-skinned animals shone like balloons. Scales keep a faint sheen, horn and shell are semi-gloss, wet animals stay glossy.
- Skin folds are fine, faint lines on the trunk, and widen and darken only at the joints and along the neck, where they looked like cracks across the whole body.
- Fur reads as short, soft hair. Its locks are narrower with finer strands and a low contrast between a lock and the parting beside it, with no dark gaps. Near the camera the coat stands in six thin layers of single strands instead of four layers of clumps, 5 mm apart on a 2 m animal, thinning evenly to slightly paler tips, and the pile is shorter: 3 cm on the trunk of a 2 m animal, where it was 5 cm.
- Animals have larger heads on thicker necks. A head is now about as long against the body as on a real horse, wolf or lizard, and a short neck is deep where it leaves the chest and narrows to the skull, where it was a thin stick with a small head on its end. Long necks stay slim.
- Eyes read from a distance. The eye of a large animal no longer shrinks to a dot, the lids open wider, the brow stands out more, and the rim of the lids is a dark line on a pale face and a pale ring on a dark one.
- The mouth is a darker, wider line that ends in a clear corner, between lips a little darker than the muzzle.
- Sails, crests and manes grow out of the body. A sail on the back has a thick fleshy base that follows the line of the spine and thins to a rounded rim; a crest runs along the top of the skull and a mane along the nape in the same way. Before, each was a flat fan stuck on at one point.
- Armour is a row of small plates along the middle of the back, tallest over the hips, in place of two slabs. A row of spines or plates now rises from a low keel, so it reads as one ridge.
- A back carries one thing: a sail, or a row of spines or plates. The lone spikes on the shoulders and on the chest of the two-legged predator are gone, and horns grow only on the head.
- Hunters and plant eaters differ at a glance. Most grazers carry a full set of horns; a hunter is told by its jaw and carries small horns at most.
- Eyes are larger and carry a small pale glint, and no fur hangs over them. A closed mouth shows a dark line and no red.
- Every neck tapers from a deep root at the chest to the width of the head, long necks most of all. The plume at the tip of a tail is a thin round lobe that carries the tail on, where it was a flat card set across it.
- Back plates are flat, pointed and overlap, largest in the middle of the row, and stand sunk in the back. A sail is thinner, tallest over the shoulders and slopes down to the hips.
- Animal legs taper and end in feet. A leg was a pipe of one thickness from the body to the ground; now the upper arm and the thigh are thick slabs of muscle, the forearm and the shin clearly thinner, and the cannon bone thin, with an elbow, a knee and a hock each a touch wider than the bone under it. Two-legged animals have a drumstick over a thin shank, hold the thigh against the body with the knee forward and stand on shorter, bent legs. Rhino-like, elephant-like and bear-like animals stand on thick, nearly straight columns, and the six-legged stalker spreads its three pairs of legs along its trunk. Every leg stands on a small, low foot that fits the animal: a long flat sole for bears, a short paw for cats, wolves and weasels, a hoof barely wider than the leg for deer and cattle, three toes for two-legged runners and theropods, a round pad for rhinos, elephants and tortoises. Shoulders and haunches lie flat against the side of the trunk and no longer stand over the back or beside it as balls. The front and the hind legs stand further apart, so they no longer cross under the belly at a trot, and the trunk of a short animal is longer to carry them; deer and giraffe-like browsers stand on straighter legs. Every species is rebuilt from its seed.
- Spiders, insects, centipedes and star walkers stand on jointed legs. Their legs were cones stuck under the body like the legs of a table; now each leg is thin, leaves the side of the body upward to a knee that stands over the back, then comes down to the ground outside the body and narrows to a blunt tip. The legs fan out: the front pair reaches ahead and the hind pair back.
- Insects and spiders have two body sections. The legs grow from the front one, three pairs on an insect and four on a spider, and a larger round abdomen sits behind it.
- Centipedes and worms are a chain of overlapping rings that swells behind the head and thins to a pointed tail, where they were a row of equal segments. A centipede has three to five pairs of short legs on its leading segments and a legless tail, where it had up to seven pairs.
- Stacked slimes are one mound. The smaller lobes rise out of the body under them and lean forward, where they were discs laid on top of each other.
- Crystal animals show their facets. Each flat face has its own tone, paler where it looks up and deeper underneath, and some faces carry a vein of the animal's second colour, where the whole body was one flat grey blue.
- Crystal animals are living clusters of crystal. A crystal was a block or a ball with a few spikes stuck around it; now it is a low, broad bed of crystal, or a ball split open on its back, with eight to ten six-sided prisms of very different lengths growing out of it, each ending in a point of its second colour. The prisms crowd the back and the top, longest there and shortest low at the front, as quartz grows out of a rock. A rolling crystal rides up on its prisms and tips over them.
- Four-legged animals are built like real ones. Their chest is deeper than wide, their legs have three bones in a zigzag (the elbow back, the knee forward, the hock back over a cannon bone), the legs join the body at the shoulder and the hip rather than under the belly, and small animals stand crouched while large ones stand on straighter legs. Every species is rebuilt from its seed, so known animals look different.
- Animal coats follow real patterns. A tail and the lower legs carry rings that grow out of the body pattern, so a spotted animal may have a ringed tail but never a spotted tail; very small animals (under half a kilogram or too short for the marks to read) and very large ones (over two tonnes) are plain. Marks are a duller shade of the hide's own colour with a light tint of the accent, never a loud blotch of another colour, and no mark is narrower than about 5 cm. Backs are darker than bellies, a little less than before, and the face, the tail tip and the lower legs show their darker or paler points more clearly. Every existing species looks a little different.
- The trunk of an animal has the lines of a real one, where every trunk was one egg or one box. A grazer has withers over its shoulders, a dip behind them, a croup over its hips and a rump that rounds down to the tail; its chest is deepest between the front legs, widest low down, and its belly rises to a tucked flank before the hind legs. Each build has its own lines: deer are narrow with a high flank, rhinos, bison and bears are barrels with a low belly and withers over the croup, the giraffe-like browser slopes down from very high withers, weasels are a long even tube, lizards are low and wide, and two-legged runners and theropods carry a deep chest forward that narrows to the tail. The lines vary a little from one species to the next. Every species with such a trunk looks different; collisions and hits are unchanged.
- Animal heads are skulls, not balls. A head has a cranium at the back and a muzzle that tapers to the nose, a forehead that steps up from the bridge of the nose, cheekbones behind the eye and a lower jaw that deepens to its angle. Each kind of animal takes the skull of the real animals it is built from: short and broad with a strong stop for cats and bears, long and deep for cattle and deer, long and narrow for runners, flat and long for crocodiles and lizards, a bill for birds and tortoises. Two species of one kind differ in muzzle length, width, depth, forehead and cheeks. Large animals have longer faces and smaller eyes for their head, and no animal has the large low eyes of an infant. Plant eaters carry the head a little lower than hunters.
- The mouth of an animal reads as a mouth. A dark mouth line runs along the muzzle to under the eye on hunters and ends before it on the others. The lower jaw of a hunter is as wide and as long as the skull over it and hinges behind and below the eye; its teeth, gums and tongue show only when the jaw opens. Mammal-like animals have a dark nose pad with nostrils at its sides and ears on the head, small and round on bears and weasels, large on deer and bats.
- The face of an animal continues the colour of its neck. Stripes, bands and spots run over the back of the skull and fade out before the eyes, and the face wears its own marks: a darker or paler muzzle, a ring or pale spectacles around the eyes, a blaze down the forehead, a pale chin and throat.
- Four-legged animals move their bodies like animals. The hips and the chest bob as two balls out of step, each dropping as its own legs take the weight, so the back rocks between them; the head bobs less than the chest, a little after it, and stays level. At a gallop the back arches and stretches with the stride, swinging the neck, the tail and the hips. Light animals bounce and heavy ones lumber with a flatter bob.
- Hunters look like predators from afar. A hunter or an ambusher holds its head low and forward on a shorter, thicker neck, its back is more level, and its flank is tucked up lean under a deep chest. Its muzzle is broader. A grazer or a browser holds its head higher on a longer neck and has a fuller, rounder belly. The same build of the same weight now has a different outline as a hunter and as a grazer.
- The map shows three keys, on one quiet line under the columns: Pan WASD, Zoom = -, Go G. Its buttons, tabs and search box no longer carry key chips, and the lines "Pan WASD Zoom wheel or + - Whole 0" and "More below: Page Up, Page Down" are gone. Every key still works, and the full list is in Options, Controls. The sentence under Go and the empty lists name no key either.
- Every gun and the bow has a range: the shotgun 12 m, the pistol 25 m, the launcher 35 m, the bow 40 m, the carbine 45 m, the rifle 90 m and the beam 140 m. A round does full damage up to that range, then less the further it flies, down to a quarter at twice the range.
- The robot steps through a javelin throw. Its weight goes from the back foot onto the front one as the hand whips through, where the legs used to drop the coiled stance of the draw the moment the javelin left.
- The robot draws the bow as an archer does. Raising it turns the body side-on, the left shoulder toward the target, while the arrow stays on the crosshair. Holding the trigger pulls the string hand back to the cheek, and on release that hand snaps back and out, then settles.
- A swing at an animal at your feet comes down onto it. Looking down moves the mouse down, which asked for a rising blow, so a blade scooped up from below; a blow asked from below at a target under the hips is now an overhead.
- The condition corner at the bottom left reads at a glance. One line says "Health 64%" over a bar, white, then orange under half and red under a quarter, where it adds "Critical" and names the head or the torso when that is what holds the health down. The health is the lowest of the mean of the parts and of the head and the torso, so it reaches 0 exactly when the robot falls. Up to three hurt parts say what they cost: "Right leg 20%: slower", "Left arm 10%: holds nothing", "Head 60%: fatal at 0%". The figure of the ten parts is a small picture beside them, and the shield and stamina meters line up under the bar.
- Under a quarter of health a soft, low pump beats, faster and louder as the robot nears 0, with the red edges that already breathed there.
- Getting hit sounds like the robot: a short clank of its plate and a servo that stutters, louder the more the blow took, muffled and heavy for a hard blow. A burst of blows sounds once. It replaces the thin ping of a blow on a robot.
- The minimap has rounded corners. Its ground, which turns with you, is cut to them, and the marks waiting on its rim sit a little further in so none is cut at a corner.
- The HUD sits closer to the screen edges: 16 pixels from the edge at 720p instead of 32, so it covers less of the world. Menus and full screens keep their margins.
- The Pack, Craft and chest screens take the shape of the map: a bar of tabs with Close on top, then a list, the chosen item or recipe in the centre, and its details and actions on the right. Buttons no longer show keys; every key still works.

### Fixed

- The mouse wheel zooms the map on a Mac too. A Mac reports its wheel and its trackpad in pixels, which the map took as a two-finger swipe and panned. Scrolling up or down now zooms toward the pointer; a sideways swipe, a drag and W A S D still pan.
- Animals in caves walk about instead of standing still. With the robot in their chamber they kept freezing in place, or pushing against an unseen edge until they gave up; now they turn along the walls of the chamber, pace it while they watch the robot, and stand their ground when backed against a wall. With no robot near they head for a new spot every few seconds.
- On a server, a dig the server refused no longer leaves the ground drawn wrong. When a refused cut was taken back and a new one dug before the ground was redrawn, the old shape stayed on screen; now the dug patch is rebuilt.
- On a server near its limit of dug ground, a dig the server kept is no longer taken back. The game counted patches that hold only craters, which the server never sees, so it thought the world full sooner than the server did.
- Weapons reach animals smaller than the robot. A blow now aims at the part of the animal under the crosshair, where it aimed at the edge of a padded box around it, up to 27 cm above a small animal, so the swing passed over it. The robot stoops to a low target and the crosshair judges the reach from there, without a lunge the blow never made: what it calls in reach is hit, by every hand weapon, on animals of 0.4 to 600 kg.
- Guns and the bow land where the crosshair points. A round is aimed above the point by as much as it falls on the way, where it flew straight at the point and dropped under it: an arrow fell 1.3 m short at 30 m and missed a small animal from 5 m on, a pistol round 12 cm at 25 m. With nothing under the crosshair, or a point past the reach of the round, it flies straight along the crosshair. The robots of other players count as under the crosshair, so a shot at a player is aimed at the player and not at the ground behind.
- Guns and the bow hit an animal close below the muzzle. A round aimed at a point less than 1 m ahead of the muzzle along the view flew past it to the far end of the view; now only a point behind the muzzle, such as a leaf between the camera and the robot, is passed by.
- A thrown javelin lands where the crosshair points. It is thrown above the point by as much as it falls on the way, where it flew straight at it and dropped short past a few metres. It sees an animal under the crosshair as far as it can be thrown, not only 12 m, but not one hidden behind a hill: then it lands on the hill where the crosshair is. It strikes an animal it passes before it plants in the ground under it, and one closer than its own length.
- A kill marks the crosshair twice as large and for longer than a blow. An animal under the crosshair but out of the reach of the held tool dims the reticle.
- Crystals, fungi, vines, mineral nodes, stalactites and stalagmites in caves rest on the rock. They were placed by the size of the tunnel rather than on its real wall, so some hung in the air, and a mineral node could grow in the opening where a side passage leaves. Each now stands on the rock the robot walks on, along its own up, on floors, walls and roofs.
- Cave crystal spires and giant cave fungi are solid. The robot, animals, the ship and shots stopped going through them. Vines stay soft.
- Stalk-and-cap plants and crystal clusters on the surface are solid all through, not only at a thin trunk in their middle, up to the height a robot stands. Smooth stones of the shallows, fallen logs and driftwood are solid too.
- The ship no longer sinks into boulders, rocks and mineral outcrops, or lands through an animal: its hull meets them as it meets trees and buildings.
- The robot no longer drops into a rock, a crystal or a node as it walks down its far side: it stepped down onto the ground found under its middle, through the side of the rock in the way.
- The robot stops at the tips of the spires of a cave mineral node, not inside them, and the pick still strikes the node.
- A thing dropped while facing a wall, a rock or a tree lies in front of it, not inside it.
- Bushes, berry bushes, cacti, fallen logs and wide plants on a slope stand on the ground with all their edge, not only at their middle: before, the downhill edge of a bush could hang up to 40 cm over the slope. At the brink of a steep drop a plant sinks at most as deep as before.
- The loading screen no longer goes black while the world finishes loading, and never lifts on a half-loaded world. The wake-up lines stay on screen until the world is generated, the ground around you is settled and sent to the screen, and every shader is ready; under them a quiet line says what is still being waited for, such as "Settling the ground" or "Preparing light". A world ready early runs the lines through in at most 0.6 seconds instead of making you wait for text. The world is drawn for a few frames under the cover, which then fades out in 0.4 seconds. The sounds of the world start only as the cover fades and come up over a second. The log file times each step of the load.
- The pause menu stays shut while your robot is down.
- A settings file that keeps the dig mode on T, because another action holds F, moves the chat to Enter, so both keys work.

## [0.18.1] - 2026-12-05

### Added

- A log file. Each run writes its log to the `logs` folder beside the worlds and keeps the last five. It names the version, the system, the GPU and the settings at the start, each settings change, each switch of the camera passes, and frames slower than 50 ms, at most one line a second, with what happened in them and where the camera was.
- Debug logging, under Settings, General: more detail in the log from the next start. `ABSTRACTIONS_LOG=debug` does the same.

### Changed

- A sprint leans further into the run: about 11 degrees at full speed and 4 at a walk.
- The dodge roll tucks deeper and turns at an even rate.
- At night the windows of the base glow warm with the light of the rooms, and the lit room shows through.
- The surface map covers the whole middle panel of the map screen, with no empty bands left and right. A wider window shows more ground east and west instead of a larger planet. The climate line, the place under the pointer, the scale and the keys that move the map now sit on a dark box over the bottom edge of the map. Pins, names, you, home and the ship stay on their places, and clicks, right-click pins, panning and zooming follow. The system, stars and galaxies charts are unchanged.
- The map shows three keys, on one quiet line under the columns: Pan WASD, Zoom = -, Go G. Its buttons, tabs and search box no longer carry key chips, and the lines "Pan WASD Zoom wheel or + - Whole 0" and "More below: Page Up, Page Down" are gone. Every key still works, and the full list is in Settings, Controls. The sentence under Go and the empty lists name no key either.
- The journey drops its footer of keys (Choose, Switch list, Close) and the key chips on its tabs and on Skip step, Current step and Hide tracker. The quest step still names the key it asks for.
- The "Fly home from the map" and "Orbital cruise" prompts show once a flight, for 6 seconds, when the cruise first becomes possible, and never while landed or on foot. Fly home shows only when home is on another planet or more than 5 km away, and not while a course is set. The headlight row of the ship readout no longer shows its key, the dig mode line hides in the ship, and a chest or a workbench no longer names its break click beside Open.
- The Back buttons of the menus and screens no longer show an Esc key: the button says it, and Escape still goes back.
- Far fewer key hints. The settings, the multiplayer screens and the field guide no longer list keys for what a click or a visible button already does. The multiplayer form still names Tab, which moves between its fields, and the field guide names only its page keys. Every key stays listed under Settings, Reference.

### Fixed

- Climbing in the ship or the wingsuit no longer turns tiles black or flashes the screen green, and freshly streamed ground no longer stays undrawn.
- A player who rejoins while a friend flies their ship sees that flight, and boarding no longer seats them in a frozen copy.
- On a server, the gear a destroyed robot leaves where it fell is kept by the server. Before, only the game of the player kept it, so a player who died and left before picking it up found nothing there on rejoining. The server keeps it with the pack, with no change to the protocol: a 0.18.0 server keeps it too, and a 0.18.0 game ignores it.
- The largest animal drops its loot once. In multiplayer, every player who saw it die dropped a full copy, so a kill with two players gave 6 units of each ore instead of 3. Now only the player whose blow or bleeding killed it drops the loot; the others see it fall and get the toast.
- The map search takes every key. Digits, spaces and signs now go into the search, where only letters did, and while the search or a pin's name is typed no key of the map acts: the digits, the arrows, Enter, G, H, P, R, Delete, W A S D, + - 0, Page Up and Page Down, the pin key, the map key and the board computer key only type. Backspace takes a character off the search instead of going back a level. Escape leaves the search and keeps the map open; the next Escape goes back or closes it.
- The facts of the map's detail panel no longer show a row cut in half at the bottom. Page Down now brings the first row that did not fit to the top, Page Up goes back a full page, and a row that does not fit whole is hidden until it does. "More below" shows only while a row is waiting below.
- Bared rock no longer looks like water. The rock a pit, a tunnel wall or a level cut lays bare under the soil is a warm dark grey-brown on every world, where it was a dark blue-grey that read as teal under the sky. Veins still show as bands of their mineral's colour in it. Open rock on the surface is unchanged.
- Cave lights no longer shine through the rock. Each light of a cave now stops a metre short of the nearest ground, so the ground over a cave and the slopes beside it stay dark at night. A spot under rock too thin for a light to reach 2.5 m has none.
- A dig the server refuses is undone. When two players dig the last cuts of a patch of ground at once, the one the server refuses no longer keeps a hole that nobody else sees: it fills back in, and the ground matches every other player's again.
- One click on the map focuses what it hits. On the system, stars and galaxies views a click on a planet, a star or a galaxy selects its row in the list and goes into it, as Enter does; before, that took a double click. On the surface map a click on a marker selects it and centres the map on it. A double click on bare ground still centres the map on that place.
- The map tells orbits from distances. On the system view the orbits of the planets are a quieter solid line. On the stars and galaxies views the rings around the middle are rings of distance: dashed, quieter still, each with its distance at its lowest point. Planets, stars and pins stay the brightest things on every view.
- `abstractions-server import` brings the tunnels and the block and level cuts of a world dug alone. It reads the dug ground file beside the world file, `<world>.ground4.bin`, and takes its craters from there too; a world from before 0.18 without that file still takes its craters from the world file.
- Keys no longer reach the robot or the ship behind a screen. While the map, the journey, the pack or a text field is open, the movement keys, the jump, the crouch, the wings, the helm, the headlight and boarding do nothing, and typing a name or a search moves nothing in the world.
- Turning bloom off no longer makes the game stutter. It took the high dynamic range off the camera as well, so every material had to be prepared again, on a Mac while you play. Bloom off now only takes the glow away.
- Far shadows no longer shimmer and flash as the view tilts or speeds up. The shadow maps grew and shrank with the field of view, so their grid moved under every far shadow edge; they now keep their size.

## [0.18.0] - 2026-12-05

### Added

- Tunnels. A dig deeper than 1.5 m, or a dig into ground already dug that way, carves a round hole out of the ground instead of pressing a crater into it. Dig on and the hole becomes a shaft or a tunnel, with walls, overhangs and a roof you can walk under. The floor of a tunnel is solid, and a robot standing in one is not put back on the surface.
- Tunnels in multiplayer. On a server or in a world open to LAN, every dig carves the same hole for every player, and a player who joins gets every tunnel dug before. A world dug alone keeps its tunnels when it is opened to LAN. The server saves them in `regions4.bin` beside its world file. One patch of ground of 64 m takes 4,096 cuts and a world 262,144: past that the pick is refused and the HUD says "This ground is dug out. Dig somewhere else." or "This world is dug out. It takes no more digging."
- The dug ground of a world is saved beside its world file, in `<world>.ground4.bin`, compressed. The craters of an older world move there on its next save.
- Block and level digging. With a pickaxe or a hammer in hand, T steps how it digs, from a round hole to block to level, and a line above the prompt names the mode and its key. Block takes out the 1 m block behind the face you strike, on a grid, so floors come out flat, walls straight, and stairs and rooms square; it takes the blows of the hardest stone in the block. Level sets the ground to one height: the first blow locks the height you aim at, to half a metre, and each later cut takes out what stands above it, up to 8 m, within 1.5 m of the blow, and fills what lies under it, up to 2 m deep. The line gives the locked height from your feet: "Dig: level, 1.5 m below your feet". The key can be rebound under Controls. Changing mode or tool forgets the locked height.
- A block or a level cut gives the stone of each part it removes, a heap for each stone: a cut through a vein gives the ore of the vein only for the part that lay in it. A fill takes basalt from the pack, two pieces a cubic metre, and never an ore or a crystal; a toast says how much it took, or what it lacks when the pack has too little. The depth and hardness limits of the pick hold for every part of a cut, and a cut the pick cannot make is refused at the first blow with its reason. The block, or a disc on the locked height, is darkened where the next blow lands, and not while the pack, a menu or the map is open.
- Veins in dug ground. A dug wall or floor that crosses a vein shows it as a band in the colour of its mineral, strongest in the middle, so a vein can be followed by digging; the band is the same one the caves show. A crater dug through the 0.6 m of soil shows the vein under its floor the same way, so a pit a metre deep over copper already shows the copper. A crater that stays in the soil shows none.
- Crystals in dug walls. Where a dug face crosses the core of a vein, a few small crystals of that mineral stick out of it, the same ones for every player and after a reload. The pick breaks one up like a small ore node, and a crystal mined away stays gone, in the save and in multiplayer. Digging the wall away takes its crystals with it.
- Mining has weight. A rock, an ore node or the ground cracks before it breaks: dark cracks grow on the spot you strike in three stages, more blows for harder stone and fewer for a better pick, and they heal after three seconds without a blow. The blow that breaks throws up to eight chunks of stone, ore or soil that tumble, bounce and settle in the hole, then go after twenty seconds.
- Each blow on stone freezes the swing for a moment, longer the harder the stone, and kicks the camera, harder when it breaks. The Hitstop and Screen shake settings scale both, to nothing when off. Soil thuds, stone rings short and crystals such as quartz and corundum ring high. Corundum, moissanite and lonsdaleite throw sparks off the pick, fewer and dimmer with Flashes reduced. Reduce motion throws half the chunks.
- First finds. The first time in a world that you dig out or pick up a mineral that takes a pickaxe to break, a toast names it: "First copper". The world file remembers which were told, in the recipe book of the pack, and an older world loads unchanged: what it already holds is noted without a word.
- Edges go dull. Every blow that lands on an animal counts on the edge or the point of the weapon, and a thrown javelin counts too. Once it has taken the blows of its life the edge is dull: every blow glances, at a quarter of its harm, with the sound and the sparks of a blade too soft for what it struck. A toast says "Edge dull" with "Dress it at a workbench". The life follows the toughness of the head mineral: obsidian 8 blows, flint 11, basalt 64, copper about 4,100, corundum about 8,300, and siderite and lonsdaleite never wear out in practice. So basalt cuts everything and dulls soon, copper lasts and glances off shell and bone, siderite lasts and glances off bone only, and corundum does both. Mauls, hammers and clubs have no edge and never dull. Digging wears no tool.
- Dress an edge. On the Pack tab at a workshop or a workbench, Dress (D) knaps or hones the edge of the chosen tool again for one unit of the mineral of its head, and its life starts again. Away from a station it says where to go: there is no way to dress an edge in the field, so carry a spare or walk back.
- The craft panel shows what you get. Under the ore choice, the recipe of a hand weapon or a pickaxe shows the reach, mass, edge and swing of the result, with the bars the pack draws for a made one, and an armour recipe shows "Defense N%" and its shield. An edged weapon adds "Edge life: N blows", and the details of a made tool say the same. They are read for the ore chosen, under a "Result with copper" heading, so taking the next ore changes them.
- Seven achievements for variety on the Fly branch: Dune walker, Cold feet, Bare rock and Hot ground for a walk on a desert, an ice, a barren and a lava world, Far shore for an ocean or island world that is not home, Cloud skimmer for flying the ship through the air of a gas giant, and Far galaxy for flying into another galaxy. A world you walked on before this version counts when its save loads.
- Stones on the card of a world. The card of a planet or a moon whose system you have visited has a Stones row: the stones its ground holds that the home planet lacks, as in "new: ice, cobaltite +4", or the stones it holds when home has them all. The whole list closes the card under a Stones heading, split into "Not at home" and "At home too". A gas giant has no ground and no row.
- A kill is confirmed. When an animal you wounded dies, at your blow or later of its bleeding, a toast says "Brought down" with the name of its species. Animals that other animals kill are not told, and a boss keeps its own toast.
- A harvest says what it gave. Cutting a part from a carcass shows a toast such as "Hide +0.8 kg" with the grade of the tissue under it, and cuts of the same tissue count up in one toast. When the pack cannot take a cut, the rest is laid on the ground at your feet as a heap and a "Pack full" toast says so. Before, the cut entered the pack without a word and what did not fit was destroyed.
- A tree falls. The blow that fells a tree adds a heavy crack of wood, lower and longer for a tall tree and heard from 30 m, and a toast says "Tree down" beside the "Log +4.4 kg" of the wood. Nothing is said when the pack took none.
- Small confirmations by ear. The pack ticks softly when it gains something while you play (a pick-up, a heap the magnet draws in, a cut), at most once every 0.1 s. Putting down a workbench, a chest or a torch plays the confirm sound. Pulling the trigger on an empty gun gives a dry click, and the shot of the last round does not. The energy shield cracks when a blow takes its last charge.

### Changed

- Ore veins run through the whole planet as bands about a metre wide. A vein seen in a cave wall goes on into the rock around it, and digging follows the same bands: the top 0.6 m is soil, below it the local stone, and a vein yields its mineral only where you dig into it. Before, every swing rolled a random mineral. The veins of each cave are drawn in new places.
- The ores of the pickaxe ladder are easier to find. On the home world about one vein in three open at 0.7 m is copper, where it was one in five, and about one in five or six at 2 m, where it was one in ten. About one vein in eighteen at 2 m is siderite and one in twenty-eight at 3.5 m is corundum, where they were one in forty and one in sixty. A vein holds one mineral for about 18 m, so the tunnel that finds the next pickaxe is a few hundred metres long, not close to a kilometre.
- Lonsdaleite needs the moissanite pickaxe. A corundum pickaxe no longer breaks it anywhere, in the ground, in a crystal or in a cave: the HUD says "Too hard! Needs a tier 5 pickaxe (moissanite or lonsdaleite)". Its veins start 9 m down, where they started at 7.5 m, under the 8.5 m a corundum pickaxe digs to. Moissanite still breaks under a corundum pickaxe. An ice world has lonsdaleite and no moissanite, so its lonsdaleite needs a moissanite pickaxe made on a lava, desert or barren world. The summaries of the two pickaxes say so.
- A piece broken off a rock or an ore node is laid on the ground as a heap of its stone beside the break, and you take it by walking over it. With a full pack the heap waits for you. The pick winds up longer and strikes shorter.
- A crystal in a dug wall and a mineral node of a cave give 5 kg of ore, about twenty pieces, and are gone. They gave up to 20 kg, most of a pack from one find. Rocks on the surface still give up to 20 kg. A node already mined in an older world keeps the size it had.
- A robot in a pit can always dig its way up. The 1.2 m depth limit of bare hands stops a dig that goes down, and no longer one that goes up: a dig by hand whose whole hole lies at or above your feet is made whatever the depth, so a robot at the bottom of a shaft with no pick cuts steps into the wall and climbs out. That is a blow on the wall from about knee height up. A stone too hard for bare hands is still refused, and every tool keeps its depth limit whichever way it digs.
- The ground of the base cannot be dug. A dig on the base or within 6 m of its edge glances off and the HUD says "The ground of the base stays whole. Dig further out.": bare hands, a pick, block and level digs alike. Ground dug there in an older world stays as it is.
- A cave cannot be dug into. A blow on its wall, its floor or the stones of its mouth, on the ground within 7 m of the hole of its mouth, or on ground less than 1.75 m from its rock, glances off and the HUD says "The rock of a cave stays whole here. Dig further out." Before, a pick aimed at a cave wall did nothing and said nothing, a shaft dug down onto a cave ended on a roof that could not be seen, and a hole dug beside the stones of a mouth left them hanging. Beside a mouth, up to about 25 m out, the ground takes craters only: a dig deeper than 1.5 m, a block dig or a level dig there is refused with its reason, since the dug ground would have closed the mouth.
- The journey step for copper says to dig pits and follow a coloured band to copper. It used to say copper lies 0.6 m down, as if under every spot.
- The hint under a missing ore says "In veins from 0.6 m down: dig to a coloured band the prompt names", and the tracked recipe on the HUD "in veins from 0.6 m down". They said "Dig 0.6 m down here", as if the ore lay under every spot at that depth.
- The map screen is new. It is one flat map, always seen from above with north up, with the list of what it shows on its left and one detail panel on its right. The 3D view of the system and its free camera are gone: nothing turns, the map only pans and zooms, and the wheel never changes the level.
- The map has four levels, each a tab with its key: 1 the surface of a world, 2 its system, 3 the stars of its galaxy, 4 the galaxies. The tabs name the place they show, so they are also the path. Left and right arrows walk them. Backspace, the Back button, and a right click on a chart go back; Esc goes back out of a place you opened, then closes the map.
- A system is drawn as a diagram, not to scale: the star in the middle in the colour of its light, each planet on its own ring at its true bearing, its moons in a row under it, and "(You)" and "(Course)" after the names they belong to. Each world is a disc in the colour of its class, sized in steps by its radius, and the list shows the same disc. The orbits are unbroken rings, the one of the selected world brighter, the selected world names its class, and the course is a dotted line from where you are. A moon in the list says what it is in place of the distance of its planet.
- The stars and the galaxies are drawn around the ship with rings that say their distance, written at the lowest point of each ring clear of the names. Each star has the colour of its light, and only the twelve nearest places are named: the list has them all. The lists write light-years as "ly", so a star keeps its name, and a name too long for its row ends in an ellipsis. The selected disc keeps its colour inside a thin white ring.
- The detail panel is one large panel in the body text size, opaque enough to read over any view. Its title is the name of the selected thing. A world opens on what decides whether to go there, each on one row with what it means after its value: life ("23 %  Unlikely" before a landing, "ancient  Alive" after one), gravity ("2.5 m/s2  Huge jumps"), air ("0 bar  Boots only"), temperature and its stones ("basalt, flint +10"). Its size and water, its day and year, its sky and the whole list of its stones follow and scroll, and a day over 48 hours reads in days ("42.4 days"). The home planet gives plain values, with no comparison to itself. A world that is not charted lists the same facts, each reading "Unknown", and a closing line says how to chart it.
- The actions of the map are buttons that show their keys: Enter opens the selected place, G goes there or stops the route, H flies home, P drops a pin in the middle of a surface map and a right click drops one where you click, and for a pin R renames it and Delete removes it. Enter used to press Go. One thing is selected at a time, and the list and the map light the same thing under the pointer. On a surface map you and the ship share one name, "You, at the ship", while you stand together.
- On the map the arrows up and down always move the selection. They used to pan the map while the pointer was over it. One line under the map shows the six keys used most, and a quiet line under it names the keys that move the map, "Pan WASD  Zoom wheel or + -  Whole 0". The detail panel says "More below: Page Up, Page Down" while its facts do not all fit.
- The condition of a tool is the condition of its edge: the Condition line and the meter of the pack, the "N% left" of the tooltip and the wear bar of the hotbar. A dull tool reads "Edge dull, dress it at a workbench" and its bar reads empty. A blunt weapon shows no condition. The wear bar of an unworn tool is hidden, so it is never taken for the mark of the held slot.
- The quests go on past orbit: 27 steps where there were 18. After the first orbit they ask you to open the map, set a course from the ship, land and walk on another planet or a moon, and fly home; then to make armour, a chest, a backpack, a firearm and the siderite pickaxe. A step already met is passed over and X still skips one. The journey has one more achievement, Off-world, for a walk on any world that is not home. The toast of the last step says "Quests done. The Achievements of your journey have more."
- The largest animal of a planet can be killed in a fight of minutes. Its health grows with the square root of its mass: 29.5, 49.2 and 67.8 kJ at 18, 50 and 95 tonnes, where it had 116, 251 and 406 kJ. A rifle that lands every copper round takes about 2, 3 and 4 minutes, where it took 7, 16 and 25. Poison and fire drain a share of that health, so a slot of fire rounds burns a quarter to two fifths of it. Every other animal is unchanged.
- The largest animal of a planet leaves three units of each of its five rare minerals, where it left one: enough wolframite, corundum, osmium, moissanite and lonsdaleite for one tool of each. The toast of the kill reads "Slain" with the name of the animal and plays the sound of good news; it used to play the sound of a refusal.
- A destroyed robot keeps its gear. The cache where it fell now holds the firearms, the armour (worn pieces included) and the backpack with the tools and stacks, and gives them back when you walk to it: worn armour is worn again and the backpack is back on. Before, guns, armour and the backpack were gone for good. On waking a toast says "Your robot was destroyed" and that the gear waits where it fell; the cache is marked "Your gear" on the compass, the minimap, the map and over the world, like a thrown spear. What the pack has no slot for stays in the cache, and a toast says so. A robot that carried nothing leaves no cache. A cache left in an older world gives back all its tools.
- A ship left hanging in the air is boarded with the right mouse button only while that button has nothing else to do: no gun in hand, no drawn tool, and no chest, torch or workbench to place. A tool slung on your back leaves it free. Before, the right button boarded that ship from any distance, so it never aimed a gun, placed a chest or struck.
- A field patch (U) is a decision in a fight. A plate patch takes four units of hard stone or bone, 1 kg, where it took one unit. A joint takes one unit of hide or resin. With too little in the pack the toast says what a patch takes. A patch sets for 3 seconds before the next one goes on: pressed sooner, a toast says "Patch setting". A patch still gives back 25 percent, up to 80.
- Bone has a recipe. Piercing bullets and piercing arrows take a bone as their tip, beside horn, antler and shell.
- The Charge Beam shows on the recipe list as a goal once you know the copper pickaxe. It is the one recipe the home planet cannot make: its row says "Learn it: carry cryolite", and the hint of the cryolite says it is not on this world and lies under ice worlds. Before, the recipe stayed hidden until you carried cryolite, so nothing said it existed.
- A recipe learnt is told as good news: its toast has the soft sound of something you worked for. Before it was silent.
- A hard landing toasts "Hard landing" and no longer adds "Ship frame at N%": nothing in the game reads that number or repairs it.
- The base is lit at night. A lamp under the door strip lights the porch, which was the darkest place of the base, the strip is warm white, the window glass lets the warm rooms show through, and the beacon still shows between its flashes. The post heads and pad corners no longer burn out to white.
- The boot screen can no longer be skipped. No key or click lifts it: the world shows once every shader has been drawn and the ground around you has loaded. It used to lift after 20 seconds whatever was missing; that hard end is now 120 seconds, the same as the loading screen before it.

### Fixed

- Renaming a world of 0.17 in the menu before playing it in 0.18 no longer loses its craters, and a duplicated world takes its dug ground and tunnels with it.
- Tools carried over from 0.17 load with a fresh edge. 0.17 counted the blows on their edge without dulling it, so they would have loaded dull.
- Caves are no longer black inside by day. A cave used to have three weak lights whatever its length, so its tunnel was a dark gap and its walls barely showed. It now has a light about every 15 m of its tunnel and one in each alcove, each sized to the width of the cave around it, so a narrow tunnel and a wide chamber show their walls alike.
- Cave walls are flat-shaded like the ground and the dug walls, so the light of the cave shows each facet of the rock. They were smooth-shaded and read as blurred patches.
- Crystals and ore in caves and in dug walls show their facets. A crystal glowed so strongly that it was one flat colour with no light or shade on it, and every ore lump was the same flat grey. Each face now catches the light of the cave and the lamp, and a crystal glows face by face, brighter on one side and darker towards the wall. Ore lumps show the colour of their mineral. The glowing spires, vines and caps of a cave keep their facets the same way.
- No cave is a hole with a roof too low to stand under. Where the ground ahead of a mouth is too thin for a tunnel of three rings, there is no cave. A few caves of a world are gone, and none of them could be walked.
- The dodge roll tucks. The body blended into its roll so slowly that it spun upright like a stretched plank and popped back to its stance; it now tucks in about a quarter of a second, turns, opens and stands up again as quickly.
- A reload seats the new load. The free hand lifts it and shoves it home under the gun, the hands meeting there. A bow is not shoved.
- The chest screen sets the hotbar apart from the pack and numbers its slots. In every grid the number key of a hotbar slot is drawn over the item picture instead of under it, and a chosen cell is told by its fill alone.
- Everything that stands on the ground stands on the floor of a dug hole, not on the ground before it was dug. The camera no longer slips under the floor of a pit. Animals walk down into a pit and lie in it when they die. A javelin lands on the floor of a hole, and a robot that wakes over a hole wakes on its floor.
- A thing on the ground rests on the ground that is dug under it. A heap spilled beside a fresh pit lies in the pit, and a tool or a heap lying where a crater or a tunnel is dug ends on its floor: both used to hang in the air over the hole. A thing ground was filled over comes up onto the fill. What lies on undug ground, on a rock or in a cave does not move. In multiplayer every player sees it on the same floor.
- A blow on dug ground is judged by the stone it strikes. The cracks, the sound, the debris, the refusal of a pick too soft and the heap that falls all read one stone at one depth, the one under the crosshair: a vein you see in a wall is the vein you break. Deep in a tunnel the ground used to crack as soil in two blows and could give another stone than the one that rang.
- The dig prompt says how deep the face you aim at lies, in a tunnel as in a crater: it used to stop at the depth of the crater above, about 1.5 m. Aimed at a vein laid bare it names it, as in "Dig ground, 1.2 m down: copper vein", so one band can be told from another of a like colour.
- A crater dug by one player has the same place for every player: its direction is rounded to what the network carries before it is pressed. A host no longer digs each of its own craters twice when it opens its world to LAN, and a player who joins keeps the craters the server sent while the world loads.
- Two quest steps said the wrong thing. Step 2 asked you to hold your spear: the tool of the kit is a javelin. Step 7 asked for "a tool" and named none: it now asks for an axe.

### Known issues

- Digging together was not tested with two real clients: tunnels, block and level cuts and crystals may not match between two players.
- The band a vein shows on the floor of a shallow pit was not seen on screen.
- Another player's dodge roll still shows the old animation.
- The loot of the largest animal drops once for each player who sees it die.
- A guest who rejoins a server loses the cache their destroyed robot left.
- The map has no gamepad support.
- When the server refuses a cut, the player who made it keeps the hole until they rejoin; nobody else sees it.
- `abstractions-server import` brings no dug ground or tunnels from a world saved by 0.18.
- A player who finished the 18 steps of 0.17 picks the journey up again at step 19, "Open the map".
- Multiplayer needs both players and the server on 0.18 (protocol 11). Worlds load unchanged.

## [0.17.0] - 2026-12-04

### Added

- A ship left in the air can be boarded from the ground. On foot, with the ship hanging over the planet the robot walks on and nothing else under the crosshair, the right mouse button seats the robot from any distance, so a ship that stayed up after a lost connection is no longer out of reach.

### Changed

- Every tool, weapon, gun and material has a new model, and it is the same one in the hand, on the ground and in the pack. A sword has a fullered blade, a guard, a wrapped grip and a pommel; an axe has a curved bit on a shaped haft; a spear has a leaf blade in a bound socket; the pickaxe has a curved double point. The seven guns are rebuilt with round barrels, shaped stocks, locks, trigger guards, sights and magazines, of about a thousand triangles each where they had about twenty boxes. The head of a tool takes the colour and shine of its stone: copper is copper, obsidian is black glass.
- Minerals show as what they are: quartz, amethyst, beryl and their kin stand as crystals on a bed of rock, pyrite and galena grow in cubes, native metals are nuggets, obsidian, flint and ice are flakes, malachite swells in grapes, jade is a pebble. Logs, planks, sticks, charcoal, hides, bones, antlers, horns, shells, glands, powder pouches, cartridges, the chest and the torch are redrawn the same way.
- Things on the ground are their real models. A dropped gun lies on its side as the gun it is, and a heap of ore is a piece of that ore, where both were plain cubes.
- Pack icons are drawn finer, with smooth edges, and metal and crystal catch the light. The icon of a tool shows the stone of its head.
- Tools and weapons are fixed types now, as in Monster Hunter. The Craft tab no longer asks what a tool should do (cut, pierce, crush or throw) and no longer proposes builds from the pack with a reason for each. Every tool is a recipe of the catalogue: the stone pickaxes by hand under Basics, and at a workbench the knife, sword, greatsword, glaive, axe, spear, javelin, hammer, maul and club under Weapons, each with the stone you choose as its head. The Tools category, its Make, head, shaft and treat keys and its tool cards are gone. Tools made the old way still load and work.
- The robot wakes with a javelin and a knife of the catalogue, their heads of the first common stone of the planet. The dev starter key F8 gives a basalt javelin, then a basalt club.
- The bow is a recurve bow with an arrow on its string. Holding the trigger bends the limbs and pulls the string and the arrow back; the arrow is gone from the string when none is loaded.
- A rocket or an explosive round bursts in a fireball: a white flash, rolling flame, sparks thrown far and dark smoke that lingers, with a flash of light on the ground around it and a shake of the camera that fades with distance.
- Bullet impacts throw more and larger sparks, chips, dirt and splinters, and raise more dust, so a hit reads from a distance.
- The dodge is a roll over the shoulder along the dash, forward, back or to a side, and kicks up dust where it starts.
- Animals wind up and strike with more of their body: a deeper crouch and shift of weight, the neck drawn further back before a bite, a higher paw before a swipe, a wider cock of the tail, and more follow-through past the blow.
- The tail of an animal takes part in every attack: it lifts as the animal winds up a bite, a lunge, a charge or a trample and whips down as the blow goes out, and it swings away from the paw of a swipe.
- Fights with animals move more: an animal comes back in sooner after its attack, circles faster and turns about more often, feints more often, and gives up a turn it does not use sooner.
- Beside the hotbar, a held gun shows the kind of round it loads and how many the pack still holds, "Fire bullets: 34 spare", over the key that changes the kind.

### Fixed

- The chest screen shows every slot in a low window: the chest is on the left and the pack with its hotbar on the right, where they were stacked and the last rows of the pack were cut off.
- With a gun in the hands the robot turns with the view, so it faces the crosshair while it aims.
- In first person each gun is held so that the eye looks down its own sights when aiming, and the rifle and the bow no longer fill the middle of the view.
- The light of the robot's eyes no longer makes a bright spot on a wall the robot stands against.

## [0.16.0] - 2026-12-04

### Added

- Two players in one ship share one course. When the pilot or the passenger sets a course on the map or the computer, the other gets it as their own course, on the compass, over the world, on the map and on the line at the bottom of the screen, and a toast says who set it: "Ada set the course to Kepler". A passenger who boards takes the course the ship already has. Only the pilot can press Go.

### Changed

- Multiplayer protocol 10: a game with the shared course cannot play with a 0.15 game or server. Worlds load unchanged.
- The right mouse button is the one use button, as in Minecraft. F no longer opens doors, chests, the workshop or a workbench, takes things, cuts carcasses, pulls spears or boards the ship, and the controls no longer list an interact key. The pilot of a landed ship leaves it with the right mouse button too. The line at the bottom of the screen and the computer say "Right click" where they said F. A settings file that still binds F to interact loads as before and ignores it.

### Fixed

- The keys of the 3D map view fit their four lines under the side panel again: the panel is 16 pixels wider.
- A drop of blood that lands on the floor of the house leaves its stain on that floor, not on the ground under the house.
- Resting the pointer on a slot of a chest names its item, as the slots of the pack already did: "Wood plank x40" and its mass, a tool with its wear, a gun with its rounds, an armour piece with its defense. Item names in these tooltips start with a capital. The backpack slot names the backpack worn and the slots it adds. No tooltip shows while an item follows the pointer.
- Dirt, stone chips, dust and sparks thrown by digging fall back into the hole and settle on its floor, instead of hanging in the air at the height of the ground before it was dug. Shots and blows that hit the floor of a hole do the same.
- The name of a friend stays over its head while it sits in a ship or stands on a moving hull. It was placed at the newest record of the player, which runs ahead of the robot drawn a little in the past, so in flight it floated ahead of the ship and jumped between records.
- Both companions stay in the ship when two players fly together. The companion of the friend rides in the cockpit beside its seat, at the cockpit size of yours, instead of trailing behind the ship or vanishing, and leaves the ship when its robot stands up.
- The first left click after you come back to the game window no longer does nothing. Every click that grabbed the mouse was thrown away, also after switching windows from the keyboard or after a notification took the focus, so the first try at breaking, digging or chopping failed. Now only the click that brings the window forward is thrown away. A right click into the game grabs the mouse too, so using a door no longer leaves the view stuck until a left click.

## [0.15.2] - 2026-12-04

### Fixed

- A robot with a hurt leg no longer walks as if tilted. The limp bent the hurt leg after its foot was planted, so the boot sank up to 8 cm into the ground and the other one stood on it. The hurt leg still strides shorter, and both boots now stay on the ground. Other players limp the same way.

## [0.15.1] - 2026-12-04

### Fixed

- Flying the ship more than about 100 m over land no longer drops the frame rate and then crashes the game. Every cave near the ship was built, put in the world and taken out again on every scan, with its animals, and an animal could be given to a cave already gone, which crashed the game. Caves now load only within 160 m of you in a straight line and leave past 190 m, so a ship high above loads none.
- The boulders round a cave mouth and the feet of a stone arch stand on the slope instead of hanging over it, and the stones of an arch overlap into one span instead of floating apart.
- Ore lumps and crystals on the floor and walls of a cave stand flush on the rock instead of leaning out with an edge in the air.
- Flying low over a lake or the sea with animals near the shore costs less: whether a hill hides each reflection is checked over four frames instead of every frame.

## [0.15.0] - 2026-12-03

### Added

- Guns fire with a flash of flame at the muzzle for three frames, smoke, and a small kick of the camera, harder for a harder gun. The rifle and the carbine throw a brass casing out to the right at each round; it bounces, settles and lies on the ground for a few seconds.
- Bullets, pellets, bolts and arrows show where they hit. Rock and ore throw sparks, stone chips and a puff of dust; earth, sand and snow a spray of dirt in the colour of the ground; trees splinters; water a splash; an animal a spurt of its blood; the ship, the base and other robots sparks. Explosive, fire, poison, shock and sleep rounds keep their coloured flecks over it. The shots of other players show it too.
- Recipes are learnt by carrying their key material: the Workshop starts with the hand recipes and what your kit makes, and the first copper you pick up teaches the copper pickaxe, the chest and more, each told by a toast. The next pickaxe is always listed as a goal, "Learn it: carry copper", and the list ends on how many recipes are left to learn.
- The hint under a missing ingredient is written for the planet you stand on: "Dig 0.6 m down here: aim at the ground and hold the left mouse button", "Break it off the rocks here", or "Not on this world" with where it lies. An ingredient that is itself made has a "Go to" button, key G, that opens its recipe in place of "Make it in the Basics tab".
- Track a recipe with F in the Workshop. Its name and ingredients stay on the HUD under the quest step while you walk or swim, with a check on each one you hold and where to find the first missing one on this planet. Making it stops the tracking.
- The journey has a Mine branch: Stone pick, Copper, Copper pick, Iron pick, Corundum pick and Diamond hard, each saying how deep its pick digs. The quests of the first hour go on after the first tool: make a stone pickaxe, dig copper 0.6 m down, make a copper pickaxe.
- The Workshop list opens on what you can make, then on what is one find away ("Almost: needs 1 copper"), then the rest.
- The first time you make a recipe, a bright toast names it and says what it is for: "First Copper pickaxe", "Tier 2. Breaks siderite, the meteoric iron buried 2 m down, and digs to 4.5 m." Its picture at the top of the recipe panel turns once around.
- Drag the robot on the Pack tab to turn it and see it from another side. It turns about its height only; let go, it spins on for a moment and eases back into its slow turn from where you left it. The hint sits under the robot.

### Changed

- Multiplayer protocol 9: a 0.15 game cannot play with a 0.14 game or server, because an attack now carries its hold and feint. Worlds saved by 0.14 load unchanged.
- The house of the home base is a shelter. No animal notices a robot inside it, starts an attack on it, or hurts it with a blow, a stomp or quake wave, a slam or a glob of spit, open door or not. A hunter that chased you in stops at the porch and walks off within a few seconds. Herds walk round the base instead of across it, no animal walks onto the ramp, the porch or into the house, and animals near you feel low crates and props as well as tall ones, so they go round them instead of pushing against them.
- The house of the home base sounds like a room. Inside, your steps, the door, the station and your tools ring off its walls for about half a second, and the storm, the wind, the animals and the shots outside come through its walls dull and about 15 dB quieter. Open the door and the outside comes back in, most of all from in front of the doorway. Walking in and out fades the sound over a third of a second, with no click.
- Blood, sparks, chips and dust thrown at the house of the home base stop at its walls, roof and floor instead of passing through them, and dust raised outside never shows inside. What is thrown inside lands on its floor, not on the ground under it.
- Particles share three looks. Dust, smoke, steam and spray mist are soft round puffs lit by the scene that swell and thin out; flames, muzzle fire and the plasma of an entry glow and cool from white-yellow through orange to a dim red; sparks and embers are thin glowing streaks stretched along their flight that fall and skip off the ground; drops are glossy streaks; chips of rock and wood are four irregular shapes that tumble and rest. No particle is a square, a ball or a cone any more: the boot sparks and dust, the robot's footstep dust, snow, pollen, sea spray, the sparks of a blow and the spit drops of a boss included.
- A ship entering the air leaves a glowing wake behind its glowing nose: a trail that tapers and cools to red, puffs of hot gas and embers peeling off the heat shield. Nothing detaches from the ship as a card any more.
- A ship skimming the sea throws a rooster tail of glossy drops stretched along their flight under a white mist, over its foam wake.
- The pack screen has three tabs: Pack, Craft and Recipes, and Tab moves through them. Craft lists only what you can make where you stand: away from a station it says "by hand" beside its name and shows the hand recipes (planks, sticks, charcoal, torches, the workbench, stone and bone tools); at a workbench, or the workshop of the home base, it names the station and shows everything. Recipes is a guide that makes nothing: every recipe you know and the next ones to learn, each saying where it is made ("By hand", "Workbench") and what it needs, with Track (F). A "Go to" link to a recipe that needs a workbench opens it in the guide. The Workshop tab is gone from the pack screen.
- Big animals sound big. Each species has a calm voice and an angry one: at rest a large hunter huffs and rumbles, and when it threatens, chases or attacks it roars in three layers, a low body with a deeper sub, the grit of a growl, and a high, rough scream over them. A big animal draws a breath before it roars and blows it out after, and a hunter that threatens sounds bigger than it is. Bosses sound bigger than their size. Big browsers and big swimmers bellow and moan instead of hooting or whistling, big fliers screech, and small grazers stay soft.
- Forests read as individual trees. Each species grows five tree shapes at each age instead of three, and every tree has its own shade, a little lighter or darker, warmer or cooler, with its crown bent a few degrees its own way. Broadleaf crowns grow their twigs by space colonisation, so they fill their volume unevenly, as real crowns do, and no two branch alike. Each species has its own bark, from near black and red brown to beech grey and birch silver, and old trees are greyer. Leaves deep in a crown are darker and cooler than those outside. In autumn the top and sunny side of a crown turns red first, while the shaded leaves stay gold.
- Every key the interface names is a keycap: a small light rounded box with the key in dark letters, dark with white letters on a white button. Legends, buttons, the prompt over the hotbar, the quest steps, the map and the computer, the settings reference and the pause page show "Press [J] to open your journey" with J in its box instead of a plain word, so a key never reads as part of the sentence. "K or Esc" and "Up Down" are two keycaps each, the mouse is named in one ("Right click", "Wheel"), and a rebound key shows its new key at once.
- Animals have one continuous skin. The trunk, neck, tail and legs of an animal 0.3 m long or more are grown as a single smooth hide that bends at the knees, elbows, neck and tail roots instead of showing a seam where two pieces meet. Eyes, horns, jaws, plates, wings and fins stay their own pieces on top. Far animals keep the smooth skin with fewer triangles, their head in it, instead of faceted pieces. Shoulders, haunches, thighs and belly show under the skin, and each covering keeps its own gloss: matt fur, shining scales, bare skin. Gun, melee and aim hits land on the same parts as before.
- Animals are painted by body region instead of part by part. Every animal has a darker back and a paler belly, a pale throat and chin, and darker or paler feet, face and tail tip that grow strong on cold worlds. Venomous and spiny animals carry warning red, yellow, black or white on their horn tips, spines and crest, and the most dangerous of them show a dark belly. Each species wears one pattern (stripes, bands, spots, rosettes, saddles or blotches) that runs on over the joints instead of starting again on every leg. Fighters carry pale scars that grow with age, most on the largest animal of a planet. Far animals keep the same coat and no longer look faceted.
- Each animal covering reads by its gloss: fur is matt, scales shine under a thin clear coat, shells and carapaces under a thick one, bare skin is satin, and bare wings and fins let the light through.
- The controls on foot follow Minecraft. Hold the left mouse button on a rock, an ore vein, a crystal, a tree or the ground to break, chop or dig, blow after blow, with bare hands, a pickaxe or a hammer, or an axe on a tree; with a weapon drawn the left button still swings, and with a gun it fires. Held on a placed chest, torch or workbench it breaks it and gives it back. H no longer breaks anything. The right mouse button uses what you aim at (all that F does, and F still does it), else places the chest, torch or workbench in hand, else guards or aims a gun, decided at the press. With a spear in hand, hold the right button to draw it back and let go to throw it: T no longer throws, and a spear has no guard. Things on the ground fly into the pack when you walk within about 1.2 m of them, thrown spears too; a pack without the room or the strength for one leaves it where it lies and says why once. E opens the pack (it was I), Q drops the held item and Ctrl Q the whole stack (in the pack screen too, where it was X and Shift X), the mouse wheel steps through the hotbar on foot, and F5 switches first and third person beside V. A dropped thing lands about 1.5 m ahead and no one can take it for two seconds, the server keeping that rule for everyone. With the wings spread Q and E turn the wingsuit as before. An older settings file moves the pack from I to E when E is free and puts the drop on X when it binds Q on the ground; keys you chose stay.
- Aiming at dug ground, the prompt says how deep the hole is: "Dig ground, 0.4 m down". A pick at its depth limit now says so, "This pick digs to 2.5 m. A copper pickaxe digs to 4.5 m.", instead of calling the stone too hard.

- Every vertebrate animal is built on two real donor animals and carries one feature you know it by: a horn set, a crest on the head, a club or a row of spines on the tail, a mane along the neck, or armour plates over the shoulders. Cold worlds grow manes, chargers horns, ambushers a crest they can raise, armoured builds their plates. The feature grows with how dangerous the animal is: modest on small grazers, 1.5 times larger on the biggest hunters and on every boss. Plates never cross a joint.
- Animals fight with the moves their bodies are built for. A heavy grazer lifts its torso and slams it down beside you, or rears and drops its forefeet one after the other. A long-tailed animal spins a full turn, its tail sweeping round. A light hunter leaps onto you, a horned animal tosses you upward, a low or many-legged body rushes in fast and straight, and a flyer dives on you. Each move times itself from the size of the body and the gravity of the planet, so big animals and light worlds give slower, longer moves. Animals refuse a move the ground does not allow: no charge or rush off a cliff or into a rock, no leap onto a high ledge or under a low cave roof, no spin beside a trunk. A slam or a rear strikes only what stands on the ground it shakes: step up onto a ledge or jump and it passes under you.
- The largest animal of a planet has three new attacks. It roars with its jaw wide and staggers you in a cone ahead of it, unless a rock, a trunk or a cave wall stands between you. A heavy one rears higher than for a stomp and drops both forefeet in a quake: two rings of dust run out, the second faster than the first. It also pounces on where you are going, as far as its legs throw it.
- An attack can pause at the top of its wind-up before it strikes, and an animal can feint: it winds up, throws a short way and pulls back without a blow.

### Changed

- Animals fight with a mind of their own. Each picks the move that fits where you stand and what you do: a tail swept or a spin when you stand behind it, a quick bite while you wind up a heavy blow, a wide move when you roll a lot, and no move it cannot land, so it turns to face you instead. It does not repeat the same move. A standing animal pivots on its planted feet to keep facing you through its wind-up: a quick bite follows you until late, a slam or a run commits early, so a well-timed sidestep beats the big blows. The "Combat" setting sets how they think. Relaxed fights as before. Normal adds delayed blows that hold at the peak of the wind-up, more often once you dodge early twice, but never two in a row, and lets one animal attack beside the boss's spit. Hard adds feints, two animals in melee at once, and rage: an animal that loses a third of its health or is staggered twice grows enraged for 20 s, waits less and makes the boss's wounded combos, then tires for 10 s, slower and easier to punish. Waiting animals no longer circle over a ledge or out of their cave, a closer animal facing you takes the turn of one still running in, and no run starts across a drop or into a rock. The largest animal gains combos with its roar, its quake, its pounce and a spin into a charge.
- Animal attacks read as weight. Before a blow the body first moves a little the other way, then winds up; a delayed attack holds at its peak with a tremble; the strike speeds up into contact, swings a little past it and springs back, and the neck and the tail trail the body and whip after it. New moves have their own gestures: a slam rears and falls flat, a rear stands up and brings the forefeet down one after the other, a spin turns the whole body once with its feet stepping, a leap crouches, arcs and lands on bending legs, a toss flings the head up, a rush runs low and a dive folds the wings. No part of an attacking animal sinks into the ground or rises through a cave roof, on slopes and ledges too.
- Animals come in many more body shapes: long low lizards, crocodiles and weasels, heavy boxy or humped rhinos, boars and bears, shelled tortoises and armadillos, tall deer on long legs, big eight-legged striders and segmented crawlers. Torsos are no longer always a ball: some are long barrels, boxes, teardrops or humped. Long necks are rare: only the titan browser and some browsers reach up on one, and the six-legged stalker, the sail-backed behemoth and the two-legged runners carry shorter necks. An animal too heavy for its soft or shelled body is rebuilt on a skeleton in a shape of its kind instead of always a long-necked quadruped.
- The Workshop recipes fit the window: the categories and the recipe list sit in a glass shelf whose list alone scrolls, and the chosen recipe sits in a glass panel beside it, its name at the top and its Make buttons with their keys always at the bottom. Long lines wrap inside their column, the arrows keep the chosen recipe in view, and only a long list of requirements scrolls inside the panel.
- Melee blows are quicker: light swings cut about 0.1 s after the click and the next blow of the string can start as soon as the cut ends. Axes, hammers and greatswords swing faster than before, heavy weapons still a little slower than blades.
- A heavy blow now needs the button held for 0.2 s. A quick click always gives a light blow; while you hold, the weapon waits drawn back, then winds up heavy.
- A click while the weapon kicks back off a hit is kept and chains the next blow instead of being lost.
- The journey screen (`P`) is laid out like the Workshop instead of a tree you had to pan and zoom. The current quest step, what to do with its key and how many steps are behind you stay across the top, with Skip step (`X`). On the left, Quests (`Left`) lists the steps of the first hour in order and Achievements (`Right`) lists every achievement grouped by branch with its count; each row says Done, Current step, Next with its count and a meter, or what it needs first. On the right, the chosen entry shows what to do, its goal, how far along it is, why it is locked, what it needs and what it opens, with Current step (`C`) and Hide tracker (`H`) always at the bottom. Up and Down choose, and the chosen row stays in view.
- The Pack tab works like other survival games. A click takes a stack onto the pointer and its slot shows empty; the next click puts it down, merges it into a stack of its kind or swaps it, and you then hold the other item. The right button takes half a stack or puts down one. A click with Shift sends an item straight between the pack and the hotbar, or onto the robot where armour or a backpack fits. Dragging does the same as two clicks. A number key sends the slot under the pointer to that hotbar slot. Escape or a click away from the slots puts the held item back, so nothing is lost. A single click no longer swaps two items.
- The hotbar on the Pack and Workshop tabs is a row of slots under the pack grid, the same rounded glass squares as the grid, each with its number key in the corner and the held slot marked. Empty slots show as empty squares, and resting the pointer on an item shows its name and one detail.
- Picked-up items fill the hotbar first, as in Minecraft: they go onto stacks of the same item, hotbar first and then the pack, then into the first empty hotbar slot, then the first empty pack slot. Crafted items and items taken from a chest go the same way.
- The dust, debris and spit of a fight look real instead of pixel art. A stomp or a slam raises soft, round, lit clouds of dust in the colour of the soil that roll out over the ground and fade into it, with a low fast skirt at the ring, dark cracks that lie on the slope, and chunks of rock that tumble, bounce once, slide down steep ground and settle. In shallow water it throws spray instead. The ring wave of a stomp is a rounded soft swell that follows the ground, and the floor of a cave chamber. A glob of spit is glossy and stretched by its speed, trails a tapering ribbon and sheds drops that fall; it splashes on rocks, trunks and cave walls as well as the ground, throws drops back off what it hit and leaves a wet mark there that dries over several seconds.

### Fixed

- Water no longer mirrors what a hill hides. An animal, a player or the ship behind a rise no longer shows in the lake in front of it: an actor shows in the water only while the light from its foot, its middle or its top reaches the water over the ground. Animals in a cave never show in the water.
- The game no longer holds the mouse while another window is in front. The cursor is locked and hidden only while the game window has the focus and you walk, fly or steer with no screen open. Switching away (Cmd-Tab, a click on another window, Mission Control) frees it at once. Coming back does not grab it: click in the game to take the mouse back, and that click does not strike or fire. Opening any screen or the pause menu frees the cursor, and closing it grabs it again only if the window has the focus. The journey screen no longer fights the game for the cursor every frame, and the mouse turns the view only while the cursor is grabbed.
- The guns look built rather than blocky: stocks, receivers and fore ends have bevelled edges, the long guns slant their wrist into a pistol grip, every gun has a trigger in an open guard, a crowned muzzle and front and rear sights, the rifle a bolt knob and a floor plate, the carbine a curved magazine, a flash hider and a charging handle, the shotgun a top lever and a hinge pin, the flintlock a ramrod.
- Reloading looks like a reload: the robot brings the gun in to the chest with its muzzle up, its free hand takes a fresh load from the belt and seats it under the gun before going back to the fore end. In first person the gun dips and rolls over while it reloads, and each shot rolls it a little as it kicks.
- Long guns point where the robot looks, at the hip and at the aim, instead of off to the left. The robot holds them at the chest and turns its chest behind the gun as a shooter does, and both hands now stay on the gun: the left hand no longer floats below the fore end at the hip. The launcher's front grip moved back to where the hand reaches.
- Rounds land where the crosshair points. They leave the muzzle toward the first thing the view meets (ground, rock, tree, the base or an animal) instead of flying parallel to the view and missing beside it, in first and third person.
- The robot holds its guns the right way round in third person, and other players see it too. The barrel points where the robot aims instead of up or back at the shoulder, the trigger hand closes on the grip, the stock sits behind it against the shoulder, and the other hand holds the fore end. The carbine and the charge beam gained a fore grip for that hand. The bow sits in the left hand, its string toward the right hand.
- Slots no longer flash when you move an item on the Pack tab or in a chest: each move used to rebuild every slot, so the pictures were blank and the hover tint lost for a frame. Now only the slots that changed are drawn again, in place, with their pictures ready in the same frame.
- The pictures in the hotbar no longer vanish while you hold a gun or a bow: holding one told the hotbar to draw itself again every frame, and each new picture was blank for its first frame.
- The load row of the Pack tab reads "Carried 23.0 of 25.0 kg" beside its meter, turns to the warning tone from nine tenths of what you can carry, and says "Too heavy: 26.6 of 25.0 kg" past it.
- The details of a stone, a firearm or an armour piece no longer draw a meter over its label: "Hardness", "Toughness", "Velocity" and "Defense" sit in a label column wide enough for them, with the meter and the value after it, at every interface size.
- Taking a thing from the ground weighs it against what you can carry, alone as online. Online, a take over the limit used to be granted and then dropped again at your feet without a word; now the take is refused with "Too heavy: the chest weighs 2 kg, room for 0.4 kg. Drop something first", and a rest that still does not fit says it lies at your feet.
- Holding the left mouse button on a placed chest, torch or workbench puts it in your pack with everything the chest held, alone and online. It no longer drops it on the ground in front of you. When the pack cannot carry it, the chest stays where it stands and a toast says why with the numbers, such as "Too heavy: 26.6 of 25.0 kg with the chest. Drop something first".
- A jump or a step off an edge on a slope no longer throws you forward: you leave the ground at the speed you walked over it, not at your speed along the slope, which was up to half as fast again on the steepest ground.
- Grass far off no longer goes missing after a respawn, a landing or a fast glide: every band of blades was built twice, and the small far bands waited behind the near ones. The whole field now stands within a second of landing.
### Fixed

- Creatures in caves are real animals: they have a name, you can lock on to them, they block you, they can be hurt, killed and carved, and they enter the field guide. They walk the floor of their chamber, never the hill above it, and glowing species glow in the dark.
- An animal that dies collapses instead of toppling like a statue: its legs buckle at the knees and hips, front and hind at their own moment, the body sinks and rolls onto its side or its belly, the neck and the head sag to the ground and the tail drops. The carcass lies on the ground with its limbs limp, the upper legs resting on the lower ones and no limb through another or through the body, and every player sees it lie the same way.
### Fixed

- The habitat door can be closed from the hall while it is open: aim at the doorway, from inside or outside, open or shut.

### Changed

- The outline of the thing you aim at follows only its outer border, with no lines where its parts meet. It is a brighter, more opaque line with a faint dark edge outside it, so it reads on snow and sky as well as on dark ground.
- The map shows your ship only in the system, the galaxy and the universe it is in. In the 3D view of another system or galaxy, the ship, home, pins and friends from elsewhere were drawn where the perspective put them, on top of the stars and names of the place you were looking at, and the flat chart of another system pinned the ship to its edge.
- Names on the map no longer sit under your ship, your position or other markers. A name steps to the left of its point, above it or under it when a marker or a name already drawn takes its place, and is left out only when no place is free. This holds for the planet and galaxy names of the 3D view and of the flat chart, and for the names of the markers on the map of a planet.
- Zooming the 3D map onto a planet or a moon no longer fills the map with a white square. A body larger than its mark is drawn at its true size in the faint tone of an unexplored planet map, so the view hands over to the planet map without a flash.

## [0.14.0] - 2026-12-03

### Added

- Cave walls and floors are smooth, every tunnel ends in a rounded dome, and tunnels open into rooms by kind: karst rooms with columns, stalactites and stalagmites, lava tubes with a bench, ice caves with icicles, tall crevices and a glowing tide pool in sea caves.
- Ore veins and glowing crystals run through every cave in the planet's own minerals, rarer the deeper you go. Aim at one and press `H` to mine its own ore with the same pick tiers as on the surface.
- Dodge with `C`: a quick step the way you move, or straight back, that no blow touches for its first 0.3 s. It costs stamina and works only on the ground.
- Parry: raise the guard with the right mouse button just before a blow lands and it does no harm, and the animal reels and loses its attack. A guard raised earlier blocks most of a blow from the side it faces.
- Stamina: swings, dodges and blocks spend it, and it comes back after a short rest. Run it out and the robot is winded and slower, and a block breaks and lets the whole blow through.
- Animals have poise: enough blows in a few seconds stagger them and cancel their attack. Heavy animals take more.
- Lock on with the middle mouse button: the view follows the animal nearest the middle of the screen until you flick the mouse away, press the button again or the animal dies.
- Weapons fight in combos: each weapon family has a string of three light blows, a held click gives a heavy blow, a click at a run lunges and a click in the air plunges.
- Animals fight in packs: one attacks while the others circle and feint, and each picks among the moves its body has, including a new snap, a double rake and a grab.
- The largest animal of a planet is a real fight: it strings attacks into combos picked by where you stand, winds up much faster, chases you when you back off, and rests after each combo, which is your opening. Below half its health it waits less and gains longer combos.
- Settings, General, Combat: Relaxed, Normal or Hard. It sets how hard blows land on you, how soon animals stagger, how wide the parry window is and how fast packs and bosses wind up.
- Special rounds, made at the workshop: piercing, explosive, poison, fire, sleep and shock. Each holds one stone that sets how it weighs and strikes (flint, copper, malachite, pyrite, amethyst or quartz), and most take a part of an animal. Piercing rounds go through shell and small animals, explosive rounds burst and hurt everything near (you too), poison drains and slows, fire burns, sleep calms and shock stops an animal for a moment.
- `Y` loads the next kind of round in the pack into the held gun. The line beside the hotbar names the rounds loaded, and tracers, hit marks and sounds follow the kind.
- Poisoned, burning, sleeping and stunned animals show it, and every player in multiplayer sees the same.
- Animals give glands when carved with a pointed tool.
- The HUD shows where a blow came from: an arc at the edge of the screen points at the attacker, the edges redden after a heavy blow and while integrity is low, and a breaking shield cracks white. Settings, Accessibility, Hit indicators: Off, Subtle or Full.
- Settings, Accessibility, Outline: Off, Subtle or Strong. The thing you aim at and can use gets a soft white halo.
- The home base is a habitat you can walk into, with a sliding door that `F` opens and closes by hand, three furnished rooms and a yard with a mast, solar panels, tanks and lamps.
- A repair station in the habitat: stand in its cradle and press `F` to mend every part of the robot, for free.
- Animals cry out when they are hurt and bark or roar as they wind up an attack. Big animals sound louder and deeper and carry farther.
- Impact sounds for every blow, by its kind and by what it struck, and for gunshots, reloads, tools, footfalls and stomps. No two repeats of a sound are the same.
- Six kinds of cave, each from the ground it opens in: karst caves, lava tubes, ice caves, sea caves, crevices and crystal grottos.
- Cave mouths open where the ground allows them: in a steep slope under an overhang, under a rock arch, or as a sinkhole.
- Big animals walk heavy: from a tonne up they never gallop, and from 50 kg up their body sinks on each footfall. Six-legged animals walk in a ripple and run in a tripod.
- Heavy animals raise dust where they step. A boss stomp throws clods, cracks the ground, sends out a ring of dust and shakes the camera by your distance from it.
- Fights look like anime fights: a blow that lands leaves a bold star of spikes in the colour of its kind, heavy blows add a ring of shock, a dodge leaves speed lines, and an animal about to strike hard shows a red glint.
- Hits show on the body: the robot and animals flinch, reel or fall by the weight and the side of the blow.
- The camera shakes with the weight of a blow. Settings, Screen shake: Off, Low or Full.
- Settings, Accessibility, Flashes: Full or Reduced. Reduced draws no white flash in a fight.
- A swung tool leaves a brighter smear while its blow is live.
- The robot holds its guns with its arms, raises them to aim and reloads by hand.
- A Weapons tab at the workshop with ten hand weapons in three tiers of heads: knife, sword, greatsword, glaive, axe, spear, javelin, hammer, maul and club.
- Pickaxes, one for each rung of the mining ladder: basalt and flint, made by hand, then copper, siderite, corundum, moissanite and lonsdaleite. A pickaxe breaks rock at the tier of its head, a hammer, a maul or a club one tier lower.
- Five new guns: a double-barrelled shotgun, a burst carbine, a charge beam, a launcher and a recurve bow.
- A workbench you can craft and place, which saves with the world and is shared in multiplayer.
- Hide backpacks in three sizes that add rows to the pack and show on the robot's back.
- Worn armour shows on the robot, on your body and on other players.
- Drag and drop in the pack and the chest, and a pack screen that shows the robot with its armour and backpack slots.
- Every ship has a passenger seat: in multiplayer a friend can ride with the pilot and take the pilot seat with `J` when the pilot leaves.
- Toasts at the right edge of the screen say what just happened. Settings, Accessibility, Toasts: All, Important or Off.
- The journey: an achievement tree of 42 nodes on its own screen behind `P`, with 15 optional quest steps for the first hour.
- The map shows space in 3D, from a moon out to the universe, with your ship, home, friends, pins and the course.
- Solar eclipses: a moon or a planet in front of the star darkens the sky by the share of the disc it hides, down to night at totality.
- Forests that cover whole regions and follow the climate: boreal, broadleaf, rainforest and dry woodland.
- 33 kinds of land in place of six biomes, each from the climate and the ground, with gradual borders between them.
- Small life: midges, flutterers, glows, crawlers, striders and flies around you, with a quiet insect song. Settings, General, Small life: Full, Few or Off.
- Crosshair size and colour, under Settings, Accessibility.
- Settings, Graphics, Grass density: Low, Medium or High.

### Changed

- You use things by aiming at them: the crosshair picks the nearest thing you can use within about 2.5 m, never one behind a wall.
- A new game starts inside the habitat, on the pad of the repair station, and the spare body wakes there after a fall.
- The home base is about twice as large, with a 20 m landing pad. A world saved before may find its base moved on the same planet.
- The robot no longer mends by standing near the base: use the repair station.
- Crafting needs a station: aim at the workbench in the habitat or at a placed workbench. Away from both, the hands still make simple things, stone pickaxes and stone, bone or wood tools.
- Mining follows one ladder: a stone needs the pickaxe one tier below the one its own head makes. Flint, quartz and most ores break by hand, copper needs a stone pick, siderite a copper pick, corundum a siderite pick, and moissanite and lonsdaleite a corundum pick.
- Copper, quartz, siderite and corundum lie under every solid world, from 0.6, 1, 2 and 3.5 m down, and a dig strikes rare veins rarely: lonsdaleite is about one vein in fifty where it lies.
- Where the field guide and the workshop say a mineral lies is written from where the game places it.
- An armour piece, a gun or a hand weapon is made of the ore you pick in the workshop, else of the most common allowed ore you carry, and the workshop shows the item it will make.
- The rifle sights and the Aegis emitter take quartz, the chest takes copper hinges and the charge beam a cryolite coolant. Galena and cinnabar give sulfur for brimstone powder.
- Minerals take their measured numbers: an ore that is not smelted is brittle rock, osmium is brittle, and each mineral has one name and one colour everywhere.
- A backpack, a chest and a workbench take a slot each, and torches stack to 16.
- Rain, snow, dust and leaves stop at the roof of the habitat, and no cave opens near it.
- Plants look real up close: round trunks with bark, forking boughs, and leaves, needles and fronds that let the light through.
- Grass grows in clumps that follow the climate and the season, bends in gusts of wind and blends into the ground with distance.
- Trees are taller and fuller, shaped by gravity, wind and water, and big trees give more logs.
- The main menu shows two sunset pictures of the game, the name of the game big in the bottom right corner and the version in the top left.
- The interface is black and white frosted glass with pill buttons, and has no blue.
- The settings have an Accessibility tab, and every setting says what it does.
- The main menu, the pause screen and the players list share the layout of the other pages, and the pause screen shows the controls of where you are.
- Every key is named as your keyboard layout prints it, and a thing with two actions shows two key hints.
- The workshop says what a recipe lacks ("Needs 2 flint") and the footers of the pack, workshop and chest list every key and mouse gesture.
- The robot condition readout and the boss life bar are plain HUD with no box. The boss bar reads "Unknown animal" until its species is in the field guide, "Wounded" under half, and no longer names the attack it winds up.
- The largest animal of a planet has no epic title, only the name of its kind.
- The largest animal attacks with a stomp, a charge and a spit that its body shows before they hurt: only a robot under a falling forefoot is struck, a step aside avoids the charge, and the globs of spit fly under gravity.
- Blows land where they look like they land: swings follow the arc of the blade, and bites and claws meet the drawn body of the robot.
- Names over animals show only for the one you aim at and the one you fight.
- The crosshair and the names of animals stay on screen while you jump, glide or swim.
- The top left corner of the HUD is empty on foot most of the time: the weather shows for a few seconds when it changes.
- The static of a hurt head flickers far less, and is calm with Reduce motion on.
- Animals wear real fur, scales and skin, and near animals have eyes, horns, antlers and jaws.
- Animals with wet, scaled or shelled skin no longer shine like plastic.
- Animals go round rocks, trees, water and cliffs instead of pushing against them.
- Animals see with eyes: none sees what is right behind it, and most see less far at night.
- Animals remember where they last sensed you: a hunter searches there, and a grazer keeps fleeing from it.
- Animals flee from a distance that depends on their size and diet, and only watch you from farther off.
- An animal that stands its ground warns you first and attacks only if you stay close.
- Animals hear shots from about 240 m.
- Living worlds have more small animals, and swarms come in groups of 6 to 16.
- In multiplayer the largest animal makes the same attacks for every player at the same moment, and animals pass from one player to another without a pause.
- Mountains read like mountains: bare rock on steep faces, scree at the foot of crags, and snow on ledges.
- On planets of real size the tree line and the snow line follow the climate instead of fixed heights.
- Rivers run in valleys with flat floors.
- Forests are darker from the air, so woods, grass, dry ground and sand stand apart.
- The map and the planet seen from orbit show the same kinds of land as the ground.
- Far terrain blends smoothly between levels of detail as you climb or come down.
- The side panel of the map is one list with one selection, and Enter goes to the selected pin.
- The map has one set of controls on every view. A drag pans, the wheel zooms toward the pointer at the same rate everywhere, the plus and minus keys zoom too, and a two-finger swipe on a trackpad pans. In 3D a right drag turns the view. Backspace goes up one level, from a planet to its system, to its galaxy, to the universe. The legend under the side panel lists the keys of the view you are on, as your keyboard prints them.
- In 3D the wheel goes all the way in and back out: onto the ball under the pointer, into its system or its planet, and out again. Zooming out of a whole planet brings back the 3D view of its system, looking at that planet. Opened in orbit, the 3D view starts beside the planet below.
- In 3D, the ball under the pointer grows and shows its name, and the selected one is larger still with its name on a light fill. Home, friends, pins and the course show their names; a click selects your pin and a double click opens the map of its planet there. A level fades out as you zoom out of it instead of vanishing at once.
- Every view of the map shows its scale and an arrow to north, which turns with the 3D view. A right drag on the map of a planet no longer drops a pin.
- On the wingsuit the forward key pushes the nose down as hard as the back key pulls it up.
- Caves sit at new places in every world. A robot saved inside an old cave is set on the ground above it.
- Multiplayer protocol 8: a 0.14 game cannot play with a 0.13 game or server. Worlds saved by 0.13 load unchanged.
- The parry window is 0.2 s, and never under 0.12 s on Hard. Pressing the guard again less than 0.5 s after the last press shrinks it to a third, then to nothing; it comes back after 0.5 s of rest or a parry that lands.
- The boss stomp, charge and spit cannot be parried, only blocked or dodged. As they wind up, a larger crimson star in a ring warns of them, apart from the red glint of a heavy blow you can parry.
- Each move has its own strength: the third blow of a string lands 1.3 times a light blow, a running blow 1.2, a plunge 1.7 and a heavy blow 1.8, so a spear thrust lands heavy as a heavy blow or a plunge. Holding the button into a heavy blow costs 60 percent more stamina, and stays light when the stamina is not there.
- Stamina comes back at half its pace while the guard is up.
- A hit pauses the fight once, for 4 frames on a light blow up to 12 on the heaviest; a glancing blow, a guarded one and a gun round pause shorter.
- Drawing the bow costs stamina, up to 10 points for a full draw.
- A jump pressed just before landing (up to 0.12 s) jumps on landing instead of opening the wingsuit.
- The animal you lock on to carries a white mark over its name. A boss shows its name and health only in the bar at the top, and the planet banner waits while that bar shows.
- Sprinting or swinging shows only a slim stamina meter at the bottom left, and the robot condition corner fades in and out instead of popping.
- The wings key is `G` instead of `R`, so `R` only reloads the held gun. A settings file that kept the wings on `R` moves them to `G`.
- The key check of the settings marks an action put on a key the game keeps for itself (1 to 6, `H`, `R`, `Y`, `F1`), and the Reference tab and the pause page list those keys and what the mouse does with a gun.
- Sort is `S` with the same icon in the chest as in the pack.
- The prompt says `Reload R` while the held gun is empty or low and you carry rounds for it, and "No rounds for this gun" when you carry none.
- The rounds action sits right of the hotbar without moving its slots, and reads as an action: `Load fire bullets Y`.
- Red and orange mean only danger: a missing ingredient, an empty gun and the note of a workshop away from a station are grey, and a prompt sentence is orange only when it warns.
- The mend key with nothing to patch says why: nothing is hurt, a patch reaches no further, or you carry nothing to mend with.
- Screen shake Off stops every camera shake: blows, stomps, the hitstop, rough air and a crash. Flashes Reduced also takes away the black dropouts of a hurt head. Reduce motion stills only what moves on its own, and each of the three says so.
- Settings are easier to find: Field of view and Grass density sit with the view rows of Graphics, Mono with the audio output, and three rows read "Fight difficulty", "Highlight what you aim at" and "Notifications". Every tab ends with a row that resets that tab.
- The quest tracker has its row in Settings, and it hides in warp like the rest of the HUD that means nothing there.
- A world open to LAN has a Players entry in the pause menu, as a joined server does.
- Menu footers name each key the same way everywhere: Choose for the arrows, Back for Esc. The empty server list names the Add key as your keyboard prints it.
- One spelling and one way to write a share: armour as in colour, and "82%" with no space everywhere. Slots are named "Hotbar slot 1", as the hotbar numbers them.
- The New world screen has the same layout as the other menus, with Back first in the footer.

### Fixed

- Animals no longer cross their legs as they walk: four-legged animals bend their front knees forward and their hind knees back, short-bodied animals pace with the legs of each side together, as camels do, and a foot never overtakes the one ahead of it.
- Arachnid striders have thinner legs, so the legs of their end pairs no longer grow into their neighbours.
- A dead animal lies on its side on the ground, its legs no longer sunk into it.
- Small animals running down a hill stay on their legs instead of floating as if they fell off a ledge.
- The floor ledge of lava tubes rounds into the wall instead of folding it.
- Every foot of an animal lands within reach of its leg, so feet no longer pop into place as the animal settles.
- Cave mouths no longer open into ground under the sea or down a ramp too steep to walk.
- The leaves of a near tree no longer vanish and leave bare branches.
- Pine needles and fronds stay full a few metres away, and broad leaves no longer swell into blobs.
- Walking up to or into a cave no longer stutters.
- The game no longer freezes during the first climb of a session.
- Cave mouths are closed against the ground, so you can no longer see or fall under the map there.
- The game no longer puts you back on the surface in a cave or a hole you dug.
- Animal legs no longer flicker, slide, stretch, snap back or run into each other, and animals stand still in multiplayer without jitter.
- Crystal animals roll on their real shape, and stay on top of the ground.
- Attacks land only where the drawn body of an animal reaches you: the largest animals no longer hit from afar.
- Parts of an animal no longer hang in the air beside it, and cutting a part off a carcass takes what hangs on it.
- Near plants hold together: flowers, fruit, caps and needles sit where they grow.
- The largest animal of a planet no longer appears several times.
- A robot with a hurt leg no longer walks tilted.
- Words of different sizes on one line stand on one baseline everywhere.
- The sun no longer shows a black centre when a planet passes in front of it.
- The sea is one sea at every distance, and flying fast over it no longer shows the sea bed.
- A placed chest, torch or workbench breaks with `H` and comes back with what it held.
- Mending in the field no longer spends bullets, rounds or powder.
- The chest screen frees the mouse cursor, Escape closes it, and its Quick Stack and Sort keys work.
- A robot standing on a flying ship is carried by it until the wind or a hard turn throws it off.
- A guest on a server keeps the field guide between sessions, and two servers with the same seed no longer share one journey.
- Every gun sounds its own: the bow twangs, the charge beam zaps, the launcher thumps, the shotgun and the carbine bang their own way, and only the rifle and the carbine drop casings. Each gun reloads with its own sound.
- A herd of big animals walking far off no longer silences a near gunshot or a kill: the loudest sounds keep their voices, and the quietest give way without a click.
- A shotgun blast sounds as one hit, not eight stacked cracks, and a parry rings one clang.
- Animal calls no longer start each note with a loud click, and a call cut short by an alarm fades out instead of snapping off. An alarm takes the voice of the farthest calm animal, not the nearest.
- A second blow during a flinch or a stagger no longer snaps the body back for a frame, on the robot and on animals.
- An animal barks once at the start of a combo, not before every blow of it.
- Guns kept in a chest or lying on the ground since 0.13 show again and are no longer lost when you move them.
- In multiplayer, an animal killed with the shotgun or an explosive round dies for every player, not only for the shooter.
- Special rounds stack in a chest as they do in the pack, so sorting or moving them no longer loses any on the next load.
- In multiplayer, you see and hear the explosions of the other players' rounds, and every explosion booms, even one that hits nothing.
- A host who opens the world to LAN with the habitat door open shows it open to the friends who join.
- In multiplayer, a pack keeps to one attacker per robot when the games of two players move its animals.
- In multiplayer, a shot, a thrust or a blast from another player looks and sounds like one when it hits your robot, not like a punch or a cut.
- In multiplayer, an animal that bleeds, burns or is poisoned to death dies when the game that moves it says so, the same for every player.
- Forests grow as high as the ground stays green: trees no longer stop a few dozen metres above the sea, and ice rocks no longer lie on summer meadows.
- Forests follow the land: savanna, steppe and shrubland keep thin woods and many lone trees, tundra and alpine meadows none, and trees thin out and stop at the tree line.
- Rivers show from the air as dark wet lines in their valleys, and no longer pop in as you come down.
- A river bed no longer climbs over a hill: the valley cuts through it.
- Trees of one kind are no longer clones: each kind grows three different individuals at every age, and every tree leans a little its own way.
- Grass no longer floats over a hole you dug.
- Trees and bushes on distant hillsides no longer float over the ground.
- Mangroves and other shore plants stand in the shallow water at the coast.
- Caves grow dark as you go down: the light of the sky fades over a second and a half, so cave lights and glowing life stand out.
- A parry shows: the robot snaps its chest up into the blade instead of flinching.
- Your own heavy blow no longer flashes the red warning glint over your robot.
- Staggering the boss, parrying it, or stunning it or putting it to sleep with a round ends its combo and its attack, and it rests before the next combo: that is your opening. A stunned or sleeping animal of a pack no longer takes its turn to attack.
- The Combat setting also sets how long a pack waits between attacks, and a change of it applies at once to the poise of animals already struck.
- A blow your guard blocks from the front, high or low, no longer knocks the robot down: it pushes as little as it harms.
- An animal reels only when a blow breaks its poise, which is also when its attack stops; other blows make it flinch. A small animal whose poise breaks goes down, and the boss goes down only under a blow far past its poise.
- A blade that glances off shell no longer snaps off the horn or plate it glanced from.
- A click made during a blow starts the next one only within 0.2 s; an old click no longer fires a blow out of nowhere. A dodge drops it and breaks off a blow you were winding up, and you cannot swing or guard while the dodge makes you untouchable.
- Poison and fire wear large animals down slower: a long string of fire rounds no longer burns a boss out on its own.
- In multiplayer, a melee blow on another robot lands where the blade passes through its body, even on a fast swing, hits as hard as the move it is (heavy blows more), and pauses and shakes like a blow on an animal.
- A dodged animal blow no longer clangs or throws sparks off the robot, and a blow that lands is heard once instead of twice.
- Lock-on aims at the middle of the animal by its size instead of a fixed 0.8 m, so a big boss is no longer locked at the knees, and the flick that breaks the lock is the same at any frame rate.
- Walking up and down slopes keeps the same speed and heading at any frame rate: a little slower uphill, a little faster downhill, and the robot never drifts sideways.
- Jumps are never cut short near the ground and rise as high at any frame rate, and landing needs a real touch: the robot no longer snaps down from mid-air.
- Jumping into a steep slope no longer lands you on the slope and jumps you again higher up it.
- Slopes steeper than 50 degrees make the robot slide down on its feet, at most 8 m/s, instead of flickering between falling and standing.
- The robot no longer gets stuck falling in a V-shaped crease, catches on the seam between ground chunks, or steps up onto a cave ceiling.
- Crouching lowers the robot's capsule, so it fits under low roofs and stays down until there is room to stand.
- The robot's feet stand on the real ground on slopes and steps: no floating downhill foot or buried uphill foot.
- Animals stay on the ground over hills, fall off ledges instead of sliding down through the air, and no longer walk through rocks.
- The sun and the moon glint on the sea again, and Settings, Graphics, Sea glint turns that on and off.
- On the 3D map, pins, home and the course mark stand where they really are, turned with their planet, at the place the HUD points at. In orbit, the map of the planet below shows you and your ship.
- In multiplayer, a grenade or shell that bursts beside another player's robot pushes it away from the blast anywhere on the planet, and a robot you strike staggers away from your swing on your screen.

## [0.13.0] - 2026-11-25

### Added

- 24 real-world minerals with a 6-tier mining hardness progression from soft sedimentary stone to deep endgame ores (`Chromite`, `Wolframite`, `Corundum`, `Osmium`, `Moissanite`, and `Lonsdaleite` at Mohs 10), plus underground mineral veins and spherical crater digging.
- Wearable armor slots (`Head`, `Chest`, `Legs`, `Boots`) with craftable Mineral Plate and rechargeable Energy Shield Aegis sets up to Lonsdaleite Aegis, plus a 2D robot silhouette health and shield HUD.
- Craftable mineral firearms (`Flintlock Pistol` and `Mineral Rifle`) with visible ballistic bullets, reload (`R`), right-click ADS zoom, 1P/3P wielding, and synthesized gunfire audio.
- Placeable 24-slot shared chests, flickering wall/ground torches, dual-grid storage UI with Quick Stack and Sort, and break-spill item drops.
- Procedural caves carved into near terrain with merged tunnel/chamber geometry and exact trimesh colliders, bioluminescent flora, pooled cave lighting, deep mineral nodes, and cave-adapted fauna.
- Colossal planetary creatures up to 48 m and multi-phase planet bosses with telegraphed special attacks (`Seismic Slam`, `Rampage Charge`, `Bio Barrage`), a top-center boss health bar with delayed damage trail, boss trophy loot, and exact per-part hitboxes.
- Isometric 3D item thumbnails, a 6x4 pack storage grid plus 6-slot hotbar, and a categorized crafting workshop.
- Breakable trees with tool harvest bonuses.
- Multiplayer protocol 7 syncing shared chests, felled trees, terrain digs, remote gunshots, and persistent player packs across server and LAN hosts, with backward-compatible loading of v0.12.2 world saves.

### Changed

- Rebalanced mineral hardness and strength progression, setting meteoric iron-nickel `Siderite` to Mohs 4.5 (380 MPa) and placing harder chromium, tungsten, corundum, osmium, silicon carbide, and hexagonal diamond ores above it.
- Upgraded creature mesh detail, silhouettes, and color diversity across planetary ecosystems.

### Fixed

- Replaced approximate rock and mineral colliders with exact triangle mesh colliders so tools, feet, and projectiles match visible stone geometry.

## [0.12.2] - 2026-11-24

### Added

- Synchronized multiplayer creature positions across players using batched surface pose datagrams with distributed lowest-ID authority, lease handoff, and smooth procedural gait and flight tracking (protocol 6).

### Fixed

- Kept planets visible until terrain chunks cover after warp arrivals and updated orbital far-plane culling so warped planets no longer turn transparent or lose shading.
- Removed the duplicate static black-background player nameplate in multiplayer.
- Synced visited galaxies and stars plus cross-galaxy friend markers on the star map.

## [0.12.1] - 2026-11-24

### Changed

- Lowered the pixelation filter intensity by raising vertical reference resolution to 540 rows and posterization to 40 levels, and unified window scaling so smaller windows match fullscreen framing instead of appearing sharper or cropped.
- Shared multiplayer ships now accept any player aboard as pilot with authority handoff, periodic parked heartbeats, and persistent ship tracking while piloted if the original owner disconnects.

### Fixed

- Removed black glitching during terrain chunk LOD transitions by eliminating dual-mesh dither overlap, spawning detail chunks and props shadowless until settled, and pairing `DepthPrepass` with `NormalPrepass`.
- Added creature collisions against the Home Base, rocks, minerals, trees, ships, robots, and other creatures with mass-weighted separation and vertical clearance for flyers.
- Assigned distinct flat, dry bays around Home Base for additional multiplayer players and turned remote ships into kinematic colliders so spawned ships never overlap or clip through each other.

## [0.12.0] - 2026-11-22

### Added

- The game names every key as your keyboard prints it. Actions are bound to the place of a key, so the hand rests on the same keys on every layout: the keys of walking show W A S D on QWERTY and Z Q S D on AZERTY, with nothing to rebind. The prompts, the settings, the controls reference, the map legend, the pack and workshop hints, the field guide and the menu shortcuts all follow. The game learns the labels from the keys you press and guesses the rest from the layouts it knows (QWERTY US and UK, AZERTY, QWERTZ, Swiss, Dvorak, Colemak, BEPO, Swedish, Norwegian, Danish, Spanish, Italian). On Linux it reads the layout of the system before the first press; on Windows and macOS the labels are QWERTY until the first press of a letter that tells. A layout switched while playing is followed at the next key that prints something else.
- Settings > Controls and Settings > Ship have a row "Reset all keys", which puts every key back on its default. A row that waits for a key says "Press a key".
- The robot wakes with a kit: a stone spear in hotbar slot 1 and a stone knife in slot 2, knapped from the stone of the home planet, and nothing in its hands: press 1 to draw the spear. They are the lightest tools the workshop proposes, with their real mass and wear, so the first animal that goes for you can be fought and every tool you make after is better. A world saved before gets the kit once on its next load, when its pack holds no tool. In a session every player gets their own.
- Calm water mirrors you. The robot, the companion, the ship, other players and nearby animals show in the sea, lakes and ponds, upside down under where they stand, bent by the waves and the ripples, strong at a grazing angle and faint looking straight down, and fading out over 150 to 300 m. In first person your own head shows in the water too. Settings > Graphics > Sky and sea > Water reflections: Actors on the High and Ultra presets, Off on Low and Medium. It costs one small extra pass that draws only those actors, and only while water and an actor near it are in view; off, it costs nothing. A settings file from before keeps the preset it was on. The old "Sea reflections" row, sun and moon glint on or off, is now called "Sea glint".
- A thrown tool is marked: a spear out in the world shows as "Your" and its name on the compass, the minimap, the map and over the world, where it came to rest, also in an animal that carries it off, until it is back in the pack.
- Things lie on the ground. In the pack, X puts the chosen tool or stack down ahead of the robot's feet, and Shift X half the stack. It lies there as a real object: a tool as the blocks of its shaft and head, flat on the ground, a stack as a cube of its volume, each with a collider. Look at it and press F to take it back: the prompt says "Take the flint 1.2 kg". The pack takes a tool only when it can lift it and says "Pack full" with the mass and the room when it cannot; of a heap it takes what fits and leaves the rest. Two heaps of one material put down within 2 m of each other are one heap, and a tool put down where another thing lies goes beside it, around the feet. The world keeps what lies: it is saved with the world and nothing rots. A cube of ground 32 m across holds at most 24 things and a world 16,384: past that a heap joins the heap of its material in the cube and anything else stays in the pack, with "No room on the ground here".
- In multiplayer the server keeps the ground for everyone. What one player puts down, every player sees where it lies, and the first who asks to take it gets it: the other hears "Already taken" and sees it go. The server keeps the ground in its world folder, in `ground3.bin`, so it lies there after a restart; a world opened to LAN brings its ground and takes it back when it closes. A single-player world imported into a server brings its ground too. Each part of a carcass goes to one player: a part you cut leaves the carcass at once, and its tissue enters your pack when the server says it is yours; if another player cut it first you get nothing and the banner says "Already taken".

### Removed

- The first-time hints are gone: the prompt line no longer suggests opening the map, dropping a pin, the minimap range or the stabiliser. It shows only what a key does right now. Every key stays on the controls page and in the menus, and a settings file that kept the hints done still loads.
- Orbital cruise: home is two minutes away again, wherever on the planet the warp drops you. Above the air of a planet, inside its lock sphere where the warp drive cannot run, J starts an orbital cruise: the drive carries the ship around the planet at the height it holds, just outside the air, at six degrees of the planet a second at full lever. Half of an Earth-size planet takes about 34 s, at 680 km/s. The drive carries the ship as it does in warp, so the crew feels no load. Before it speeds up the ship turns onto its course, at most 45 degrees a second and easing in and out, and the glide noses down at a gentle rate: nothing changes direction in one frame. Shift and Ctrl set the speed, Q and E turn, Space and C (or the nose keys) change the height, at 3 percent of the height a second and at most 2 km/s, easing in and out, and the prompt shows the height held; J stops it. The cruise never goes into the air: held down at its floor, the drive stops the ship at rest over the ground first, at a speed no entry can heat.
- Fly home from the map. Select the home planet and its card offers "Fly home" on the Go key. Above the home planet the ship cruises along the great circle to the base and stops where a 65 degree glide begins, 58 km out on an Earth. The autopilot then glides it down into the air as fast as the heat allows, with the engines boosted: 6.7 km/s at the top of the air, slower as it thickens, the nose glowing a mild orange. It hands the ship back 2 km up and a few kilometres short of the base, the base ahead: the landing is yours. From the far side of an Earth-size home the whole trip takes about 100 s: 4 s to turn, 37 s of cruise, 55 s of glide. Pitch up or press J to take the glide back at any time. In the air far from the base it climbs out of the air first; from another planet or star it sets the course home and cruises on arrival. The prompt line shows "Home 2,340 km, 1 min 20 s - glide in 2,210 km" while it runs.
- Home is always on the HUD over its planet. The home marker and its compass mark show from orbit and from anywhere in the air of the home planet, with the distance over the ground. When the planet stands between you and the base, the marker stays at its true place, faint, and says "behind the planet".
- The beacon on the mast of the base shows from orbit. The same flashing lamp is drawn as a small bright dot from any distance over the planet, by day and by night, so you can see where home is before the glide starts.

### Changed

- The number row always shows its digits, also on layouts where a digit needs Shift, so hotbar slot 1 is the key marked 1.
- The search of the map and the name of a pin take what the keyboard types, so an accent made with a dead key and a sign behind AltGr go in, and a pin name takes spaces.
- The key hints of the field guide and the map follow a rebound key. They showed the default letter before.
- Looting and breaking stone always say so. Looking at a carcass within reach shows "Cut the thigh 1.4 kg" on the prompt with the interact key, with what the cut gives with the tool in your hand or bare hands, in third person too: the reach is the robot's, no longer the camera's. Looking at a rock you can break shows "Break off stone" with H. On foot these and the other actions of the interact key now take the prompt line from a course set to fly, which used to hide them.
- Every kind of stone has its own look, so you can tell them apart: basalt stands in dark blocky columns with flat faces and a lighter top, flint lies in small knobbly nodules with a pale rind and dark glassy facets, obsidian rises in black glassy shards with a cold sheen, ice in angular blue-white blocks, and desert sandstone in rounded boulders banded orange and cream. Three shapes of each, turned, sized and tilted their own way. The rock you see is the stone you get: H on a flint nodule gives flint, on a basalt column basalt. A plain field of rocks is mostly one stone, with a few others in it. Sandstone crumbles under a blow and gives nothing.
- Stones lie where they could rest. None sits on ground steeper than its angle of repose (28 to 38 degrees, slick ice the least, blocky basalt the most) or on a crest, a ridge or a mountain top; they gather in hollows, at the foot of slopes and below cliffs, and river beds now hold cobbles and pebbles. Each stone lies tilted to the ground under it, sunk a little into it.
- A new world starts on a planet like the Earth, where the wingsuit glides. In 0.11.0 half the homes had under a quarter of the Earth's air, and one in four under a tenth: too thin to glide in. The home of a new world is now the nearest living planet with 0.7 to 1.5 bar of nitrogen and the oxygen its plants made, 0.85 to 1.05 g of gravity, a little lighter than the Earth for an easy take-off, a mean of 5 to 30 C and seas, so the suit glides there with two fifths more air than it needs. Where no such planet lies near, the nearest living world is given that air, pull and warmth when the universe is made, and its climate, seas and life follow from them. Most seeds wake on another planet than in 0.11.0. Worlds you already saved keep the home they had, in single player and on servers; the save and the server world now record the rule their home was chosen by. Multiplayer speaks protocol 4: players and servers of 0.11.0 cannot play with this version.
- One speed rule for the ship, at the lever and on the autopilot alike. The top speed still grows from 40 m/s at the ground by 0.625 m/s per metre of clearance, but now on up to one cap of 30 km/s, reached 48 km out, instead of stopping at 2.5 km/s (or twice the local orbit speed): a low orbit flies at orbital speeds and nothing jumps between flight near a planet and open space. The boost still doubles it. In air the brake is heat: the stabiliser and the autopilot fly up to 1.4 times the speed at which the nose starts to glow, a mild orange glow on the nose and the edges as on a real return from orbit, where they stopped just under it. A fall from orbit faster than that still glows in full. The autopilot climbs at full stick and the full lever of the rule, so a climb from the pad to orbit takes about 90 s.

- Grass stands from your feet out to 50 m and no longer pops. Near you every blade stands; farther out the blades thin out one by one and get shorter, each shrinking away before it goes, so the meadow turns into bare ground gradually instead of in square patches. The blades around you are built on a thread of their own, ahead of you at a walk or a sprint, and stay put when the game shifts its origin under you, which in 0.11.0 dropped every patch every few hundred metres and grew them back one by one. From a low flight over the ground they no longer vanish all at once above 30 m: they fade with the distance like the rest. The graphics card draws no more blades than before.
- Blows are quicker. A knife slash takes about 0.3 s from the click to carrying again, a spear stab about 0.35 s and a club chop about 0.5 s, where 0.11.0 took about 0.3, 0.6 and 0.55 s on a hit and longer on a miss. A click while the tool comes back starts the next blow at once.
- A blow stops on what it meets. A swing or a stab that meets the ground, a rock, a tree, the base or the ship stops there: the hands stagger back off it, it thuds on soil and clacks with sparks on stone, and it no longer passes under the ground or through a wall. A low swing hits the ground in front of you. A tool carried into a wall is drawn in and raised by the chest as far as keeps it out of the wall, in third and in first person, and comes back down once you step away; a blow started there stops at the wall.
- A thrown javelin flies like one. It leaves the hand on the line to the point under the crosshair, whatever the gap between the eyes and the hand, at 20 to 25 m/s for a full draw, and arcs under the gravity of the planet with the drag of its air, its shaft nosing over along the arc. It leaves a thin white trail that fades in half a second, whooshes from the hand, and never sinks under the ground: it meets the triangles of the ground you see, also far from the robot where the ground has no collider. On earth, sand, mud and snow a point that leads and arrives steep enough plants, buried up to 30 cm by its speed, the shaft at the angle it came in at with a short quiver and a thud; on rock it glances off with a clack and comes to lie along the ground. In 0.11.0 it could land under the ground and stopped in a straight line.
- Drawing a javelin back with T points it where you look. The throwing hand goes back behind the shoulder with the arm almost straight, the shaft along the aim up, level or down, the chest coiled and the free arm pointing at the target; on release the hand whips through the aim line. In first person the hand and the javelin sit at the lower right, the shaft running into the crosshair. In 0.11.0 the arm bent backwards at the elbow and the javelin pointed off to the side of the aim.
- A thrown javelin is taken back with the interact key only. Look at one within 2.5 m and the prompt says "Take the flint javelin" when it lies on the ground or "Pull out the flint javelin" when it stands in the ground or in an animal; walking over it leaves it where it is.
- Clouds have depth. The cloud band is drawn as three layers from its base to its top: the edge of a puff is a low sheet at the base, its core towers through the band, and flying past or through you see them at their heights. The whiteout and the puffs that stream past the ship are where these layers are drawn and nowhere else, so flying over or under a cloud no longer whites out the view.
- Clouds keep their size. A cumulus is a few kilometres wide near and far: far puffs no longer shrink to specks and vanish past 30 km, and a cloudy sky no longer turns into a flat sheet in the distance. Toward the horizon the gaps between puffs close smoothly as you look through more of the cloud layer, with no bright band at the limb.
- Clouds ride the wind with the weather. Every puff drifts east round the planet at 4 m/s with the broad cover it belongs to, changes shape over about a quarter of an hour, and never jumps, however long you play.
- Cloud shadows sit under their clouds and move with them, every frame, as far as you can see, instead of a coarse patch around you that stepped once a second.
- A swing goes where you point. The crosshair now picks the target: the arc of the tool turns to the point under it, up, down and to the sides, within the reach of the tool, so you can strike a small animal at your feet. In 0.11.0 every swing passed at the height of the chest, wherever you looked, and in third person it went where the body faced. With a tool drawn the robot now squares to the view while it stands or strikes. The blade is tested along its whole length between two frames, so a small animal it passes through is struck.
- A swing is a whole-body blow. The robot steps into it with the front foot, shifts its weight onto the back foot in the wind-up and onto the front foot through the blow, the knees give, the free arm reaches ahead and pulls back against the tool, and it stoops with bent knees to a low target. A heavy tool is swung from the legs and a light one from the arm, by the inertia of the build. A thrust and a throw lunge further. Other players see the same body and the height of the aim. In first person the arms stay in view through a strike when you look up.
- Every blow reads. A drawn tool shows four faint ticks around the crosshair that close in and brighten when an animal is in reach. A blow marks the crosshair: bright for a clean one, dim for a glance. Over the head of the animal, while the fight lasts and it is in view, its name and a bar of its health, never over the crosshair. Every living animal in view within 60 m shows its name and health over its head the same way, full up to 25 m and fading out beyond, the animal you look at and the one you fight brightest; in a bunched herd the farther names step aside and their bars stay. A miss only whooshes. Each contact throws real flecks from where it landed: tufts off hide, flakes and sparks off shell and plate, pale chips off bone and horn, dust and grit off soil and stone, sparks off flint under a hard head; a cut still bleeds. Other players see the same flecks.
- Breaking stone off a rock is a blow. H has the robot strike the rock overhead with the held tool or punch it with its fist, stooping to a low rock. At the moment of contact the stone cracks, dust and chips fly, the piece itself flies off the rock as a stone of its own mass, it goes into the pack and the prompt line says what you got, such as "Flint 2.5 kg". In 0.11.0 the stone was taken at the key press with nothing to see or hear.
- Opening the wingsuit or boarding the ship slings the held tool over your back first. It stays slung after you land until you press its slot, and the hotbar dims the number of a slung tool. Other players see the sling.
- The HUD no longer sits on dark boxes. The compass, the place lines top left, the ship and glide readout bottom left, the prompt, the planet banner, the frame rows, the labels of the markers over the world and the caption of the minimap are drawn straight over the world, on the edge margin, with a faint one-pixel shadow under their text and icons so they read over bright ground and sky. Warnings in orange and red have a slightly deeper shadow. The text of the HUD is white throughout. The minimap keeps its picture, with no shadow on its marks, and its caption now sits under it. The hotbar slots keep a very light tint, so a full slot and an empty one still read apart. Menus, the map and the other full screens keep their panels.
- The map of a planet zooms ten times closer: about 500 m across at the closest on a planet the size of Earth, under a metre a pixel, so the base, the pad, a pin and a herd beside them are each their own mark. Close up the map draws the ground itself, its land and sea colours with the light on its relief, where you have explored it. Marks and the ground under them stay on their pixel at every zoom, wherever you are on the planet.
- The ship flies twice as fast low over a planet. Its nose is clean, a quarter of the drag it had, so its engines hold 275 m/s in air at sea level instead of 137, and more in thinner air higher up. With the stabiliser the full lever asks for 219 m/s at 286 m over the ground, where it asked for 112, and the speed still drops near the ground: take-off, hover and landing are as before. In thick air the ship flies no faster than its engines can push against the drag.
- The fire of the main engines stays narrow. In thin air and in space the plume spread to more than three times the width of the nozzle, and four times with the boost. Its bright core now stays inside the nozzle and the faint envelope around it reaches about twice its width, fading as it widens; the boost makes the fire longer, not wider.
- The lift nozzles under the belly fire only to hold the ship up: in a hover, on take-off and landing and in slow flight, and they fade out as the ship gathers speed along its nose. A pitch, a roll or a turn in forward flight is made with the wing and the small attitude jets at the tail and the wing tips, in air and in space. The ships of other players hover on their lift nozzles too.
- The wing tip trails and lamp streaks stay whole at the new speeds.
- The ship sounds like a ship. Its engines roar with the noise of a real jet: a low broad roar that deepens as the throttle opens, the hiss of the nozzle, the crackle of a hard burn in air, and the whine of the pumps, which lags the lever and winds down after a shutdown. The lift nozzles have their own higher voice and grow harsh near the ground. The gear whirs and locks with a thump, the canopy latches and seals, the stabiliser hisses, hot nozzles tick as they cool, and the cabin hums. The warp drive spools as rising, beating tones and cruises on a bed of its own.
- Where you listen from changes what you hear. In the seat the canopy muffles the engines and the airframe carries their rumble, the wind over the canopy grows with speed and thick air, and the hull shakes through the speed of sound. Outside, a ship is heard from where it is, quieter and duller with distance, late by the time its sound takes to arrive, higher as it comes and lower as it goes, and with a boom when it passes faster than sound. Thin air carries less, and in a vacuum there is silence outside and only the airframe inside. The ships of other players are heard the same way.
- An atmospheric entry looks like one. A bow shock of glowing air wraps the nose and the wings, the nose and the leading edges burn hottest in the colour their temperature gives them, dull red, then orange, streamers peel off the wing tips and the tail, and a long faint wake trails behind. The gas of the planet's air colours the shock: pink and orange in nitrogen and oxygen, other hues in other airs. From the seat you see it through the canopy, ahead of the nose and around the windows. The hottest point is the tip of the nose itself, and the shock hugs it: there is no glowing ball in front of the ship. The hull roars deeper and harder as the heating grows. The glow follows the real heating of the nose: from a low orbit it starts high in the air, peaks where the air and the speed together heat the most, near 55 km on an Earth-like world, and dies as the ship slows. A thin air glows later and lower. Other players see the same sheath on your ship.
- No lines are drawn over the view any more. The streaks that crossed the screen in a fixed pattern inside a cloud, the speed lines around the wingsuit and the pale ring that closed in at high speed are gone. A cloud is the real cloud around you: the view whites out as thickly as the cloud field is at your place, with denser and lighter patches of it passing at their places. Near and inside the cloud band its puffs are drawn around the ship at their places, so you fly through them at your real speed: they thicken to a lit white-grey as you go deeper and open in gaps that show the sky and the ground on the way out. A cloud no longer darkens the view: only the cloud above you shades your sun, and the white of the cloud follows the brightness of the scene. In the seat the shake of an entry moves the world, not the cockpit: the canopy, the panel and its screens hold still, and the shake stops while a menu is open. The flight screen shows each legend over its value, so SPD and ALT always show. In cloud and rain drops gather on the canopy: they bead and creep down the glass when you are slow, stream back over it in streaks at speed, and clear a few seconds after you leave the wet air. At night your nav lights, strobes and headlight light the mist around the ship. Speed shows in the ground, the clouds, the rain and the dust passing by, in the shake of the air and in the widening of the view. Settings, Controls, Speed effects now scales the shake and the widening only.
- Leaving the air is felt as it really is. The glow obeys the same rule on the way up, so a climb glows only if it is truly fast in thick air, and as the air thins the plasma fades out over a few seconds instead of switching off. The nose and the leading edges heat up over seconds and change colour as they do, and after the plasma is gone their glow fades from sight in a few seconds by day, with a faint red edge lingering a little longer at night. The heat is a glowing line along the nose and the leading edges, not spots. The air itself thins out smoothly to nothing at its top. The autopilot's climb to orbit now goes slowly through thick air and fast only where the air is thin, as a real ascent does, its nose glowing only mildly; it reaches orbit in about a minute and a half. Through the speed of sound under the clouds, or in cloud or rain, the hull wraps itself in a vapour cone, on the way up as on the way down. High up, where the air is colder than the threshold for condensation, the engines leave a white contrail, short in dry air and long in wet air. The wind and the buffet thin out with the air to silence. Other players see your cone and your contrail.
- The Audio page has two new options. "Dynamic range" set to Reduced raises quiet moments and lowers loud ones, for laptop speakers, a noisy room or the night. "Mono" sends the same sound to both ears.
- The mix is balanced by measurement. Wind and rain no longer drown everything: a storm now sits under a ship at full throttle, where it was the loudest thing in the game. Calm moments are quieter, the music in play sits under the title music, and blows, steps and voices read over the beds.
- Footsteps sound like feet on real ground. Each step comes from the foot that touches down, heel then toe, in time with the walk, the run or the crouch, and both feet at once on a landing from a jump or a glide. Grass swishes, soil thuds, gravel and snow crunch, snow squeaks, sand hisses, mud sucks at the foot, shallow water splashes, the metal deck and the landing pad of the base ring short and hollow, and the wing of the ship drums. A run is louder than a walk, a crouched step is quiet, a heavier world makes every step harder, and no two steps are the same. The robot's armour ticks faintly on a hard landing. Other players' steps come from where they are. On a world with no air you hear only your own steps, through your body.
- Footsteps sound like feet on real ground. Each step comes from the foot that touches down, heel then toe, in time with the walk, the run or the crouch, and both feet at once on a landing from a jump or a glide. Grass swishes, soil thuds, gravel and snow crunch, snow squeaks, sand hisses, mud sucks at the foot, shallow water splashes, the metal deck and the landing pad of the base ring short and hollow, the wing of the ship drums and planks knock. A run is louder than a walk, a crouched step is quiet, a heavier world makes every step harder, and no two steps are the same. The robot's armour ticks faintly on a hard landing. Other players' steps come from where they are. On a world with no air you hear only your own steps, through your body.
- Sunrises and sunsets stay golden. The eye of the camera keeps the white of noon at every hour, so a low star lights the land orange and long shadows fall blue, where the white balance used to wash the gold out and turn the evening sky green. Twilight and night keep their blue.
- Shadows are filled by the blue sky: a shaded face is about a sixth as bright as a sunlit one, as on a clear day, where it was an eleventh and read black.
- A low star lights a warm band along the horizon on its own side of the sky, brightest under it, and the far hills on that side fade into it. The rest of the horizon stays pale.
- The undersides of the clouds are grey, no longer sky blue.
- The far ground no longer draws itself into the shadow maps. It lies beyond the reach of the shadows, so nothing changes on screen, and each frame skips drawing its triangles in the two shadow passes.
- Cloud shadows are off by default and opt-in: turn them on in Graphics, Sky and sea. No lighting preset turns them on or off any more, so the preset you chose still reads as itself either way. A settings file from an older version starts with them off once, whatever it held; your choice is kept from then on. Off, the ground skips about ten texture reads a pixel.
- The output is guarded by a limiter that turns the whole mix down for a moment when a sum of sounds would be too loud, in place of a curve that distorted it, and no peak goes over -1 dBTP. The music gives way by up to 6 dB under loud effects such as the engines.
- The pack and the workshop are two tabs of one screen, Pack and Workshop, switched with Tab or a click on their name; the inventory key opens the Pack tab, and the workshop shows only on its own tab. The pack is grouped by kind (tools, stone, bone, horn and shell, hide, wood), each entry with its mass and a wear bar for a tool. The workshop has four tiles for cut, pierce, crush and throw, each with its icon and what the head must be, and three tool cards for the chosen one with the silhouette of the tool, the one reason it is good or bad, and its reach, mass, edge and swing as bars. The focused card names the materials it takes from the pack, with the mass of each. Make is a button with its key, and the new tool shows going into its hotbar slot, which runs under both tabs. When nothing can be made the workshop says what is missing and how to get it, and an empty pack says how to fill it. Every action is a button with its key, and the mouse works everywhere: click a row, a tile, a card, a slot or an action.
- Every tool has its own icon, drawn from its parts: the head shows what it is (knife, blade, axe, spear, javelin, club, hammer), the length and the grey of each part show its shaft and what it is made of. The same icon shows on its workshop card, in the pack and on the hotbar, crisp at every interface size. Each material in the pack has the icon of what it is: stone, flint, ice, bone, horn and shell, hide, wood, resin.
- Animals have voices built from their bodies. A grazer moans through vocal folds that waver as real ones do, a bird sings a sweeping whistle with its own melody, a cricket chirps a pure tone from the teeth of its wing, a beetle buzzes, an ambusher hisses. The formants of a call follow the length of the body and the neck, so a big or long-necked animal sounds big, and a young sounds small. Each species has a voice print of its own, and each animal of a herd a slightly different pitch and pace.
- Each call says what the animal is doing. Contact calls are soft and rare, alarms short and high, a big animal blows before its alarm, and a hunter snorts and growls before it charges, its growl breaking into a rough roar as it winds up. A hurt animal cries in a broken voice, and a dying one gives a last falling cry and a last breath.
- Calls are heard from where the animal is: quieter with distance, duller as the air takes their highs, muffled from under water. At dawn and dusk the animals answer each other in turn instead of all calling at once.
- The companion speaks less. It greets you when it wakes, chirps at a discovery, a takeoff and a lift-off, and warns you under water. On its own it hums or chirps at most once every two and a half minutes, never while you fly or sit in the ship. Its voice is softer and shorter and ducks under a calling animal. The Audio page has a "Companion voice" option: Often, Rare (the default) or Off.

### Removed

- No village, camp, cabin, lighthouse, dock, stilt hut, shrine, ruin, tower, pyramid, obelisk or stone circle stands on a planet any more, with their rooms, lamps, torches, fires and smoke. Peoples and what they build come back with the intelligent species of a later version. The home base and its landing pad stay. Worlds saved before open as they were, without them.
- The sea floor holds no more sunken boats, anchors, amphorae or chests: kelp, boulders, driftwood and sea life stay.
- With the buildings go what came with them: the companion's curiosity about them, the roofs that kept rain and snow off, and the footstep on planks.

- Every sound of the world comes from where it is. Blows, swings, animal calls, footsteps, the companion, thunder, a sonic boom and the boot pump have a place: they pan with the view, the far ear hears them a little later and duller, a sound from behind is a little darker, and they fade as 1/r with distance until they drop under hearing, with no wall at a fixed range. They arrive late by the distance over the speed of sound of the planet's own air. The air takes their highs as ISO 9613-1 says for its pressure, temperature, humidity and gas: a far call is a muffled one, thin air dulls and quietens everything, a world with no water carries highs further, and thin carbon dioxide muffles within metres. A hill between you and a sound muffles it. In a vacuum you hear nothing through the air, only your own steps, your tool and the pump through your body. Under water sounds are faster, dull and hard to place, and the world above is faint. The interface and the music stay as they were.
- The cockpit sounds like a cockpit. From the seat the world comes through the hull, muffled and lower, the ship is 4 dB quieter than from outside, and the cabin is a small room: the relays, the chimes and the companion ring short and close in it. In the chase view you are outside: the engines come from the hull with distance, air and Doppler, the wind rushes past at the ship's speed, louder on the side the air comes from, and the cabin sounds are faint. Switching views or boarding fades in about 0.3 s. In a vacuum the chase view is silent and the seat still hears the engines through the frame.
- Snow sounds like snow. A step is a soft, muffled crunch with a low thud and little hiss, heel then toe. It squeaks briefly only on a world colder than about -10 degrees, where packed snow does, and nothing rings.
- A ship hovering over the sea hisses with spray instead of rattling. The lift nozzles under the belly no longer crackle like the main engines at full burn. Over the water they blow one continuous, broad hiss off the surface, louder and brighter the lower the ship hovers. Over hard ground they keep their harsh blast.
- Pausing the game pauses its sounds. The ship, the weather, the animals, the steps and the companion fade out as the pause menu opens and come back as it closes, and nothing you would have heard meanwhile bursts in when you resume. The music and the menu sounds play on. In a multiplayer session the world goes on behind the menu, and so do its sounds.
- Landing from a glide and sliding on the ground no longer roars. The slide is a soft, even rustle of the ground under the body, about as loud as a walk and never more than a few decibels over it. It grows with the speed of the slide, fades in and out, and hisses on grass and sand. A hard landing is a short, firm thud.
- Sand and water sound like sand and water. Sand is a soft, dry crunch with little low end. Shallow water splashes with drops after. Deeper water sloshes lower, and to the knee the steps run into one long swish. Nothing rings or whistles.
- The air on the ship follows how you fly. It is 3 dB quieter, grows with the dynamic pressure, rises in pitch with speed, tears into a broad rush and a rumble when you pull to a high angle of attack or skid, whooshes once at the start of a hard roll or yaw, and buffets in a turn past 3 g. It follows the stick within a fifth of a second, and in calm air steady flight is steady: no puffing.

### Fixed

- A ship lands on slightly angled ground. The feet carry the weight along a slope by what each presses with, the assist no longer fights the settling of pitch and roll, and a one-step flicker of contact no longer restarts the rest timer.
- The robot no longer climbs a hill when it jumps at it, and walks down slopes without catching on invisible walls. Steep slopes act as walls in the air, ground colliders drop their internal edges, and the ground snap runs after the slide.
- The glow of an atmospheric entry sits on the nose and on the leading edges of the wings, and the air dome no longer shows doubled ahead of the ship when the origin shifts. The plasma fades out on the way up, where there is no shock to speak of.
- Far chunks no longer flash dark: the sky sphere stays under the coarse ground, new meshes carry their bounds from the first frame, and chunks are placed after the ship moves.
- Every tool has its own shape in the hand: axe, hammer, knife, blade, spear, javelin and club, with the icons sharpened to match.
- An axe, a hammer and a knife lead a swing with their cutting side instead of the back or the flat.
- Breaking stone shows. A rock gives at most 20 kg in all, so it shrinks with every blow and is gone after a handful, where a boulder took more than a thousand.
- An animal that stops near you turns to face you, so it can strike instead of following you for ever.

- The camera survives a warp between galaxies. At that speed, 3600 light years a second, the camera's sums overflowed and the third person view sat inside the hull for the rest of the game, wide and tilted. The camera now reads every speed within bounds and repairs itself in one frame if a value ever goes bad, so after any warp and change of frame it is back behind the ship, at its distance, field of view and roll, within a second. The shake of rough air also no longer stays on the hull once you look from behind the ship or leave the seat.
- Opening the wingsuit again opens it toward where you look. Folded in a fall the robot kept heading along the path it had glided, and spreading the wings again flew on that way whatever the view. Folded, it now turns to the view, and spread again, the wings catch the air toward it: the path turns onto the view within about a second and a half at the glide speed, at no more than 3 g, and the nose never swings back. A run away from the view, toward the camera, still opens along the run.
- Taking off with the wingsuit and the boots no longer flips the robot over backward. When the wings opened on a run that went another way than the view, as toward the camera, the suit read the body as flying backward over the top of a loop and turned it over, with the camera spinning after it. The suit now heads where the robot runs or falls before the wings open, reads a path against its heading only with the nose near the vertical, and the chase camera is carried by at most 0.2 rad a frame.
- Markers over the world sit exactly on what they mark. They trailed the view while the camera turned, were placed through the field of view of the settings while the view widens it at speed and in third person, could read the camera of the frame before, and missed the crop of the game picture on some window sizes. The strip over the animal fought follows the camera the same way.
- Escape blurs the game behind the pause menu again. After the window changed size, as on a Retina screen when its scale arrives, on going full screen or on moving to another monitor, the pause menu and the settings opened from it showed a blurred still picture of an earlier moment in place of the game, because the blur kept the image it was first built with. It now follows the game image every time it is made anew.
- The shadows of the robot and the companion keep their shape: legs, arms and the hands of the companion show in them, where they were a soft blob. The sharpest shadows now reach 12 m from the camera instead of 28 m, with texels four times finer. The 110 m shadow setting draws one more shadow pass, for that first 12 m only, and 220 m draws four.
- The map of a planet no longer shows flat or empty squares around the ground you explored. Zoomed in, the whole view is drawn from the planet itself: a coarser picture of the same ground stands in while each finer square is drawn, the nearest first, so zooming and panning never leave a hole, and the coarse squares of the whole-planet picture, each tens of kilometres wide, no longer show around what you have explored.
- The minimap no longer flickers or shows empty corners at speed. Its new picture is drawn a little ahead of where you go and swapped in only once it is whole, only the new edge is drawn when it moves, and the view never reaches past the picture on screen.
- The robot, the companion and the ship cast their shadows again. Their shadows were measured from the camera that shows the picture in the window, which stands far from the world, so the detailed mesh they cast with was dropped once they stood away from it.
- The robot no longer glides with its weapon in hand. Opening the wingsuit with a tool drawn now starts with the sling: the hand puts the tool over the back in 0.35 s, and only then do the arms spread into the wing and the suit start to fly. The arm that slung it swings out into the spread instead of jumping there. In first person the hand and the tool leave the view over the shoulder.
- A glide into the ground lands on it. At glide speed the robot could pass under the ground for a frame where its collider had not loaded yet, be put back on top, and then hang there falling for ever. Where the colliders lag, the robot now stands, walks and lands on the ground the terrain draws, so it never passes under what you see; a robot put back after a fall stands on its feet at once; and a robot the suit still carries that rests on the ground for a tenth of a second counts as landed.
- The dust under the ship looks and moves like dust. In 0.11.0 it was a few large square cards that flew out on a fixed path, never fell, ignored the wind, and could turn dark grey against the sun; over a low coast the ship also threw sea spray up out of dry land, which fell like rain. Now each lift nozzle, and a main engine blowing on the ground under a raised tail, raises dust where its flow really meets the ground, within a reach that grows with its thrust: a thick cloud in a low hover, a little at 15 m, none at 40 m. A full cloud rises from sand, earth, snow and the bare ground of a lifeless world, in their colours, a thinner grey grit from rock, ice and the landing pad, and none from water, which throws white spray only over the sea. The puffs are soft round clouds lit like the ground under them. They fly out along the ground, slow to the wind within a second, drift with it, settle at a few tenths of a metre per second, rest on the ground and fade after three or four seconds.
- The wingsuit opens from where you are. In 0.11.0 the robot spread its arms standing upright and only lay into the glide seconds later, as the airspeed built, so every glide seemed to start from standing. Now the press lays the body into the wing as the fabric spreads: from the top of a jump or a run off a cliff it tips forward chest down, head up, arms and legs out, and dives to gather speed before it flies; out of a long fall it opens from the skydiver arch it falls in. It lies nine tenths prone 0.9 s after the press, in one motion. The suit only flies as far as the body lies along it, so the drawn body and the air that carries it agree from the first frame.
- Folding the wingsuit no longer flips the robot. After a half loop or a roll the robot could turn a whole somersault on its way into the fall, and fall feet first against its way. It now goes from the glide into the fall by the shortest turn, at most the angle between the two, and so on landing and on opening.
- The robot points where it flies. In a banked dive it was drawn rolled about a level axis instead of its nose, so it seemed to fly a little sideways. It is now drawn at the very attitude the suit flies. In a cross wind it still points a little into the wind, as a real wingsuit does: it flies through the air, and the air moves.
- A sprint over an edge glides. Pressing Space with Shift still held from the run spread the wings and fired the boot boosters at once, a powered flight nobody asked for. Shift held from the ground now fires them only to brake a fall with the wings folded; on the wings, press it again to boost.
- The game says why it cannot glide. In air too thin to carry the suit, under about 0.43 of the home air per standard gravity, the wings spread and the prompt says "The air is too thin to glide". In a fall high enough to open, the prompt shows the key that spreads the wings.
- The settings stay inside the window. In 0.11.0 a long page, such as Graphics, the ship keys or the reference, grew past the bottom of the window: its last rows, the line that describes a setting, the Back action and the key legend were drawn below the window, out of sight. The page is now the size of the window and its list scrolls. A key with a long name, such as a media key, ends with an ellipsis in its row, and the tooltip of the row names it in full. Page Up, Page Down, Caps Lock, Num Lock, Scroll Lock, Print Screen and the Super keys are named in words.
- The settings stay inside the window. In 0.11.0 a long page, such as Graphics, the ship keys or the reference, grew past the bottom of the window: its last rows, the line that describes a setting, the Back action and the key legend were drawn below the window, out of sight. The page is now the size of the window and its list scrolls. So are the other screens: the main menu, a new world, multiplayer, the pause menu, the players, the update, the field guide and the pack; on a short window the list of players, of servers and the release notes scroll in the room left, and nothing runs under the key legend. A key with a long name, such as a media key, ends with an ellipsis in its row, and the tooltip of the row names it in full. A tooltip stays inside the window: by an edge it moves in, and at the bottom it shows above its control. Page Up, Page Down, Caps Lock, Num Lock, Scroll Lock, Print Screen and the Super keys are named in words.
- A spear no longer leaves the hand by a click. A click stabs with it; the throw key (T, rebindable on the controls page) held draws it back and its release throws it. A click held a moment used to throw the spear the owner meant to stab with.
- A spear of your own is picked up when you walk over it, and pulled out of an animal, whatever your hands hold. With a knife drawn you used to walk over your spear without taking it back.
- A spear thrown far no longer falls through the ground where it has no collider yet and flies on forever: it lands on the ground there.
- X in the pack drops a material only. On a tool it used to delete the tool for good.
- A robot that falls does not get a second kit in its spare body: the first waits in the cache where it fell.
- The camera in the ship stays where you put it when "Camera auto-follow" is off. In 0.11.0 the view around the ship sprang back to the nose 1.6 seconds after you let go of the mouse, in the cockpit and behind the ship alike, whatever the setting, and the chase camera at speed low over a planet turned toward where the ship went. Now, with auto-follow off, the angle you chose holds relative to the ship through turns, climbs out of the air, terrain in the way and a switch to the cockpit and back. R brings the view back to the nose; rebind it in Settings > Ship. With auto-follow on the view still comes back by itself.
- A swimmer no longer scrapes half its body through the bed of a lake or the sea, and a walking animal that ever sinks into the ground is set back on it within a second.
- Parts of a carcass no longer float away. The part a killing blow or a cut struck kept flinching on the dead body, and the push added up every frame until it hung in the air.
- A carcass lies on its side along the way it faced. One drawn again as you came back was rolled about the wrong axis whenever it did not face one way, and stood on its head or its tail with half its parts in the air. A dead flyer no longer drifts up from where it fell.
- Animals are solid. Within 30 m of you each animal has a body you walk into instead of through: a heavier one stops you, a lighter one is pushed aside. An animal you hurt that would stand its ground now comes after you, even when you stop, for 10 to 30 s depending on how bold its kind is, and stops where its blow reaches instead of running through you. Their blows already hurt the frame of the robot.
- Herd marks on the map, the minimap, the compass and over the world are live. A herd is marked only while its animals are drawn near you, at the middle of them, flyers where they fly, and the mark moves with them every frame and goes as soon as they are gone. Marks no longer stay for three minutes where a herd was glimpsed.
- Flyers and floaters no longer pass through walls, rocks, trees, the base or the ship: they look ahead along their way, rise and slow before what stands in it, and a step that would take them into it stops at it.
- Land animals stay out of the water. Herds far away no longer walk through ponds between two checks of their path, no animal is drawn standing on the bed of the sea or a pond, and an animal in water wades slowly instead of gliding through it. An animal that flees from you no longer fades out in front of you when its herd is elsewhere: it stays drawn while it is near.
- No more invisible animals. Herds called from up to 250 m while animals are drawn only within 150 m, and a herd whose members were all killed kept calling, so following a call led to empty ground. Now only a herd with an animal drawn is heard.
- A fleeing animal no longer runs into the sea and on along its bed, which looked like running into the ground: it keeps to the shore and runs along it. A carcass lies on the ground under it, tilted with the slope, where it lay level at the height its animal had when it came into view, often in the ground; it stays on the ground when the ground under it is drawn again.
- Animals no longer sink into the ground. They stood on the finest 2 m ground everywhere, while past the nearest chunks the game draws a coarser one, so in hollows they stood under the drawn surface; now each animal stands on the very triangles drawn under it, at whatever detail they are drawn. Animals farther than 40 m kept their legs on a flat plane level with their middle, so on a hillside the uphill legs and the uphill half of the body went into the slope; now every foot stands on the ground under it and the body tilts with the slope. A running or charging animal no longer lags under a slope it climbs, and a foot stays on the ground when the chunk under it is redrawn.
- Planets and moons seen from afar look like themselves again. Past the hand-over they were a ball of about 3,000 flat facets, each a block of colour, so from orbit a planet filling the view was a few blobs with no coast. Each body is now a perfectly round ball at any size, worked out pixel by pixel, and painted with a texture of its real surface baked from the same ground the world draws: coasts, continents, seas, ice and the clouds over them read from a dot of a few pixels to a disc filling the screen, lit by its own star with its night side. Its mountains and valleys catch the light as the ground of the world does, so the relief shows from orbit, longest near the line between day and night. A body starts coarse when you enter its system and sharpens in the background as you approach it.
- The air of a planet seen from space is as thick as it really is: a thin bright rim around the disc instead of a wide glowing ring, never thinner than a pixel and a half from afar, and the disc itself turns hazy and blue toward its edge through the same air that reddens its sunsets.
- A far planet costs little: a few hundred triangles from afar and at most about 12,000 for each of its ground, clouds and air at the hand-over, where it was up to 800,000.
- Climbing out of a planet or coming back no longer shows a coarse planet for a while: the ground streams out to the hand-over, and on the way back the sharp planet of the sky stays until the ground returns. At the hand-over the ground of the world melts into the planet of the sky over a moment instead of switching on one frame.
- Leaving the landed ship works on the frame you press the key. In 0.11.0 the prompt offered "Leave the ship" while the ground beside the hatch was not loaded yet, the key then did nothing for up to 10 seconds, each press started the wait again, and the robot was finally put down on ground that had nothing to stand on, fell through it and was put back again and again. Now "Leave the ship" shows only once the ground beside the hatch is solid; until then the line says "Ground not ready." and the key keeps you seated. You step out onto that ground, on a slope too, or onto the sea.
- A robot that falls under the ground is put back once, onto solid ground. Where the ground is not loaded yet it waits still at the surface until it is, instead of falling through and coming back in a loop.
- The crouched robot looks where you look. In 0.11.0 its head pointed at the ground the whole time it crouched, still or walking, because the neck nodded it further down with the lean of the trunk instead of taking the lean back. Now the robot crouches as a hunter does: hips down and back over the heels, knees bent, the chest leaned 13 degrees for balance, and the head level, turning up, down and to the sides with the view and steady through every step. The crouch is a little shallower, so the knees and the head stay inside the body of the player. Other players see the same crouch.
- The stars show in space again. In 0.11.0 a sunlit ship, cockpit or planet hid every star and the band of the galaxy, because the camera judged the sky as if a sunlit day landscape stood around it under air. Now the stars hide behind a lit scene only as much as there is air over you: in space and on a world without air you see the whole star field past a sunlit hull, as a dark adapted eye would. In space the star now has the glare an eye sees: a bright, soft glow around its disc in the colour of the star, which fades smoothly into black space. Close to the star the glow outshines the stars, the faint ones first, with no dark ring between the glow and the star field. Where the star stands in front of the band of the galaxy, the band shows through the glow and fades smoothly into it, its dust lanes and clumps together, with no hole or notch around the star. On the ground of a world with air the day still hides them and the night shows them.
- The fog wall around the player is gone. On foot the view ended about 200 m away in a wall of horizon colour, because the fog hid the edge of the detailed ground. The fog is now the haze of the air: on an ordinary day the far hills and the sea show to about 23 km, a ridge 2 km away is already a little paler and one 10 km away clearly so, valleys and the sea hold more haze than the peaks, and the haze glows warm toward a low star. Damp air under cloud, rain and dust shorten the view for a real reason, and a dusty world is hazier than a clean one. The sea and the clouds fade by the same rule.
- The map of a planet zooms in to the ground. Its closest zoom showed about 1,200 km on a planet the size of Earth, so the ground a new player had explored was a dot under their own marker and the map read as a black rectangle. It now opens on about 5 km around the player, where the 2 km explored around the home base and the 300 m uncovered on foot fill the picture. One notch of the wheel zooms three times as far on a planet, so the whole planet is still about twenty notches away.
- Explored ground is filled on the map at every zoom. Close up it was drawn as one dot for each 500 m cell.
- A thrown spear leaves along the view. It left turned by the heading of the body a second time, so it flew true only when the robot faced north.
- The wingsuit controls keep their sense when you fly on your back. After a half loop the mouse turned the camera the wrong way round, left for right, for as long as the view was over the top with you. The turn keys turned the flight path toward the wrong wing on your back and did nothing with the nose straight up. Holding the steer button after a half loop rolled you back upside down and turned away from where you looked. The roll, pitch and turn keys now always work in the frame of your body, wherever the camera is, and the mouse always follows the screen.
- No number in the interface reads "-0.0". An empty pack said "-0.0 of 29.7 kg".
- Each frame row of the HUD has the colour of its own part: a broken part is in the danger colour and a part under half in the warning colour, also while the frame as a whole is sound.
- One press of the interact key (F) does one thing, the thing the prompt line names. Next to a carcass with a spear in it beside the ship, one press cut a part, pulled the spear and could board. Now the spear comes out first, then the cut, then the ship, and each shows on the prompt line before the press.
- The prompt line shows the key of four more actions when they are possible: "Cut the thigh" and "Pull the spear" (F), "Break stone off" (H) and "Mend the left arm" (U). The controls page names the F key "Interact, board".
- A thrown spear is never lost. When the animal it stands in leaves the world, or the world is closed and opened again, the spear falls to the ground where it last was and waits there. The pack keeps it in the save. A robot that is destroyed keeps the spears it has out.
- A blow of a big animal throws the robot more than it crushes it. The robot is a free body of 80 kg, so a blow lands with at most that mass, and a charge is as fast as its run-up allows, not at top speed from a standstill. A 300 kg animal that charges from 4 m leaves 1.2 kJ where it left 19 kJ: it breaks an arm and knocks the robot down, and no longer destroys a whole robot in one blow. A long charge of a 600 kg animal still does. A trample breaks the leg it lands on.
- An animal reads the pose of the robot of this machine, never the pose of another player seated in a ship.
- Animals react to the robot with their bodies. A hunter that goes for you stalks up, then runs the last 12 m and closes until its bite reaches, where it used to stop two metres plus its length away and stand. An animal that stands its ground faces you and goes for you once you come within 3 m of its reach, where it stood like a statue and struck only what walked into it. A grazing herd steps from patch to patch as it feeds, where its members stood still. A charge runs on the legs, which now gallop, instead of sliding the body.
- A herd no longer moves in lockstep. Each animal starts its stride, its tail swish, its wing beat or pulse and its weight shift at its own phase, so a herd spawned together no longer breathes and swishes as one. Each breath is a little longer or shorter than the last, a heavy animal breathes slower than a light one (about 15 a minute at 70 kg, 9 at 600 kg), and an animal that ran or fought pants and calms down over about 20 s. A herd cry reaches each member up to 0.4 s apart, so a herd calls as a ragged chorus instead of pumping every chest at once.
- An attack of an animal bends its body instead of sliding its parts. The head no longer sinks into the torso and the neck no longer vanishes: in the wind-up the neck draws the head back while the body crouches, then it throws the head out along its reach; a forefoot lifts and strikes, a trample lifts the forefeet and stamps, a tail cocks and sweeps. The neck and the tail now stay on the body when it crouches or rears, and the jaw opens before a bite.
- A pin lies on the ground where you drop it. It was kept at sea level under that place, so a pin dropped at your feet on ground 600 m high showed 600 m away, and you never arrived at it. Pins of older worlds and the pins of your friends find their ground when you reach their planet.

## [0.11.0] - 2026-11-21

Players and servers must both run 0.11.0: the multiplayer protocol and the world format changed. A 0.10 game cannot join a 0.11 server. Worlds from 0.10 open with 0.10 only.

### The universe at real size

- Planets, stars, orbits and galaxies have their real size. A rocky planet is 1,500 to 12,000 km in radius and a gas giant 25,000 to 70,000 km. A star has the radius its mass gives, and planets orbit at 0.3 to 40 AU by Kepler's laws. A galaxy is 25,000 to 75,000 light-years in radius, and its stars lie as far apart as real ones do. The light-year is the real one.
- Gravity follows from mass and radius: 9.81 m/s² on an Earth-like planet. The robot, the wingsuit, the boots and the ship are retuned to it: a standing jump rises as high as before, and the ship keeps its push over its weight.
- Every planet has its own spin, and its day follows from the spin and the orbit. A planet that a star or a planet pulls on hard turns one face to it. Moons form the way real ones do (impact, capture, or in the disc of a giant), stay inside the Hill sphere and outside the Roche limit, and lock to their planet by the same tide rule as planets do.
- Continents come from tectonic plates: ranges where plates meet, trenches, island arcs, shelves and coasts. Rivers drain each planet by one grid, and run to the sea or into a closed basin.
- Every planet has its own air. The gases follow from the planet: oxygen only where life makes it, carbon dioxide on dead rocky worlds, hydrogen and helium on giants, sulphur dioxide over molten ground. The air thins by a factor e over one scale height, 8.4 km on an Earth-like planet. The ship's drag, the wingsuit, the wind, the sounds and the sky all read the same curve. Clouds start where rising air condenses and end at the top of the weather layer.
- Water on far planets is rarer and more honest: ices thin inside the frost line, red dwarfs dry the planets close to them, and the warming a planet's air gives is capped by physics: no liquid water beyond the outer edge of the habitable zone.
- The galaxy is lit by one model. The band of your galaxy and every galaxy in sight come from their real star density, with dust lanes, baked into one sky map. The round smudges are gone.
- A planet is drawn by the world out to one and a half radii and by the sky beyond, with no far limit. The cloud shell follows the true sphere to 50 m.

### Where you wake up

- The home planet is chosen by one rule, the same for every planet: life that reached skeletons or beyond, built on water, with liquid seas and land, a mean temperature between 0 and 35 C and a gravity between 0.7 and 1.3 times 9.81 m/s². The game picks the nearest such planet to a Sun-like point in the middle galaxy and wakes you on a shore, with plants, herds and seas around you. The home planet, its star and its galaxy carry generated names.
- You wake in daylight. The base and the landing spot stand where the star climbs at least 25 degrees over a day and the ground is green: a mean air temperature between 0 C and 299 K, under the heat where dry land turns to desert. It holds on turning planets and on planets locked to their star. A locked planet whose lit ground is all desert is not a home.
- A tidally locked home is allowed. Many homes are worlds of red dwarfs.
- No plant grows on the landing pad square. The turf covers the rest of the base.

### Flight and the ship

- The ship is redesigned: a sleek one-seat dart with a spear nose, a faceted canopy that runs back into a spine and one tall raked fin, cranked wings, two engine nacelles with real nozzle bells, four lift nozzles under the belly and three folding legs. Plates sit over a dark frame. Every part is welded to the hull or sunk in it, a test checks that the hull is one piece, and the colliders follow what is drawn: the wing is two convex pieces, so a body on the wing meets a wall at the root. A ship far away is one cheap mesh.
- You climb in by the canopy: it lifts when you stand at the boarding spot beside the cockpit, within 7 m of the landed ship, and shuts once you sit. The pilot stays in the seat until the ground beside the ship is solid.
- The cockpit works. The stick follows pitch, roll and yaw, the throttle lever the throttle, the pedals the yaw (the boots of the pilot turn with them), the gear lever the landing gear and a switch the warp drive. The dashboard has three screens in the game font: the drive (throttle, warp, gear), the flight (speed, height, an attitude ball with the course and the nearest body) and six lamps. Every instrument reads the numbers the HUD reads and goes dark when it has nothing true to show. The hood does not hide the top row of the displays, and every display keeps its margin free. The stick and the throttle sit on pedestals beside the knees, within reach of the pilot's arms. A panel glow lights the seat at night, and a cabin light is on while you are landed. Other players' ships show the same cockpit.
- The exhaust is the engine's real exhaust. Each main engine, lift nozzle and attitude jet draws a core, a mantle and a glow that flow at the exhaust speed. In thick air the jet is short, narrow and bright with shock diamonds. In thin air and vacuum it is long, wide and faint. It rises and dies over the spool time of the engine. The warp drive has its own long violet streak. The lift nozzles blow dust off dry ground. The displays, the cabin lights and the plumes are fitted to the ship in the game itself.
- Entering an atmosphere burns. The glow follows the real heating of the nose, which grows with the root of the air density and the cube of your speed through it. Its colour follows the main gas of the air. The cockpit glass glows, and from outside a shock sheath with streaks and embers wraps the ship or the gliding robot.
- The autopilot aligns the ship with the course before it warps and never turns it in warp. It aims at where a moving planet will be on arrival. A warp to another planet of the same system engages and arrives, and the place shown follows the arrival. A route to the planet you are flying over climbs to a circular orbit 200 km up.
- The warp follows the scale. It locks only within 1.2 planet radii of a body, the speed hold flies up to twice the local orbital speed near a big planet, and a body carries your warp bubble inside half its Hill sphere. Trip times on the cards come from the warp tiers of the drive.
- Speed you can feel, from real quantities. In the wingsuit the view trembles with the dynamic pressure of the air, so it shakes in thick air at speed and not in thin air. The wind pitch follows the speed and its loudness follows the thinning of the air with height. Wingtip trails brighten in wet air. A ship that passes the speed of sound in dense wet air wraps itself for a moment in a vapour cone. Settings, Controls, Speed effects scales the widening of the view, the shake and the speed lines, and turns them off at 0.
- The wingsuit answers the pitch keys about twice as fast, a banked pull turns no faster than 40 degrees a second, and a folded wing keeps you belly down in a skydiver arch. Landings match the impact: a soft one bends the knees, a hard one crouches and puts a hand down, a fast one rolls, skids or tumbles.
- Hold the run key in the water to jet with the boots: you dive, climb and turn where you look, at the speed the planet's own liquid allows. A fast or low pass over the sea leaves a foam wake in a V, ripples ring a hovering body, and spray and bubbles fly off. The robot stops kicking while the jet pushes.

### The robot and the companion

- The robot is redesigned: a small pilot in armour too big for it. A round helmet with a television face and a flat swept vane behind each ear, one flat breastplate with a centre ridge on a compact chest, a thin dark waist, a slate coat of hinged plates round the hips and bone blocks at the ends of thin dark limbs. One orange accent. The companion is the same helmet flying on its own, with a short crest faired into its crown and a nozzle under the dome.
- The robot has health by part: head, torso, each arm, each leg, each wing and each boot. A blow lands on the part nearest its contact. Damage shows as dents, scorch, sparks, a loose panel and a flickering screen, and it changes how you move: a hurt leg limps, two lost legs crawl, a hurt arm swings and throws weaker, hurt wings give less lift, hurt boots push less, a hurt head fills the view with static. The bottom left corner lists the frame integrity and each hurt part.
- Standing near the base mends every part. In the field U patches the worst part with what you carry, up to 80 percent. A destroyed robot wakes in a spare body at the base, and its pack waits in a crate where it fell.
- Hold Left Ctrl to crouch: you walk at under half speed and cannot sprint, and animals notice you at half the rate. Other players see you crouch.
- A blow from an animal shoves and staggers the robot by its momentum over your mass, and a hard one takes your footing. A block on the side of the blow cuts the push.

### Hunting, animals and plants

- Every living planet has its own life, chosen by physics: whether it lives and how far it climbed, its chemistry, and plants shaped by its climate and its star's light. Each planet has a food web of grazers, hunters and scavengers, and animals have bodies built from six plans, with legs, necks, tails, wings and fins that grow from inside the body.
- Herds graze, travel and rest around you, up to 48 at once within 150 m. Hunters stalk and run their prey down, the kill lies where it fell, and scavengers gather. Plant eaters are as heavy as on land: grazers run from hare to buffalo size, and big herds live within a walk of most open land. Animals keep off slopes their feet cannot hold. Every player sees the same herd in the same place.
- Animals notice you over time, not at a set distance, and by smell downwind. Crouching or standing still halves the rate, running and hard landings double it, and a hill hides you. Shy plant eaters run, big or cornered animals stand and call, and hungry hunters bigger than you come for you, never in your first minute on a planet.
- Animals attack with their body parts and can lose them. A hunter growls and rears before it charges. Animals brace the whole body in a wind-up, and a heavy attack leaves them off balance.
- Animals leave signs and make calls: footprints, droppings, cropped patches, nests, burrows and bones within 60 m, and calls that follow the body (low for big animals, muffled under water), with a chorus at dawn and dusk. Animals that glow light up at night.
- A field guide on K lists every species of the planet underfoot, plants first, with a count such as "12 of 31 seen". What you saw is saved with the world. Herds you have seen show on the compass and the minimap at the place you last saw them.
- You have a pack on I and a workshop on Tab in the same screen. The pack lists what you carry with its mass and wear, and carries 25 kg under Earth gravity, less on heavier worlds. The workshop proposes three tools for an intent (cut, pierce, crush, throw) from what you carry, with the one reason that matters. Six hotbar slots hold tools on 1 to 6.
- Swings and blows have weight. A clean blow goes home with a hitstop and a camera kick. A glancing blow slides off, a blunt one stops the tool dead, and a miss carries on and takes longer to bring back. Blows sound from where they land, a fast swing leaves a ribbon behind the tool, and tools wear.
- Blood is real. A cut through the hide or shell of an animal that has blood sprays along the blow, then flows as drops that fly under the planet's gravity and stain the ground, in the colour of the animal's oxygen carrier (iron red, copper blue, green, violet). A cut to a neck or a limb root pulses, a shallow cut clots, and an animal can bleed to death. Options, General, Blood turns the drops and stains off.
- A dead animal lies where it fell while it has meat. F cuts the part of the carcass you look at, and the part goes into your pack with a grade that follows how many blows the animal took. A spear can stay in an animal, and F pulls it out. Left click swings or throws, right click guards.
- H breaks a piece off the rock you look at, within 2.5 m: up to 2.5 kg, and no more than you can carry. The rock shrinks and is gone when its mass is used up. Rocks you took stay taken in the saved world.
- Grass grows on living planets that have ground cover: dense blades out to 15 m and thinning to 40 m, in the colour of the carpet under them. Farther out the same carpet shows on the ground. Trees, flowers, bulbs, mats and vines are grown from eight growth forms and every part is attached to its parent. Leaves, petals and pollen fall only from the plants around you, by wind, season and rain.
- The fixed birds, butterflies and fireflies are gone. The flying and swarming species of each planet take their place.

### Ground, sky, light and white balance

- The ground has one colour function, used by the near meshes, the far ones, the planet ball and the map, so the colours no longer change as you rise. The season tints the ground per pixel, not from the spot under the camera.
- The camera adapts to the light: the exposure follows the place, and a white balance pulls the picture toward the colour of the light over about a minute, so a red dwarf's light no longer turns the whole world salmon. Graphics, White balance turns it off.
- Surfaces take ambient light by direction, from the sky above and the ground below. Clouds shade the ground, grass and props. Water reflects 2 percent head on and everything at a grazing angle. Lamps fall off with the square of the distance.
- Graphics has a Lighting quality preset (Low, Medium, High, Ultra) and a switch for each costly effect: shadows, shadow detail and distance, ambient occlusion, bloom, cloud shadows, auto exposure, lamp shadows and sea reflections. Low keeps every light and drops only the costly effects.
- Dark patches on the ground are gone: a fading chunk no longer shadows the one that replaces it, shadows fade out instead of ending at a line, and ambient occlusion no longer haloes the chunk seams.
- The pixel look is the same on every screen: about 360 rows of square pixels, also on 4K. The Pixel size and Color depth options are removed.
- Stars and the galaxy band fade out with the brightness of the sky. The camera at the water surface splits the view along the waterline.

### The interface and the map

- A new look: translucent panels, text at 16 px or larger scaling with the window, sharp icons with no black box, no borders and a 32 px margin at the screen edge. Text and icons carry no shadow: they stay legible on a strip.
- The HUD shows only what means something where you are: on foot, swimming, gliding, in the ship landed or flying, in orbit, in open space, between stars, in warp and on the map. One line at the bottom says what the key does now, and why a course cannot go.
- Pins replace waypoints and favourites. B drops a pin at your feet, or removes the one within 10 m. You keep up to eight, they are saved with the world, and one is the active pin. Your friends see your active pin in your colour.
- Pins, the course, home, your ship and your friends show over the world at their real place with their name and distance, and slide to the screen edge with an arrow when out of view. A marker steps back when you are close to what it marks: under ten lengths of its target (60 m for home) it is a small icon without words, under four (24 m) it is gone, with a fade and no flicker at the limit. The course and the pin you follow keep their distance to the end. Near you, a friend is a name over their head. A pin you do not follow has no marker over the world past about two minutes of travel, 1 km on foot, 5 km gliding and 15 km in the ship, and stays on the compass, the minimap and the map. Markers dim in the middle of the view, never cover the compass, the minimap, the prompt or the hotbar, and when two meet the course wins and the other is drawn faint behind it. Options, General, Markers over the world has three steps: Off, Minimal (the course, your pin and friends) and All.
- The home marker is on the container, the house of the operator, on the compass, the minimap, the map and over the world. It was on open ground in the middle of the base.
- One Go command sends the ship to a place: pick it on the map, read what it is and how far, press Go. Enter and G do the same. When it cannot start, one sentence says why.
- The map card of a planet gives its chance of life, and what really lives there once you have landed. A map with no data says why. Right click a search result, a pin or a player for the same menu as on the map. The minimap shows the ground in the planet's real colours and no longer shows monuments.
- One formatter writes every distance, speed, time, mass, pull and air pressure: metres, km, AU, light-years, and gravity and air as a multiple of home.
- The map follows the real scale: a visited system reveals the stars within 10 light-years, and a system chart spaces orbits by the logarithm of the distance.
- The compass at the top shows icons with their distance on a small line under the bar, such as "340 m" or "1.2 km", and no names, which are on the map and on the markers over the world. Every mark stays at its true bearing: where two meet, the one that matters most is drawn in front and the other faint behind it, and a distance that would print over another is left out. Friends past a limit fold into the nearest one with a count. It shows the home mark only on the planet of your base.
- The map is two translucent panels inside the screen margins, so the blurred game shows around and through them. Ground nobody has seen is a dim tone of the panel, not black.
- Every fact of a place has an icon: a star (temperature, light, radius, mass, age), its system, a planet, a moon and a galaxy. Group headings, search results, pins and players have one too. A star's light and mass are given in units of the Sun.
- The side panel keeps the search, the name of the place and its Go button in view; the facts, the pins and the players scroll under them with a thin bar. The wheel scrolls the part of the panel under the pointer and zooms only over the map.
- The field guide shows a silhouette for each species, a question mark for one not seen yet, an icon for every fact, how an animal reacts to you (shy, stands its ground, hunts you) and what it yields. Its card scrolls when it is taller than the window.
- A key is shown after its label in a dimmer tone, without brackets, in every legend and on every button.
- The icon font has 132 glyphs, with their own pictures for weather, ship readouts, tools and life forms.
- The title screen is a slideshow of pictures of the game. Each one drifts slowly and the next fades in over it, and it opens on a different picture each time. The main menu sits on a translucent panel, so the picture shows at full light around it.
- F1 hides the whole interface in the world and shows it again: a clean view for a screenshot. Menus and the map still open. The key is listed in Options, Help.
- Options, General, Reduce motion stops the drift of the title pictures and changes them with a short fade.

### Multiplayer

- Protocol 3. A 0.10 game cannot join a 0.11 server, and a 0.11 game cannot join a 0.10 server. Friends must update before they join.
- Positions travel as a cell and millimetres, so players keep their millimetres at any distance from the origin.
- Friends see what you do, the same as you: crouch, held tools, swings and their ribbons, blows, stagger, wounds and blood, hits and sounds, animal attacks, carcasses, stuck spears and rocks taken. The server keeps carcasses, spears, wounds and taken rocks in `hunt3.bin` beside the world. Season, weather, clouds, herds and leaf fall come from the shared seed and clock.
- A friend's ship shows its gear lever, warp switch and dials, and the glow of its entry heat.
- The public server `space.facile.studio` starts a new world. A server that finds a 0.10 `world.toml` keeps it as `world.toml.0.10.bak`, starts a new world and keeps its key, so players still trust it.

### Saves

- Save format 3. Every world records the game that made it. Explored ground is saved as cube-sphere leaves in runs. A world made with 0.5 to 0.10 lists as "Made with 0.10" and does not open in 0.11: Play on it downloads the 0.10.1 release and opens the world with it. On macOS the game cannot do that yet.
- The upgrade code for worlds from 0.5 to 0.9 is deleted.
- The game accepts `--world <id>` to open one world at start.
- A saved place is never lost or wrong. On a server a player key has one seat: a second join under the same key closes the older session, and a connection that says nothing for 60 seconds loses its seat. The game sends its place to the server every 10 seconds. The server saves when a player leaves, and checks every stored place when the world loads. A stored height that is not a number or is out of range goes to the ground.
- Leaving in orbit brings you back in orbit. A ship beside a planet or a moon is saved against that body, so it comes back on the same orbit with the same velocity wherever the body has gone, also on a server whose clock kept running. Seated in the ship, your place is the place of the ship, in the air, in orbit or in open space. When a world starts, the ship is checked against the universe: seated inside a planet, under the deck of a gas giant or too close to a star, it is put on a circular orbit just above the air, or outside the warp lock of the star, and the banner says so. A ship left without you that cannot come back, or that is not on the body you stand on, is landed beside you. On foot you are never left in space or falling where there is no air to glide in: you start on the ground below.
- Loading always ends. A place saved in the air, in orbit or in open space loads. After a minute of loading a resumed body is stood on the ground under it, and after two minutes the game starts with what is loaded. The banner says why.

### Performance

- A world loads much faster: the turf cover of coarse and far ground is read on a small lattice, not cell by cell, and the spawn search reads each height once. Grass tiles are built off the main thread. The drainage grid of a planet is built once and shared. The cloud cover map is staged and built in tasks, and the shell coarsens from afar. The galaxy light bakes on half the cores, at most every few seconds. Animals sense every third frame, and herd and trail watches run in tasks. The shoreline for sound is read ten times a second, and the water shader skips shore foam, flecks and wake when nothing needs them. The spawn search samples the sea sparsely and skips open water. Body and lamp writes happen only when a value changes.

## [0.10.1] - 2026-11-19

Players and servers must both run 0.10.1: the multiplayer protocol changed.

### Added

- The map, on M anywhere or Tab in the ship: one level at a time, from the ground under you to the planet, its system, the galaxy and the universe. Double click a place to go in, Back or Backspace to come out, or click any level of the path at the top. The wheel and the trackpad zoom, a drag pans and drifts on, W A S D and the arrows pan. The game shows through behind it, blurred.
- A right click on the map opens a menu: set a course, go in, set a waypoint, save a favourite, rename or delete it, copy the coordinates.
- Planets on the map are flat and in colour, and only the ground someone has explored shows. On a server, ground one player uncovers is uncovered for everyone.
- Waypoints: B, or the map's right-click menu, sets one; again clears it. Your friends see your waypoint in your colour on their compass, minimap and map.
- Favourite places: save a place on the map with a name, then find it, rename it, delete it or set a course to it from the map.
- Your coordinates, altitude and the weather in the top-left corner, and the coordinates under the pointer on the map.
- North on the compass, on every planet.
- The robot on Kodya behind the main menu.
- Friends on the compass and the minimap, each in their own colour, and in the map's player list.
- A remote pilot sits in their cockpit, moving the stick, and their ship's glow and exhaust follow its throttle.
- Friends' wingsuit trails and their companions' trails, and their companions' faces.

### Changed

- The compass stays on screen, fades its marks toward its ends and hides what is behind you, like a real compass, and shows any number of marks, all on one line.
- When a course is set, one line always says what happens next: "G Engage autopilot", or exactly why the drive waits, such as "Inside 3 planet radii (now 1.4): fly out first". G engages from the cockpit without opening the map.
- The minimap range moved from M to N.
- The map's side panel card is easier to read: the place's name, what it is and what it turns around, then one fact per row under Surface, Climate, Body and Time, with the label on the left and the value on the right. Stars and galaxies get the same layout.
- The buttons for a place sit on its card, under its name: Set course, Engage autopilot, Clear course, Focus, Set waypoint and Save as favourite. When the drive cannot engage, the card says why. The line at the bottom left of the map now only shows a route in flight.
- The map's header shows the path once, with the Back button on its own row above it.
- The habitable zone reads "in the habitable zone", "too hot for water" or "too cold for water".
- The wingsuit rolls freely: hold A or D to roll over and fly on your back, S pulls toward your back and loops with the boosters, W pushes the nose down, Q and E turn gently. Let go and the wings come level by themselves.
- Below flying speed the wingsuit lowers its nose by itself, and spreading it again in mid-air carries on along your path.
- In flight the camera and the robot roll with you all the way round.
- The ship's frame reads "planet", "star system" or "between stars" instead of "orbit".
- A course ends by itself a few seconds after you arrive.
- A server takes as many players as its owner sets with `--max-players` or `ABSTRACTIONS_MAX_PLAYERS`, up to 1000 and 16 by default. Open to LAN reads `host_max_players` from the settings. The server list shows each server's real limit. Space, `space.facile.studio`, takes 64.

### Fixed

- Friends' ships no longer stutter or jump: their motion is drawn behind the measured network delay, with no freeze on landing, liftoff or far out in space.
- The minimap and the compass no longer disagree with where you are for a frame when the world shifts under you or the ship moves fast.
- You walk up stairs and small ledges without jumping.
- The ship's wings, winglets, fin and canopy are solid, and leaving the seat stops the motors.
- Unexplored ground on the map is plain black, without grid lines.
- Names on the map stay clear of the header and footer lines, and the home icon no longer covers the ship.
- The map no longer repeats the course hint while the Set course button shows.
- Wingsuit trails over the sea are no longer hidden by the water, and no clearer patch of sea follows a low camera.

## [0.10.0] - 2026-11-19

### Added

- Multiplayer: up to 16 players share one universe, with the same seed, clock and discoveries. Each player keeps their own robot, ship and companion, and sees everyone else's move smoothly, with their name above their head.
- Open to LAN: pause a world and open it to your network. Friends on the same network see it under Multiplayer and join with one click, and you keep playing without a reload. Close LAN saves the world as usual.
- The Multiplayer screen lists your servers with their players and ping, and finds games on your network by itself. Add a server by its address, join one once with Direct connect, and give a password when a server asks for one. Space (`space.facile.studio`) is in the list from the start.
- A planet a friend visits shows as visited on your board computer too.
- The game remembers each server's key the first time you join, and refuses to join if it changes.
- In a session the pause menu lists the players and has a Disconnect entry, and the world keeps going behind menus.
- `abstractions-server`: a small server for Linux (x86_64 and arm64) and a Docker image, `ghcr.io/saravenpi/abstractions-server`. It needs no configuration, saves the world every 30 seconds and can start from a single-player world. The guide is at https://abstractions.facile.studio/server/.
- A real cockpit: a seat, a dashboard, side consoles, canopy bars, a stick that moves with your steering and a throttle lever that follows the throttle. Black and white instruments show your speed against the top speed, the warp charge and the gear. Your robot sits in the seat with its hands on the controls, and you can see it through the canopy from outside.
- In the ship's first-person view the mouse turns your head inside the cockpit; you see your arms, legs and the dashboard.

### Changed

- Clouds are real: each planet has one cloud field that drifts with the wind and changes over minutes. The clouds you see from the ground, from orbit and on the far planet are the same clouds, in the same places.
- Weather happens somewhere: it rains or snows only under the thick cloud you can see above you and from orbit, and you climb out of the rain above the cloud tops. Weather changes no longer make the sky flicker.
- Flying into a cloud whites out the view, shakes the ship and sounds like it only inside a real cloud, not anywhere at cloud height.
- Light falls where the star hits the planet: the ground, the sea and far planets are lit by the sun's height at each place, not where you stand. From high up the night side stays dark while you are in sunlight, mountain tops catch the dawn first, and far planets have a dark night side.
- Stars are one real object: near a star you see a disc of its true size, far away it is the same point as in the star field. Its light falls off with distance, and between the stars there is no sun.
- The warp shows faint grey interstellar dust, inside galaxies only, and each star streaks by its real motion: near stars streak past, far ones stay points. The stars no longer sway.
- Choosing a new destination during a warp drops out of warp first, then turns to the new course and spools again.
- The mouse steers the wingsuit and the ship only while you hold the left mouse button. Without it the mouse looks around. With the wings out W and S move the aim like a stick, and A and D bank into a turn that the camera follows.
- The wings open in one smooth 0.4 second motion.

### Fixed

- The wingsuit trails no longer vanish or show through the sea, and they no longer draw a line across the sky after you leave the ship.
- The roof of the home base station, the stall posts of markets and many other drawn parts of buildings and camps were not solid. Everything drawn larger than a hand is now solid. Roofs are one solid piece.
- The ship no longer flies through buildings: it stops at walls and can land on flat roofs.
- The sea seen from a few hundred metres up no longer shows square rings.
- The companion follows a flying player without a jump, and no longer flies through buildings.

## [0.9.0] - 2026-11-18

### Added

- Climate: every place on a planet has its own temperature and rainfall, from its latitude, its height, the winds and the sea. Biomes, snow lines and deserts follow it, so poles are cold, equators warm and the lee of mountains dry.
- Terrain shaped by the planet: rivers and river beds, landforms that follow the climate and the gravity, and craters on worlds without air.
- Weather where you stand: clouds, rain, snow, dust storms, gusts and far thunder, with their sounds. It never rains or snows indoors.
- Seasons on tilted planets: the ground and the snow change through the year. Kodya is now tilted like the Earth, and a Kodya year lasts about 70 hours of play.
- The board computer shows each planet's season, its range of temperatures and a climate map. The weather is on the HUD.
- Self-update: the title screen tells you when a newer version is out, and "Check for updates" in the main menu looks again at any time. The update screen shows the notes and the size, downloads with a progress bar you can cancel, checks the download, installs it and offers to restart. On macOS it downloads the disk image and offers to open it. Settings > General > Check for updates at launch, on by default.
- The way home: the board computer always lists your home galaxy, home star and Kodya, marked with a house. Away from home a Home row stays on top of the lists, the map pins a house with the distance on its rim, the header says how far you are, and the compass points home in space and on other worlds. A "Course Home" button and the Home key set the course home one step at a time.
- The landing gear folds in flight and comes down near the ground. The flight instruments show it: up, moving or down.
- The warp rushes through streaks of dust, and the stars sway as the drive engages.
- Plants grow as thick as the climate lets them, and villages and camps stand only where their people could live.

### Changed

- Press Space again in the air to spread the wingsuit, and once more to fold it. The wings key (R) still works. Hold Shift in a fall to fire the boots and slow the descent; with the wings out, Shift is still the boost.
- The wingsuit glides much further, about four metres forward for one down, and the keys steer it.
- The ship handles more calmly near the ground, and its steering is locked while the warp is engaged: line up during the spool.
- The board computer selects on a click, not when the pointer passes over a row; a double click sets the course. The panel has more room, and the arrow on the maps points where the ship points.
- The companion looks around on its own, head first, instead of copying where you look.
- In third person you can turn the camera to see your face, and the body dives head first under water.
- The home base stands at a mild latitude. A world saved in 0.8.1 on Kodya starts at the new base with a fresh ship; discoveries and play time are kept. Some worlds now start in autumn.
- A new game opens under a calm sky: no storm, rain, snow or dust for the first five minutes on Kodya.
- Rivers and ponds are drawn on near ground only.
- The night sky shows only real moons. A world without a moon, like Kodya, has darker nights lit by the stars.
- Far planets and moons are lit as brightly as the ground.
- Releases also publish a plain Linux binary, a plain Windows `.exe` and SHA-256 checksum files, which the self-update uses.

### Removed

- Ray tracing: the "Ray tracing (experimental)" option, its status line and its log. The game looks as it did with the option off. Old settings files still load.

### Fixed

- A crash no longer bounces the ship back into the air, and the ship no longer turns into the ground.
- Roofs are solid where they are drawn: you can walk on them, and into the fishing shelter and under the shrine's eaves.
- A world saved in 0.8.1 on another planet no longer resumes under the ground.
- Loading a second world in one session no longer adds false first visits to its log.
- Seen from the air or from orbit, a planet no longer changes colour all over with the season under the camera.
- Dust storms no longer blow over meadows, forests or snow.
- Large planets load their distant ground and their climate map far faster.
- A loaded ship keeps its landing gear as it was saved.
- The sea no longer shows a dark patch or pale rings under you when you fly up.
- Lava seas glow from any height and from space, not only close to you.
- Planets and moons keep their real colours and clouds when you fly away from them.
- Shadows fade out as you climb instead of vanishing at once.

## [0.8.1] - 2026-11-18

### Added

- Gas giants: huge worlds of deep cloud in the cold outer reaches of many systems, with bands of cloud and a storm that turns with the planet.
- Moons: gas giants have 2 to 6 and some rocky planets 1 or 2. Each is a small world you can fly to, land on and walk on, and each shows the same face to its planet.
- Tidal heat: the closest moons of the biggest giants can be molten or hold liquid water.
- Rings of ice or dust around 4 in 10 gas giants and a few rocky planets, with the planet's shadow across them.
- Moons in the sky with real phases. Nights on a planet with moons are lit by them, brighter at full moon. A moon passing in front of the star darkens the land behind it.
- The board computer lists each planet's moons under it once you have visited the system, and a gas giant's card gives its cloud deck pressure, its moons and its rings.
- The system map and the minimap draw moons on small orbits around their planet when you zoom in, tick marks for them when zoomed out, and a line for rings. Click a moon to set a course to it.
- The autopilot can take you to a moon and stops beside it, clear of its planet.
- Gas giants can be flown into down to the cloud deck, where the flight assist holds you. Below the deck the air thickens, shakes the hull and pushes the ship back up.
- Gas giants have a deep, low wind.

### Changed

- The outermost planet of the home system is always a gas giant with moons to visit.
- Fewer ice worlds in outer systems: many of those planets formed as gas giants instead.
- You cannot land on a gas giant or step out of the ship over one. Over a giant the altitude reads height above the cloud deck.
- A save made on a planet that is now a gas giant starts again at the home base with a new ship berthed there.

## [0.8.0] - 2026-11-18

### Added

- Every planet has its own climate, worked out from its star and its orbit: starlight, air pressure, temperature, water and axial tilt. Stars have the surface temperature of their class and a habitable zone.
- Six kinds of planet: ocean, island, desert, ice, lava and barren. Each has its own ground, sea level, life, sky and sound.
- Ocean worlds keep only small islands. Dry worlds have no sea, and you walk on the old sea bed. Lava worlds have a glowing sea of molten rock.
- Each planet has its own sky: butterscotch over deserts, smoky red over lava, pale over ice. Thin air gives a darker sky with stars by day; no air gives a black sky and no fog; thick air gives haze and a red, dim low sun. Cloud cover depends on the kind of planet.
- From space each planet shows its kind, and lava worlds glow on their night side.
- The ship and the wingsuit fly by the air of each planet. Without air there is no drag and no lift, and the boots are your only brake.
- Wind, waves and the music of a planet follow its air, its sea and its kind.
- The board computer shows each planet's kind and temperature, and a card with its air, water, light, habitable zone, tilt, size, gravity, day and year.
- The map in the board computer is interactive: point at a mark to select it, click twice to set the course, drag to pan, wheel to zoom, 0 to see it all. Zooming out of the system opens the galaxy. It draws orbits, the course with its distance, a scale bar, and names that never overlap.
- Type letters in the board computer to filter the list; F2 sorts by distance or name. The course line shows a rough time to arrival.
- A minimap in the top right corner: the ground around you on a planet, turning as you turn, and your star system in space. M steps through its ranges or turns it off, and the key can be changed in the settings.
- The home system always has at least five planets.
- Each download on the release page also exists under a name that says its version.

### Changed

- The board computer is a panel on the right side. The game keeps running beside it.
- With flight assist on, the throttle sets a speed and the ship flies where its nose points. At idle the ship stops by itself, in space and in the air, and hovers still and level at any height. Top speed grows with the distance from the ground. Turn the assist off to fall, coast and orbit as before.
- With flight assist on, level flight follows the curve of the planet, the ship slows down before it meets the ground, and a landed ship takes off only with the rise key.
- Warp plays as one sequence on the real stars: they crowd toward where you fly, turn blue ahead and red behind, stretch into streaks, and settle into the sky of where you arrive.
- The world loads ahead of you when you fly fast, and ground that still has to change in view fades in instead of popping. Above 120 m/s grass and the finest ground detail wait until you slow down.
- Menus sit on frosted glass instead of a darkened picture of the game.
- The compass marks are smaller.
- Kodya orbits where its star gives it the light of a temperate world. The other planets of the home system have moved; a ship left in open space there is no longer beside its planet.
- Planets other than Kodya look different now, including places you already visited.

### Fixed

- Holding back or forward on the wingsuit always takes you all the way round: a loop with enough speed, a stall turn from a slow glide. The robot's body and the camera follow without a snap.
- The ship no longer drifts or slides while it hovers with the engines idle.
- The wings, tail fin, canopy and landing gear are joined to the hull.
- The boot flame no longer lays a see-through orange slab over the robot and the ground. Its trail is a tapering line, only in fast flight.
- On dry worlds the low ground is ground: footsteps, no swimming, no underwater fog, dust instead of spray, and the ship parks on it.

## [0.7.1] - 2026-11-18

### Changed

- In the ship and on the wingsuit, A and D roll and Q and E turn. Saved bindings for these four keys are reset.
- The wingsuit flies whole loops: hold S and the body goes over the top and round. The view follows it.
- In space the flight assist makes the ship go where it points under thrust, instead of sliding on its old course. Ctrl held at idle throttle brakes. With the engine idle the ship coasts as before, so an orbit stays an orbit.
- The flight assist stops and starts a turn of the ship faster.

## [0.7.0] - 2026-11-18

### Added

- A compass at the top of the screen: one mark for the home base and one for the ship, each with its distance, while you are on their planet.
- A map in the board computer, beside the table: the system with its orbits, the known stars of the galaxy and the known galaxies, with the ship, the selected row and the destination marked.

### Changed

- The ship is steered with the keys: W and S move the nose, A and D turn, Q and E roll, Shift and Ctrl move the throttle, Space and C fire the vertical thrusters. The mouse only looks around, and the view comes back to the nose by itself. Saved ship bindings are reset to these keys.
- The ship no longer has reverse thrust.
- The boots fire when you press jump again in the air, not on the jump itself.
- W, A, S and D steer the wingsuit: dive, climb and turn.
- Sunlight, sky, clouds and ambient light take their colour and strength from the real height of the star and from its own colour, not from the hour.
- The companion picks its own place beside you and keeps it when you turn your head. It moves when you leave it behind your back, when it is in your way, or when it feels like it.
- The companion speaks for real flights only, not for every jump, and waits between two chirps. Its voice comes from where it floats.
- Waves are heard near a shoreline only, from the side the shoreline is on.
- The boots hum lower and softer.
- The warp streaks start as points along the nose of the ship and stretch as the drive engages, and the stars dim behind them.
- A ship that drops out of warp stays at rest beside its destination.
- The board computer closes when you engage the autopilot.

### Fixed

- The first person view looked down into the neck of the robot. The eyes now sit on the face and swing forward when you look down.
- A new game could start under the ground: play began before the ground under the home base was loaded.
- A fast dive in the ship turned the whole view white.
- A body that sinks under the ground is put back on it.
- The Ship tab of the settings had no icon.

## [0.6.0] - 2026-11-17

### Added

- A universe: galaxies, spiral arms, star classes and solar systems with 2 to 8 planets, all from one seed.
- Planets are true spheres, 3 to 40 km in radius, with their own gravity, day length and orbit. Every planet uses the island generator for now.
- The home base on Kodya, in the Vereya system: the control container, a small station and a landing pad.
- A ship with Newtonian flight, flight assist, landing gear, a warp drive and an autopilot.
- A board computer that lists the systems and galaxies you have discovered and flies you there. Visiting a place reveals its neighbours.
- A sky made of real things: the sun is the star, the atmosphere fades to black, a cloud layer to fly through, stars and galaxies in their true directions.
- A humanoid robot body with a screen face, and first and third person views on foot and in the ship.
- Boot boosters that slow a fall, a wingsuit that glides, and powered flight with both. Wind and trails in flight.
- A floating robot companion with a screen face that follows you, reacts and lights the night a little.
- Sound: ambient music generated for each planet and silent in space, wind, sea, footsteps, ship and interface sounds.
- World management: rename, duplicate and delete.
- Render distance steps up to Extreme for strong GPUs.
- An app icon on Windows, macOS and Linux.
- The MIT licence and a roadmap.

### Changed

- The interface is black and white, with the Undefined font, pixelarticons and blurred backdrops.
- Terrain, plants, buildings and colliders are built off the main thread and arrive within a per-frame budget.
- Ray tracing now starts on Apple M1 and M2, with a lighter workload.
- A world from 0.5 still opens. It keeps its name and seed and starts again at the home base on Kodya.

### Fixed

- Door frames flickered against the wall they sat in.
- Roofs floated above the walls inside houses.
- Far water showed concentric rings.
- The field of view value wrapped onto two lines in the options.

## [0.5.0] - 2026-11-17

### Added

- House interiors: tables on legs, beds, cupboards, chests, rugs, a fireplace under every chimney and a candle or lantern in every house. The smithy, barn, tower and hall get their own furniture.
- Flames made of three glowing layers that sway with the wind, embers above campfires and braziers, and real lanterns on the lamp posts.
- With ray tracing on, torches, lamps and fires now light their surroundings.

### Changed

- The plaza cross is replaced by a stone sundial.
- Nights are darker, so torches, lamps and fires cast visible pools of light. Lights fade in and out instead of popping.
- Shore foam follows the distance to the shore: a narrow band that breathes slowly and thin lines that drift in. Waves die out in shallow water and ponds stay calm.
- The weeping willow is redrawn: a taller leaning trunk, a wide crown and hanging curtains of mixed lengths.
- Trees and rocks keep a minimum distance from each other.
- Camps are less frequent, so other structures show up more often.
- Colors are dithered before they are reduced, which removes the hard rings around lights at night.

### Fixed

- Floating pieces in villages: benches and stones around the plaza tree, crop rows, hedges and fences, potted palms and door lanterns, roads and the plaza floor.
- Trees, rocks and grass now stand on the visible ground, with trunks and rocks sunk into slopes.
- Footpaths no longer run through houses or fields, and plants no longer grow on them.
- Shore foam raced across shallow beaches and shifted when the camera moved.
- Firefly lights slid across the ground from one firefly to another.
- Water noise broke into flickering blocks far from the world origin.

## [0.4.0] - 2026-11-16

### Added

- Villages: a plaza with a well or fountain, bending streets, 6 to 14 buildings from ten house kinds, lamp posts, wheat fields and footpaths, styled per biome.
- Camps in five layouts, common enough to find one every few hundred metres.
- Torches, lamps, campfires and braziers that give light and flicker, with smoke rising from fires.
- Underwater world: a sandy shelf, coral reefs, kelp forests, seamounts, trenches down to about 40 m, and a few wrecks.
- Ponds with water lilies, lotus, cattails and weeping willows.
- New plants: birch, great oak, dead trees, bamboo, berry bushes, tall grass and more.
- Water shader: wind-driven waves, sky reflection, sun glitter and foam where waves meet the shore.
- Wind that drives the waves, the smoke and the particles.
- Particles: falling leaves, cherry petals, snow, desert dust, bubbles and plankton.
- Creatures: fireflies that light their surroundings at night, butterflies and flocks of birds by day.

### Changed

- The 3D view renders at the low resolution shown on screen instead of the full window resolution. On a high-density display this shades about 36 times fewer pixels.
- Terrain uses three levels of detail by distance. Far grass is hidden.
- Islands have bays, headlands, islet chains and cliffs. Biomes form larger regions with sensible neighbours.
- The spawn point prefers a gentle coast on a large island.
- Ray tracing applies without a restart, shows its real state in the settings and writes a diagnostic log. It now uses the engine's noise reduction.

### Fixed

- Ray tracing could quit the game at startup on M1 and M2 Macs, then switch itself off. The game now checks the GPU limits first and says why it is unavailable.
- Logs, trunks, cactus arms and other cut shapes were see-through at the ends.
- Floors, docks and awnings were invisible from below. Tent doors and ramps were one-sided.

## [0.3.0] - 2026-11-16

### Added

- Ray tracing as an experimental graphics setting, off by default. It needs a GPU with hardware ray tracing and a restart to apply.
- A startup guard: if the game fails to start with ray tracing on, the next launch turns it off.

### Changed

- World colors come from a palette texture instead of vertex colors, which ray tracing requires.

### Known limits

- Ray tracing has never run on real hardware. With it on, distance fog and underwater fog do not apply to the land, and nights may be darker.

## [0.2.0] - 2026-11-16

### Added

- Six biomes: meadow, forest, cherry grove, desert, taiga and tropical, each with its own ground colors.
- Mountains up to about 100 m, plateaus, irregular coastlines and islands of very different sizes.
- Biome plants: oaks, pines, cherry trees, palms, cacti, ferns, mushrooms, reeds and flowers in several colors.
- Eleven kinds of structures to find, such as stone circles, ruined towers, cabins, lighthouses, pyramids, docks and shrines.
- Day and night cycle of 20 minutes with a sun, a moon, stars and drifting clouds.
- Underwater fog and tint.
- Saved worlds: named worlds, a worlds list, Continue, and autosave of position, view and time of day.
- Graphics settings for ambient occlusion, bloom, clouds, color depth, field of view and an FPS counter.
- Keyboard navigation in every menu. Escape goes back.
- macOS release as a universal app in a `.dmg`.

### Changed

- Menus redesigned: left-aligned text, one accent color, no boxes.
- Swimming: you float with your eyes above the water, dive by looking down, and climb out at the shore.
- Each chunk is now at most 4 entities instead of up to 48, with colliders only near the player.
- Chunks appear at most two per frame while you move, to avoid stutter.

### Fixed

- Menus stayed painted over the world after closing. This also hid the world until the window was resized.
- The player slid down slopes while standing still.
- Walking uphill lost speed and bounced; walking downhill launched the player off the ground.
- The camera sat under the water surface while floating.

## [0.1.1] - 2026-11-16

### Fixed

- macOS release builds run on the `macos-latest` runner. The `macos-14` image is no longer available.

## [0.1.0] - 2026-11-16

### Added

- Procedural islands in an endless ocean, streamed in chunks around the player.
- Translucent sea between the islands.
- First-person movement with sprint.
- Jumping and swimming.
- Title, new game (seed), pause and settings menus, with key rebinding.
- Persistent settings file for graphics, controls and audio.
- Pixelate post-process shader with color banding, embedded in the binary.
- Warm sun with cascaded shadows, soft sky and distance fog.
- CI and tagged release builds for Linux, Windows and macOS.
