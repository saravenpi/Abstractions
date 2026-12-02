# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Dodge with `C`: a quick step the way you move, or straight back, that no blow touches for its first 0.3 s. It costs stamina and works only on the ground. Rebind it in Settings, Controls.
- Parry: raise the guard (right mouse) just before a blow lands and it does no harm, and the animal that struck reels and loses its attack. A guard raised earlier blocks most of the blow instead, and only from the side it faces.
- Stamina: swings, dodges and blocks spend it, and it comes back after a short rest. Run it out and the robot is winded and slower until half of it is back, and a block without stamina breaks and lets the whole blow through. The meter shows in the condition corner only while it is not full.
- Animals have poise: enough blows in a few seconds stagger them, which cancels the attack they were making. Heavy animals take more.
- Settings, General, Combat: Relaxed, Normal or Hard. It sets how hard blows land on you, how soon animals stagger and how wide the parry window is.
- Crosshair size and colour in the settings, under General, for players who lose the crosshair against the world. The size goes from 100 to 300 percent in five steps and scales the dot, the ticks of a drawn tool and the hit mark together. The colours are soft white, white, edged white (white with a black edge, which reads over any ground), yellow, cyan, magenta and green. A preview shows the crosshair over a bright sky, water and a dark cave as you change it. The defaults, 100 percent and soft white, are the crosshair as it was.
- The map shows space in 3D. Open it in space, or leave a planet with Backspace: the star, its planets and moons are at their real places on their orbits, with your ship, home, your friends, your pins and the course. Drag to turn the view, drag with the right button or use W A S D to slide it, and zoom with the wheel without a stop from a moon out to the galaxy and the universe, or into a planet down to its flat map. `O` looks from straight above, `P` brings the flat chart back.
- The side panel of the map is one list: the places, where you, home and the ship are with their distances, your pins and the players. One thing is selected at a time, on the map or in the list, and its details and its Go button show under the list. Go and Enter now go to the selected pin. Every key of the map is at the foot of the panel.
- Solar eclipses happen for real. When a moon or a planet passes in front of the star, the body covers its disc, and the sunlight, the glare and the daylight of the sky drop by the share of the disc it hides. At totality the sky goes as dark as night, the stars come out and the corona shows around the star. A moon that passes behind its planet goes dark by the same rule, with a soft edge the width of the star.
- Craftable workbench: place it like a chest, craft every recipe within 5 m of it, and break it with `H` to carry it on. It is saved with the world and shared in multiplayer.
- Worn armor now shows on the robot: every Mineral Plate and Aegis piece is a set of plates on the head, chest, legs or boots in the colour of its mineral, with a cyan trim on shielded pieces, on your own body and on other players.
- Hide backpacks sewn from animal hide in three sizes (hide satchel, hide rucksack, expedition pack) that add one, two or three rows of six slots to the pack and sit on the robot's back, clear of a chestplate and of the wingsuit. A backpack comes off only while its rows are empty, so nothing is ever spilled.
- Mouse drag and drop in the pack and the chest: drag an item between the pack grid, the hotbar, the armor slots and the chest grid to move, merge or swap it, and drag with the right button to carry half a stack. The pack screen now shows the robot itself, turning slowly, with its armor slots beside the body parts they cover, a backpack slot, and its health, shield and armor.
- The pack screen has a backpack slot beside the robot: drop a backpack on it to wear it, and click it or drag it back to the pack to take it off. The robot on the screen wears your armor and your backpack.
- Every ship has two seats: a pilot seat and a passenger seat behind it, under a longer canopy. In multiplayer the first player to board flies and a friend boards the same ship as passenger: the prompt reads "Board as pilot" or "Board as passenger", and says "Both seats are taken." to a third player. The passenger travels with the ship from the ground to orbit, to another star and through a warp, flies nothing, and leaves once the ship has landed. When the pilot leaves, the passenger takes the pilot seat with `J`. Alone, the second seat stays empty.
- Toasts: short messages at the right edge of the screen say what just happened. Picked-up material counts up in one toast ("Flint +1.2 kg"), and a full pack, a stone too hard for the tool, a tool made, armor or a backpack put on, a pin placed or reached, a course set and reached, a new entry in the field guide, a first visit to a planet, a star or a galaxy, a broken part of the robot, a landing that damaged the ship and a friend who joins or leaves each get one. At most three show at once and the rest wait; none shows over a menu. A rare one is larger and has its own sound. Settings, General, Toasts: All, Important (warnings and rare things only) or Off. They replace the pick-up line above the hotbar and the session lines of the banner, which now only names the planet you arrive at.
- The journey: an achievement tree of 42 nodes on four branches (survive, creatures, fly, friends) that grow from the landing, on its own screen behind `P`. A chain of 15 quest steps walks the first hour along it, from the first stone to the first orbit, and the current step shows as a line on the HUD with its key. Nothing is required: `X` on the journey screen skips a step and `H` hides the line. The journey is saved with each world, and a world from before it is credited with what it already holds.

- The home base is a house you can enter. A habitat 14 m long and 9 m deep stands on a foundation, with thick walls, windows you see through, a roof you can stand on and a sliding door at the top of a ramp. `F` opens and closes the door from either side ("Open door", "Close door"). The leaf takes about a second and a half to slide, blocks the doorway while it is shut, and moves only when a player uses it: walking up to it never opens it, it stays as it was left, and it waits rather than shut on a robot standing in the doorway. In multiplayer every player sees the same door. Inside are three rooms: the workshop bay with the workbench, shelves and a machine, the hall with lockers and a console under a window that looks to the landing pad, and the repair bay.
- A repair station in the repair bay of the habitat. Stand in its cradle, under the gantry, and press `F` ("Repair"): every part of the robot mends over a few seconds, the lights of the station brighten while it works, and the condition readout follows. It stops when the robot is whole, when you step out, or on `F` again ("Stop repair"). It costs nothing.
- The yard of the base: a mast with the beacon, a dish and aerials, three solar panels cabled to the habitat, a water tank and a fuel tank by the pad, lamps on posts along the path that light at night, and crates of supplies.
- Settings, Graphics, Grass density: Low, Medium or High. Medium stands 60 blades a square metre near you, where 0.13 stood 50, with a fifth fewer triangles; High stands 100 and Low 30, and Low also thins the far grass.

- Forests. On living worlds with trees, forests now cover whole regions: their edges thin out over about 150 m of woodland, glades open inside them, and they follow the climate: boreal forests of needle trees in the cold, broadleaf forests in mild air, tall close rainforests where it is warm and wet, and open dry woodland where it is dry. None grows on frozen, dry, airless or dead worlds, on steep slopes, on the shore or within about 40 m of the home base, and lone trees stay at least 20 m from it. Trunks in a forest always leave at least 1.4 m to walk between them, and shrubs grow thicker under the trees.
- More kinds of land. A living world now has 33 named places instead of six biomes: rainforest, savanna, mangrove, forest, woodland, grassland, steppe, shrubland, dunes, badlands, salt flat, cold desert, boreal forest, tundra, alpine meadow and marsh, with beach, sea cliff, bare rock and glacier on the shores and heights. Desert, ice, molten and airless worlds have their own: dunes and salt flats, ice sheet and blue ice, ash and lava fields, dust plains, dark basin floors and pale highlands. Each place follows from the climate there: the heat of the summer, the wetness, the distance from the sea, the slope, the rain shadow of a range and the side of a hill that faces the sun.
- The borders between kinds of land are gradients: the colour of the ground blends from one to the next over the width of the climate change, with no line.
- Small life around you. Swarms of midges hang in the air at dusk, flutterers visit flowers by day, glows flash at night in wet or warm places and in caves, crawlers walk the ground, striders skate on shallows and rivers, and flies gather on a carcass half a minute after it falls. How many come depends on warmth, rain, plants, the hour, the season and the height. Barren, frozen and airless worlds have none. They scatter when the robot comes close, circle lamps at night, and hide from rain and strong wind. Each planet colours them after its own small animals. Players standing together see the same groups in the same places. A quiet insect song joins the ambience where they are many: it trills at night and buzzes by day.
- A "Small life" setting at the end of the General tab: Full, Few or Off. Few draws half the groups, and every group seen at Few is also seen at Full.
- A Weapons tab full of arms. Ten hand weapons are made at the workshop from sticks and the best head mineral in the pack: knife, sword, greatsword, glaive, axe, spear, javelin, hammer, maul and club. Stone heads (flint, basalt, obsidian, quartz, jade) make the first tier, metal ores the second and alien ores (corundum, tungsten, osmium, carbide, lonsdaleite) the third. Each one's weight, reach, swing and blow follow from its build on the world it is used on, as for any tool.
- Three new shapes of hand weapon: the two-handed greatsword with its long hilt, crossguard and ricasso, the glaive with a blade and a hook on a 1.3 m haft, and the maul with a wide block head on a thick haft.
- Five new guns at the workshop: a double-barrelled shotgun (two shells of eight pellets, deadly close), a burst carbine (twelve rounds, three per pull), a charge beam (hold to charge, release to fire a near-straight bolt; it loads crystal cells of quartz, amethyst, corundum, moissanite or lonsdaleite), a launcher (lobs one brimstone shell that bursts on impact and strikes every animal within 3.5 m) and a recurve bow (silent; draw longer for a faster arrow; it shoots sticks). Each has its own look, recoil, spread, reload and zoom.
- Animals fight smarter. A pack takes turns: one animal attacks while the others circle you on a ring, step in to feint and back off, and the one that just attacked backs away before its next turn. An animal picks among the moves its body has instead of always the same one, and stops turning toward you late in its wind-up: step aside at the last moment and the blow goes where you stood. Its feet are planted while it winds up and strikes, so it no longer slides into you. Three new moves: a quick snap of small animals, a rake that strikes twice, and a grab of large hunters and of the largest animal that pulls you in.
- The largest animal of a planet is a real fight. It strings its attacks into combos of two or three, picked by where you stand (in front, behind, in reach of its charge or of its spit) and never the same twice running, with an uneven rhythm: a stomp after a dodged charge, a sweep that covers the side you rolled to, a second blow that lands late. Its later blows aim where you were running. It winds up in 0.45 to 0.7 s, its stomp in up to 1 s, where it took 2 to 2.6 s; it runs up to about 10 m/s and turns twice as fast; it closes on you when you back off instead of waiting. After the last attack of a combo it rests 1.2 to 2 s: the opening to strike back. Below half its health it waits less between combos and gains longer combos and the grab. The Combat setting stretches its wind-ups on Relaxed and shortens them on Hard.
- Weapons fight in combos. Each weapon family (knife, sword, greatsword, spear, axe, hammer, twin blades) has a string of three light blows: click again while the tool comes back and the next blow comes from the other side, and the third one finishes the string. Clicks made a little early are kept for the moment the string allows them. Hold the button past the wind-up for a heavy blow: the robot coils deeper and steps further in, and recovers longer. A click at a run lunges, and a click high in a jump or a fall plunges overhead.
- The robot holds its guns with its arms. A pistol is held out in the right hand and a rifle at the hip in both; aiming raises the rifle stock to the cheek or brings both hands to the pistol at eye height, the arms follow the look up and down, a shot kicks the hands and the chest back, and a reload drops the gun to the chest while the free hand goes to the belt and back. Other players see a friend hold a gun at the hip.
- Hits read on the body that takes them. The robot flinches its chest and head away from a light blow, reels with its arms flung out from a heavy one or a broken guard, and is knocked down by a crushing one and gets up again; a dodge ducks it low with the arms swept back, a parry snaps the chest up into the blade. Animals flinch, stagger back on their legs or buckle to the ground by the weight of the blow and the side it came from. The struck body holds its hit pose while the hitstop lasts.
- The camera feels a fight. A blow you deal or take shakes the view by its weight, a heavy one narrows the view for a moment, and the new "Screen shake" setting (Off, Low, Full; Low by default) scales every shake. The middle mouse locks the view softly on the animal nearest the middle of the screen; the mouse still turns freely, and a flick, the button again or the animal dying lets go.
- Fights look like anime fights. A blow that lands leaves a bold star of spikes with sparks thrown out of what it struck, in the colour of the blow: white for a slash, four long spikes for a thrust, orange for a blunt blow or a blast, red for a bite, three slashes for claws, green for spit. A heavy blow adds a ring of shock, a crushing blow, a parry and a kill a short white flash, a blast and a crushing blunt blow a ring laid on the ground. A blow on a guard leaves a cold white mark. A dodge leaves speed lines behind the robot, and an animal or a boss that winds up a heavy blow shows a red glint over its body first. Animal fights among themselves look the same.
- A swung tool leaves a brighter smear while the blow is live, more for a heavy blow, and the leading edge of its trail glows.
- Heavy animals raise dust where they step, more the heavier they are. A boss stomp lays a ring of dust on the ground, opens cracks that fade, and throws chunks of the ground. The globs of a boss spit glow, trail a streak of themselves and splash in a star and a ring where they land.
- A "Flashes" setting at the end of the Motion section of the Accessibility tab: Full or Reduced. Reduced draws no white flash over the picture in a fight and dims the marks of blows. Full never flashes more than three times a second.
- The habitat is furnished and lived in. The workshop bay has a pegboard of tools, a task lamp and a part in the vise on the bench, bins of parts under it, a stool and a marked work zone. The hall has a galley with a counter, a sink, a water dispenser and mugs, a radio on the console, a round table with a stool, and a grow rack of planters under their lights beside the door. The repair bay has crates of spare parts under the window, and a rest corner with a blanket on the couch, a shelf, a reading lamp, a rug and a potted plant. Pipes and a cable tray run under the ceiling, and yellow guide lines on the floor lead from the door to the workbench and to the repair station. Every room keeps a path at least 1.2 m wide.
- Settings, Accessibility, Outline: Off, Subtle or Strong. The thing you aim at and can use gets a thin, soft white halo about one game pixel wide at Subtle and two at Strong, at any distance. Off keeps only the prompt line.
- Animals cry out when they are hurt and bark when they attack. A blow that lands draws one cry from the animal it struck: a yelp for a light blow, a scream for a heavy one, a long rough roar for a crushing one, and one cry for a burst of pellets. An animal that winds up an attack barks, or roars before a heavy one, so you hear it coming. Screams buzz with the fast roughness of a real scream, and flyers screech.
- Big animals are loud and deep. An animal of a few tonnes is louder beside you than a small one, rumbles with a low tone an octave under its voice, and is heard past the usual earshot; its call grows duller with distance.
- Impact sounds. Every blow sounds by its kind and by what it struck: a blade hisses and rings off a plate, a club thuds deep, a bite crunches twice, claws rake three times, spit slaps wet. Heavy blows add a low thump and crushing ones a deeper one; a blocked blow clanks on the guard, a broken guard cracks, and a kill ends in a heavy fall. Parries clang and ring, dodges swish. Gunshots roll on in a far report heard from much farther than the shot, the rifle throws a casing that bounces three times, and reloads sound in the hands: a bolt worked, a ramrod, a round seated. A knapped stone cracks and throws grit, a tool too soft for it clanks off, digging crunches and an axe thocks into wood. Big animals shake the ground: low footfalls, a stomp that booms with a tail that rolls out with the ring of dust, a charge that breaks into a run, a spit that leaves with a hork. A harder blow or a heavier animal is heard farther, and no two repeats of a sound are the same.
- Six kinds of cave, each from the ground it opens in. Karst caves in wet ground wind down to a tall pale chamber with columns where stalactites met stalagmites. Lava tubes on volcanoes, lava fields and molten or airless basin floors run long, wide and low in black rock under a dim ember light. Ice caves where it freezes have blue walls hung with long icicles and a cool bright light. Sea caves cut level into coastal cliffs and stay above the sea. Crevices in steep or bare dry rock are slots far taller than wide. Crystal grottos keep the cave the game first had.
- Cave mouths open where the ground allows: in the side of a steep slope under an overhanging brow, with the way in running into the hill; under a rock arch on a middling slope; or as a sinkhole ringed with rubble on fairly flat ground, for karst, lava tube skylights and ice shafts only. A cell no longer opens a hole in flat ground for any other kind.
- Big animals walk heavy. An animal of a tonne or more no longer gallops: it keeps two feet on the ground at every speed, as elephants do. From 50 kg up, its body sinks a little on each footfall, more the heavier it is. Six-legged animals walk in a ripple from back to front and switch to a tripod as they speed up.
- Special rounds, made at the workshop in the Weapons tab from the parts of animals, wood and stones. Piercing rounds (a horn, antler or shell tip over a hard stone) go through shell, bone and crystal, and through an animal under 40 kg, but tear less flesh. Explosive rounds (two brimstone powders in a metal casing) burst where they stop, raise dust and hurt every animal and every robot near, yours too. Poison rounds (a gland) drain a living body for 14 s and slow it, but do nothing to shell, crystal, a venomous animal or a robot. Fire rounds (resin or gland oil with charcoal) burn fast, best on resin and fibre. Sleep rounds (a gland steeped with bark) slow an animal and calm it. Shock rounds (quartz or amethyst on copper) stop an animal for a moment, best on wet bodies. The pistol, rifle, carbine and bow take every kind and the shotgun all but explosive; the launcher fires poison, fire and shock shells, and the charge beam shock cells. Each kind is its own item in the pack with its own icon, and a slot holds fewer of them than of plain rounds.
- `Y` picks the next kind of round the pack holds for the held gun and reloads it with that kind; the rounds of the old kind go back to the pack. The line beside the hotbar names the rounds loaded, and the ones that come next when they differ. Tracers, impact flecks, blow marks and impact sounds follow the kind.
- Poisoned animals drip green, burning ones throw orange flecks, sleeping ones shed violet motes and stunned ones spark. In multiplayer every player sees the same ailments.
- Animals give glands when carved with a pointed tool.
- The HUD shows where a blow came from. A soft arc at the edge of the screen points at the attacker, larger and stronger for a heavier blow, red for harm taken and dim white for a blocked or parried one, and fades in a second; a dodged blow shows none. A heavy blow that takes integrity reddens the edges for a moment, the edges stay faintly red and breathe slowly under a quarter of integrity until you are mended, and a breaking shield cracks white across the corners. Settings, Accessibility, Hit indicators: Off, Subtle or Full. With Flashes on Reduced no red pulse covers the screen and the arcs stay.

### Changed

- Blows land where they look like they land. A swing now follows the arc of the blade, cut into small steps, so a fast swing hits what it passed through even at a low frame rate, and a blade that stops a hand short of a body misses. Animal bites and claws meet the drawn plates of the robot, not a fat capsule around it.
- The pause on a hit is 4, 7 or 11 frames by the weight of the blow, and half as long on a blocked one.
- Text of two sizes on one line now stands on one baseline everywhere: the name and the kind of an animal in the field guide, a tool and its kind in the workshop, Continue and the name of its world, the key beside Go on the map. Every line of text has a fixed height on the 4 pixel grid, so lists and cards are a little taller than before.
- Animals wear real coverings instead of a flat colour. Fur is layers of clumps that break the outline, longer in the cold, with a mane, a crest or a belly skirt on some species. Scales lie in overlapping rows with bright edges and dark gaps, with saddles across the back. Bare skin folds at the joints and along the neck and is blotched. Every hide has a darker back and a paler belly, and an animal keeps the same colours and marks when it goes from its far look to its near one.
- The title screen shows two sunset pictures of the game behind the main menu and the menus opened from it: the robot and its companion on a dune under the setting sun, and the sea at dusk from the cockpit. They replace the daytime picture. Each fills the window at any shape without being stretched, with pixels as sharp as in the game, and holds still: the slow drift is gone, since it made sharp pixels crawl. One fades into the other every twelve seconds. Reduce motion still shortens the fade. The pictures are never shown over a world.
- On the wingsuit the forward key now pushes the nose down as hard as the back key pulls it up, about three times faster than before, and both keys answer about a fifth faster at speed. A held dive is near the vertical in about two seconds and still never passes it.
- Far terrain now slides smoothly between levels of detail as you climb away from a planet or come back down: each piece of ground blends its shape, light and colour into the coarser one with distance, where it used to jump from one size of polygon to the next.
- Animals near the robot are drawn with smooth bodies and real anatomy: eyeballs with an iris and a pupil shaped by their diet under lids, placed forward on hunters and on the sides of grazers; curved, ridged horns and branching antlers; jaws with teeth, gums and a tongue, hooked beaks, lips and nostrils; and fur, scales, bare skin, shell or horn as surface relief picked from their tissue and climate. Far animals keep their plain meshes.
- Crafting needs a station: the workshop under the canopy of the home base, or a placed workbench. The interact key opens the workshop there. Away from both, the hands still make planks, sticks, charcoal, torches, the workbench itself, and tools with a head of stone, bone or wood; any other recipe says a workshop or a workbench is needed.
- Multiplayer protocol 8: a workbench is a new kind of placed prop, so a 0.14 game and a 0.13 server or game cannot play together. Worlds saved by 0.13 load unchanged.
- Multiplayer protocol 8: the vitals record carries what each robot wears. Clients and servers on protocol 7 no longer connect.
- Plants look real up close. Within about 40 m, trees, palms, bamboo, cacti, bushes, rosettes and capped stalks trade their faceted shapes for round tapering trunks with a root flare and bark in relief (furrowed, plated, smooth or ringed by species), boughs that fork by a rule of their habit, and leaves drawn as twigs of veined leaves, boughs of needles, fronds and straps that shade as one crown, vary in colour and let the light through. Flowers have petals in whorls and fruit hangs under them. Far plants are drawn as before.
- Grass near the robot bends along its length and narrows to a point, with a fold along its midrib, and each blade has its own lean and shade of green. Flowers of the ground cover are built by rule: a bowed stem, two leaves at the foot, petals in whorls by species and a centre disc. The leaves of near trees sway in the same wind as the grass; trunks stand still.
- The interface has a new look and no blue: black and white frosted glass. Buttons are pills, and the main action of a screen (Play, Create, Join, Craft) is a filled white pill with dark text. The row under the pointer, the row with the keyboard focus, the chosen row and a pressed button are each a stronger white fill, so they can be told apart without colour. The course is white and is recognised by its rocket icon on the compass, the map and the charts; pins stay yellow and friends keep their colours. Menus over the game darken it a little more, so text stays readable over a bright sky, and HUD text has a stronger shadow. The shield bar is white.
- The robot condition readout at the bottom left is plain HUD: the box, the border and the small coloured text are gone. A figure of the ten body parts fills by health, in white, in the warning colour under half and the danger colour under a quarter. Under it a line names the worst part in words once it is under half ("Left arm 22 %"), with a danger icon under a quarter, then "Shield" with a meter and "Recharging" while it refills, then "Armor 82 %". It shows nothing while the body is whole and the shield full.
- The boss life bar is plain HUD: the gold frame, the dark fill behind it and the "PHASE II" badge are gone. It shows the name, a thin white meter of its health with the health just lost trailing behind in a fainter white, "Wounded" in words under half, and the attack it winds up in the warning colour. It sits under the compass and no longer over it.
- A calmer HUD on foot: the top left corner is empty most of the time. The coordinates line no longer shows on foot, swimming or gliding; it stays in the ship in the air, and the map still gives your place. The temperature and weather line shows for six seconds when the weather changes, when you arrive in the air of a planet and when the ship touches down, then fades. It stays for as long as a storm or blowing dust lasts, with the word in the warning colour.
- The static of a hurt head is safer for players sensitive to flashes. The dropout that blacks the whole view used to cut in and out up to nine times a second; it now starts or ends at most twice a second, so a dropout lasts half a second or more. With Reduce motion on, the static is calm: the noise changes twice a second, half the bars show at half the opacity, and a dropout fades in and out over half a second and starts at most once a second. Nothing flashes, and a hurt head still shows.
- No key is typed into a sentence any more: every key the prompt, the pack and the workshop show is named as your keyboard layout prints it. A thing with two actions shows two hints side by side on the prompt line: "Open chest" with the interact key and "Break" with the strike key, or "Leave the ship" and "Take the pilot seat". The details of a gun, a bullet, a backpack, armor and a placeable item end with a row of key hints, and an empty pack or workshop shows the key that gathers under its words.
- The workshop list says what a recipe lacks: "Needs 2 flint" in place of "Missing", "Can make 4" in place of "Ready (4)", each with an icon, so a colour no longer tells them apart. Recipes and tools share one word for the deed: the buttons read "Make", "Make 5" and "Make all (12)", and the note reads "Made 4 Wood Planks." The key that takes the next ore is shown on its button.
- The footer of the pack, the workshop and the chest lists everything you can do there, the mouse included: "Move Drag", "Half Right drag", "Split Right click", "To hotbar Shift click", "Wear Click", and in the chest "Send across Shift click". The legend wraps to a second line on a narrow window. The sentences under the pack grid, under the robot and under the chest are gone. On the Workshop tab the legend follows the list shown: an intent and a tool, or a category and a recipe. The chest reads "Chest storage", "Pack and hotbar" and "Quick stack".
- The main menu, the pause screen and the players list share the layout of the other pages: a title, the content, and a footer with the keys. The pause screen shows the controls of where you are, on foot or in the ship, beside its entries. The settings have an Accessibility tab that gathers interface size, the crosshair, markers, reduce motion, head bob, speed effects, hitstop, field of view and mono sound, and every setting says what it does on the line under the rows while it has the focus.

- The home base is about twice as large: it keeps 45 m of ground around its centre, where it kept 32 m. The landing pad is 20 m wide, where it was 16 m, with a ring and an arrow that show where the ship stands and which way its nose points, and lights along its edges. The station by the pad is a larger canopy with a roof of solar cells over the charging dock. The path runs from the ramp of the habitat round its east end to the pad. The house icon of the compass and the map sits over the roof of the habitat. In a world saved before this version the base may stand some way from where it stood, on the same planet: the larger base asks for flatter ground under the habitat, and the site is worked out again from the seed.
- The robot no longer mends by standing near the base. The circle of 18 m around the base centre that mended every part is gone: use the repair station in the habitat. The toast of a broken part now says "Repair it at the repair station of the home base".
- The workshop of the base is the workbench in the workshop bay of the habitat, where it was the bench under the canopy. The interact key opens it within 6 m of the bench, as before.
- Rain, snow, dust and falling leaves stop at the roof and the walls of the habitat, and no grass grows under it. No cave opens within 24 m of it.
- Multiplayer protocol 8: the door of the home base is a new message between the game and the server. A 0.14 game and a server built before this change do not share the door.
- Animals look where they go. Each one weighs twelve ways around it a few times a second and takes the best one that is safe: it goes round rocks, trees, the base and other animals instead of pushing against them, walks along a cliff or a shore instead of over it, keeps out of water deeper than it wades, and keeps clear of cave mouths. A fleeing animal still runs away from you, by the nearest way that does not end in a fall. Heavy animals turn slowly and light ones fast. An animal that makes no headway tries one side, then the other, then backs off, then gives up and rests before it tries again. Swimmers keep between the bed and the surface. Animals far from every player think less often, so the cost stays what it was.
- An animal that loses sight, sound and scent of you remembers where it last sensed you: a hunter goes to that place and searches it, and a grazer keeps fleeing from it, until its awareness runs out.
- Animals see with eyes. A hunter sees over 200 degrees in front of it, every other animal over 300, and none sees what is right behind it: you can come up on an animal from behind if it does not hear or smell you. Animals of the day see about a third as far on a dark night, animals of dawn and dusk a little less far, and animals of the night as far as by day.
- Animals have a flight distance. A small plant eater flees from about 50 m, a heavy one from nearer, a scavenger from nearer still and a hunter from nearest; farther off, an alarmed animal only watches you. One that is hurt or was struck flees from any distance.
- An animal that stands its ground warns first: it faces you and calls, and attacks only if you stay close for three seconds. Back off and it stops.
- Animals hear shots. A shot is heard from about 240 m, far beyond the sound of steps, and the animals that hear it turn wary or flee.
- In multiplayer the largest animal of a planet makes the same attack for every player at the same moment: the stomp, the charge and the spit, with the same wind-up, aimed at the same player. The player who sees the animal first decides its attacks, and an attack that has begun finishes even if that player leaves. Each player is struck by what they see on their own screen.
- In multiplayer an animal that leaves one player's view is handed to the player who still sees it at once, without the pause it had before, and animals far from every other player are sent three times a second instead of ten.
- Trees are taller and fuller. Forest trees on a world like Earth stand about 10 to 40 m tall, with rare giants among the old ones; most trees are grown, with saplings in the gaps, so a new world starts with mature forests. Trees grow shorter and stouter under strong gravity and in wind, taller under weak gravity, and lower where water is short. Trunks thicken with height and crowns widen with it. Some species have dense crowns: leaves in clumps round a dark inner mass that hides the sky, with a broken leafy outline; dense conifers carry more needles round a dark core and dense palms more fronds. Tall trees wear their detailed look from farther away, up to 64 m, and felling a big tree gives more logs, up to 16 more for a giant.
- Grass looks like a field from near and far. Blades grow in clumps that lean one way, stand about as tall and share a shade, and the ground cover follows the climate: tall prairie on meadows and in the tropics, short turf in forests and groves, moss where it is cold, sparse arching tussocks where it is dry and reeds along the water. As the blades thin out with the distance they take the colour, the light and the slope of the ground under them, so the end of the grass shows no ring, and the carpet beyond drifts slowly in tone. Gusts of wind roll over the field: the blades lean further and the carpet brightens where a gust passes, the same waves running on from your feet to the horizon. Grass now follows the season, gold in autumn and white under snow, like the ground.
- On planets of real size the tree line, bare rock and lasting snow now stand where the summer is cold enough, from the lapse rate of the air: high near the equator and low near the poles. Before, they stood at fixed heights of 30, 38 and 56 m above the sea, so the high plains inside the continents were painted as rock and snow. Small worlds keep their old heights.
- The map and the planet seen from orbit paint the same kinds of land as the ground underfoot.
- Living worlds have more small animals, and you meet them more often. More species are built on a shell or as a swarm. Shelled species no longer grow into plant-eating giants, and swarms are never rebuilt on a skeleton. Swarms travel in groups of 6 to 16 instead of 20 to 60, so one swarm no longer fills every animal slot near you. Small species live in more groups per square kilometre. Animals shorter than 30 cm are drawn within 60 m of you, so their slots go to the ones near enough to see.
- The main menu shows the name of the game big in the bottom right corner with nothing behind it, and the version in the top left.
- The boss bar no longer names the attack the boss is winding up: its body shows it.
- Mountains read like mountains: bare rock comes out on steep faces and fades in above the rock line instead of starting at one height, pale scree lies at the foot of crags at its natural angle, snow keeps to ledges and hollows near the snow line and slides off the faces, and the sea darkens the wet foot of a beach. Wide plains change value a little over a few kilometres instead of reading as one flat paint.
- Rivers run in valleys: the ground around a river is pressed into a flat floor at the height of its water with gentle sides, up to 8 m deep and fading out 48 m from its middle, instead of a narrow slot cut into the hills. Bases, plants and creatures near rivers stand on the new ground.
- Forests are darker and less green from the air, and grassland a little warmer, so woods, open grass, dry ground and sand stand apart as masses of value instead of one bright green.
- Multiplayer protocol 8: an attack of an animal carries the number of its move, 0 to 8. The six attacks from before keep their numbers 0 to 5; the snap, the rake and the grab are 6, 7 and 8. A game from before this change plays a told snap, rake or grab as nothing.
- A new game starts inside the habitat, standing on the round pad of the repair station with the door shut, looking through the passage into the hall. The pad is now round, with a hazard ring and lights that brighten while it mends you. After a fall the spare body wakes there too. In multiplayer a player who wakes while another stands on the pad wakes beside it, or inside the door. Saved games still resume where you were.
- You use things by aiming at them. The crosshair picks the nearest thing you can use within about 2.5 m of the robot, and never one behind a wall: the workbench of the habitat, a placed workbench or chest, the door, the repair station, things on the ground, a thrown javelin, a carcass to cut and the landed ship (about 3.5 m). The distance zones are gone: the workshop no longer opens from outside the habitat through its west wall, and a placed workbench no longer works from 5 m away. Repair still needs the robot in the cradle, aimed at the station.
- Caves sit at new places in every world, opened at the steepest open spot of their area, with new shapes. Worlds saved before still load: a robot saved inside an old cave is set on the ground above it.
- Cave walls and floors are smooth: the rock swells in wide bumps with no spikes or facets, the floor is a flat walkable trough, and every tunnel and alcove ends in a rounded dome instead of a flat cap. Tunnels open into rooms along the way, taller and wider by kind: karst rooms with columns, stalactites and stalagmites, lava tubes with a bench along one wall, ice caves with smooth blue walls and icicles, tall crevice rooms, and a glowing tide pool in the chamber of a sea cave. Side alcoves now open through the wall into their passage.

### Fixed

- The leaves of a near tree no longer vanish for good after the ground they stand on fades in, which left bare branches with the sky showing through the crown.
- Pine needles and fronds stay as full a few metres away as up close, instead of thinning into sparse specks, and broad leaves no longer swell into blobs: every smaller level of the leaf picture keeps the share of each leaf that is drawn.
- A robot with a hurt leg no longer walks tilted. The limp rolled the whole body, feet included, up to 7 degrees toward the sound leg for as long as the leg stayed hurt; the hurt leg now takes a shorter stride and the hips dip, and the body stays upright.
- The largest animal of a planet no longer appears several times. When it was a scavenger, it also came to every carcass as a visitor, up to three copies 25 seconds apart, all at the same spot and none of which could die. It now lives only in its own herd, and one of it is drawn at a time.
- Words of different sizes that share a line now stand on one baseline: "Continue" and the name of its world on the main menu, the status beside the title of every page (Worlds, Players, Paused, Journey, the workshop), the Tab key beside the Pack and Workshop tabs, the name and the kind of a tool card, and Go with its key on the map. The value of a slider is the size of its name, and the N of the map is level with the path beside it.
- Parts of an animal no longer hang in the air beside it. Feelers, horns and mandibles, beaks, ear frills, the eyes of slimes and the tentacles of jellies sat beside the body on some species, most of all on round heads and narrow snouts; every part is now rooted inside the part it grows from, from afar and up close. An animal that is hit moves whole instead of having the part hit pulled a quarter of its length out of its socket. Eyes stay on a slime that squashes. Cutting a part off a carcass takes what hangs on it too, each piece into the pack, so a cut neck no longer leaves the head floating.
- Near plants hold together: flowers sit on their branch tips and on their fruit instead of a hand above them, caps stay centred on a leaning stalk, willow strands hang on a twig, conifer needles start on the branch, and the top of a broad trunk is closed.
- The sun no longer shows a black centre. A planet or a moon that passed between you and the star, its night side toward you, was drawn as a black dot at least a pixel wide, most of the width of the star, for as long as it crossed the disc. A body that shows its night side is now drawn at its true size.
- Attacks land only where something you see reaches you. A creature strikes when the part that carries the blow (jaw, horn, paw, tail), as drawn in its pose, touches the robot, and it walks up until its drawn body reaches. The largest animals no longer hit from afar: a stomp sends a ring of dust that follows the ground and strikes where it passes a robot standing on it, a charge strikes what the head end runs into, and globs of spit are aimed, fall with gravity and strike what the ball touches. Creature bodies collide along their drawn length, and hunters close in on their prey before it falls.
- Going underground: the game no longer puts you back on the surface when you walk into a cave or stand in a hole you dug. The ground under you is what you stand on, and a save made in a cave resumes in it. Only a body with nothing under it is still brought back.
- Cave mouths are closed: each mouth is a hole cut in the ground with a full rock wall joined to its rim and a walkable ramp down to the tunnel, so you can no longer see or fall under the map there. No grass or trees stand over the hole, and digging beside a mouth leaves its rim in place.
- The sea is one sea at every distance: the dark disc of water under the player with a lighter sea around it is gone, the far sea keeps the deep blue of the near one, and its waves, foam and glints fade with distance.
- Flying fast over a sea no longer shows the bare sea bed or half-loaded ground where water should be, and deep water no longer turns transparent while the ground under it loads: the sea reads its depth from the height of the planet, not from what is drawn below.
- A placed chest, torch or workbench now breaks with the strike key `H` (the middle mouse button still works) and the prompt names it. The chest comes back as an item with everything it held, so it can be moved. In multiplayer only the player who broke it gets the drops, and armor in the chest goes to that player's pack.
- The chest screen frees the mouse cursor, so both of its grids take clicks and drags, and Escape closes it without opening the pause menu.
- In the chest screen the keys shown on Quick Stack (`Q`) and Sort (`R`) now do what their buttons do.
- Standing on a ship that flies: a robot on the hull, a wing or the roof of a friend's ship in multiplayer is carried by it, through its turns and its climbs, and walks on it as on the ground, where it used to be left behind as the hull slid away under it. What holds it is the grip of its boots: a pilot who accelerates or turns hard slides it along the deck, and the wind of a fast flight in thick air pushes it back and off, from about 170 km/h at sea level at home, while in thin air or in space only the acceleration counts. A robot that jumps, steps off or is blown off keeps the speed of the ship.
- The game no longer freezes during the first climb of a session, about a hundred metres above the ground and again when far ground first comes into view. The shaders a high camera needs are now prepared behind the boot screen, which lasts about half a second longer.
- The largest animal of a planet has no title. It carries the name of its kind and a plain epithet from the same naming as every species: "the dread colossus", "the apex titan", "the iron juggernaut" and "the abyssal stalker" are gone. Its life bar still shows in the fight, and reads "Unknown animal" until its species is in the field guide (seen within 40 m, as for any animal), then the name of its kind. The bar no longer gives its epithet or its length, "PHASE II" reads "Wounded", and the note at its death names it only if you know it.
- The attacks of the largest animals are a stomp, a charge and a spit, and the body shows each before it hurts. It rears and brings its forefeet down, and only a robot under a forefoot as it falls is struck. It lowers its head and scrapes one forefoot, then runs: it gains speed and turns only as fast as its feet grip, so a step to the side avoids it, and it strikes with its head end once. It opens its mouth and swells with a breath, then throws globs from its mouth that fly under the gravity and through the air of the planet, stop on the ground or a hill in their way, and are as large as they look. A larger animal winds up for longer, and a body stands still while it winds up and rests.
- The effects of these attacks come from their cause: a stomp throws up clods in the colour of the ground and sends a low ring of that dust along the terrain, which strikes less hard the farther it has run; a charge kicks up dust each stride; a glob lands with a splash in the colour of the spit. Nothing glows unless the gland of the animal does. The dust uses the fixed pool of flecks, and Reduce motion cuts it to a third. An animal growls in its own voice as it winds up.
- A guest on a server keeps the field guide: the animals you met are still named when you leave and join again. Each player's guide stays on their own machine, one per server world. Before, a guest's guide was empty at every join.
- Two servers that run the same seed no longer share one journey on a guest's machine. A journey from before is still read.
- In multiplayer a bite, a swipe or a charge of an animal starts for every player at the same moment: the player who sees the animal first decides its attacks. The globs of a spit fly the same arc on every machine, whatever the frame rate.
- Walking up to or into a cave no longer stutters. The cave is now built in the background, its collider included, and put in the world in one light step; its materials are compiled during the loading screen, so the first look into a mouth compiles nothing; and the game no longer works out every nearby cave again on every frame.
- Animal legs no longer go wild. An animal about 40 m away no longer flickers its legs between two ways of walking. A hit animal flinches from its hips while its feet stay on the ground, instead of sliding its feet along and into it. After an animal is moved without walking, its legs no longer stretch across the ground: each foot is set back under it. Animals that walk far no longer snap their legs, neck and tail back to rest every 120 m. In multiplayer, an animal standing still no longer jitters or spins on the spot, and a small animal no longer races to catch up.
- An animal's legs no longer run into each other. Each foot keeps to its own side of the body and lands behind the foot ahead of it, or beside it when a hind foot reaches past a fore foot. Hind knees bend a little out from the belly. Thick legs under a narrow body stand a little apart, and many-legged animals whose hips sit close together get slimmer legs.
- Crystal animals roll on their real shape. A crystal ball rolls about its centre, turning as far as it goes, and a spiky one rides from spike tip to spike tip instead of driving its spikes into the ground. A crystal block tips over its leading edge instead of hopping and sinking its long side into the ground. Every part stays on top of the ground, on slopes too, and a stopped crystal settles on a face. In multiplayer a rolling crystal no longer jitters or flips round for the other players.
- Cave minerals can be mined. Ore veins run through the walls, floor and roof of every cave in the colours of the planet's own minerals, with crystal clusters and ore lumps on them, more and rarer the deeper the cave; crystals glow. Aim at one and press `H` as at a surface rock: it gives its own ore (cobaltite, corundum, osmium...) instead of basalt, needs the same pick tiers, and stays mined in the world file.
- Cave mouths no longer cut into ground under the sea or drop into a ramp steeper than a body can walk: an arch mouth runs its tunnel into its slope as a cliff mouth does.

## [0.13.0] - 2026-11-25
- Names over animals show only for the one you aim at and the one you fight, so a crowd of small animals no longer buries the view in names.
- The crosshair and the animal names stay on screen while you jump or glide, and the names while you swim.
- Animals with wet, scaled or shelled skin no longer shine like plastic: their sheen is softer and only catches the light on the crests.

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
- No lines are drawn over the view any more. The streaks that crossed the screen in a fixed pattern inside a cloud, the speed lines around the wingsuit and the pale ring that closed in at high speed are gone. A cloud is the real cloud around you: the view whites out as thickly as the cloud field is at your place, with denser and lighter patches of it passing at their places. Near and inside the cloud band its puffs are drawn around the ship at their places, so you fly through them at your real speed: they thicken to a lit white-grey as you go deeper and open in gaps that show the sky and the ground on the way out. A cloud no longer darkens the view: only the cloud above you shades your sun, and the white of the cloud follows the brightness of the scene. In the seat the shake of an entry moves the world, not the cockpit: the canopy, the panel and its screens hold still, and the shake stops while a menu is open. The flight screen shows each legend over its value, so SPD and ALT always show. In cloud and rain drops gather on the canopy: they bead and creep down the glass when you are slow, stream back over it in streaks at speed, and clear a few seconds after you leave the wet air. At night your nav lights, strobes and headlight light the mist around the ship. Speed shows in the ground, the clouds, the rain and the dust passing by, in the shake of the air and in the widening of the view. Options, Controls, Speed effects now scales the shake and the widening only.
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
- Speed you can feel, from real quantities. In the wingsuit the view trembles with the dynamic pressure of the air, so it shakes in thick air at speed and not in thin air. The wind pitch follows the speed and its loudness follows the thinning of the air with height. Wingtip trails brighten in wet air. A ship that passes the speed of sound in dense wet air wraps itself for a moment in a vapour cone. Options, Controls, Speed effects scales the widening of the view, the shake and the speed lines, and turns them off at 0.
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
