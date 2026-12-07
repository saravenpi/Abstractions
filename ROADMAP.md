# Roadmap

Abstractions is a universe you explore as a human in a sealed suit, with a small drone you built for company. This file says what each version adds and in what order. The website shows it at https://abstractions.facile.studio/roadmap/.

## How to read it

- Every version has a status: **released**, **in progress** or **planned**. Planned versions are plans, not promises. Order and scope can change.
- Versions are grouped into five arcs. An arc is a stretch of the game with one aim.
- A released version says when it shipped and what it added. Where it describes a robot, it describes the game as it was then.
- A planned version says, in this order, what it is for, what already exists, the lesson it rests on, what it adds, and the test it must pass in play ("Played, not assumed"). The sources of each lesson are at the end.

How the order was set: from a study of what other exploration games did well and badly (2026-11-20). Space came forward on 2026-12-05. On 2026-12-06 the polish after 0.18 became 0.19, voices came next, real space split into two versions after the belt, and the player became a human: no robot and no quantum link.

## At a glance

| Arc | Version | Name | Status |
| --- | --- | --- | --- |
| Foundations | 0.5 | Islands | released |
| | 0.6 | The universe | released |
| | 0.7 | Flight and feel | released |
| | 0.8 | Physical planets | released |
| | 0.9 | Climate and terrain | released |
| | 0.10 | Multiplayer | released |
| | 0.11 | Living worlds at real size | released |
| Life on the ground | 0.12 | Feel, sound and light | released |
| | 0.13 | Minerals and gear | released |
| | 0.14 | Fights and polish | released |
| | 0.15 | Animals and the workshop | released |
| | 0.16 | One course for the crew | released |
| | 0.17 | Things as they are | released |
| | 0.18 | Tunnels | released |
| | 0.19 | Smooth ground and real night | released |
| Into space | 0.20 | Voices | released |
| | 0.21 | The belt | planned |
| | 0.22 | The sky as it is | planned |
| | 0.23 | Instruments and data | planned |
| | 0.24 | Derelicts | planned |
| | 0.25 | Fitting the ship | planned |
| | 0.26 | A people in space | planned |
| | 0.27 | Their ships | planned |
| Worlds worth crossing | 0.28 | Together | planned |
| | 0.29 | Places worth the trip | planned |
| | 0.30 | Ground you can shape | planned |
| | 0.31 | The thread | planned |
| | 0.32 | Survival and building | planned |
| | 0.33 | Life odds | planned |
| Peoples | 0.34 | Sapient species | planned |
| | 0.35 | Religion and history | planned |
| | 0.36 | Contact | planned |
| | 0.37 | Economy | planned |
| | 0.38 | Geopolitics and conflict | planned |

## The setting

You are a human explorer in a sealed suit whose helmet covers the whole face. You leave the base on your home planet with a small drone you built: your companion, which flies beside you and keeps your log. Your suit needs air, food and water, and death is real.

Nothing carries a message faster than light. The radio travels at light speed, and what you measure far away comes home on disks you carry. The warp drive of your ship is the one thing faster than light.

Everything you see is generated from one seed.

## Rules that hold in every version

How the universe is made:

- Every object's seed comes from its parent's seed and its index. The same universe seed always gives the same universe.
- Nothing is stored except what you changed or discovered.
- Every generator is a pure function with a test that the same seed gives the same result.
- What you see is real. Every light, cloud, creature and landmark is an object that exists at that place, made by physical rules. Nothing is decoration.
- Values come from physics, not from tuning: gravity, day length, air and sizes follow from the planet and its star.
- A level of detail only exists near you. Far things are cheap.
- Only generate what shows up in the world. A trait nobody can see or hear is not generated.
- The game stays smooth. Heavy work runs off the main thread and arrives within a per-frame budget, and every feature lands with a cost test.

How it plays:

- **There is always something in sight worth going to.** You choose where to go because you saw it, not because a marker told you.
- **The trip is part of the game.** Nothing skips the surface of a planet. Walking, gliding and low flight are things you want to do.
- **A difference you can see changes what you can do.** A new planet, creature or material is not only a new look.
- **Size follows speed.** How far apart things are is set from how fast you move there.
- **Every fact has a source.** What you know about a place comes from something you measured there or brought home, and says how sure it is.
- **The companion remembers for you.** Keeping track of what you learned is never the hard part.
- **Friends progress together.** Nothing separates players by power, and a newcomer is useful on the first evening.
- **A few rare things are truly rare.** Most places are quiet so that a find means something.
- **Every version is judged by play.** It ships when the people who play it still wander for hours.

## 0.5: islands

**Status:** released

Released on 2026-11-17.

- An endless seeded archipelago on a flat world, with six biomes.
- Villages with interiors, ruins and camps.
- A sea with reefs and kelp, a day and night cycle, birds, butterflies and fireflies.

## 0.6: the universe

**Status:** released

Released on 2026-11-17. The foundation for everything after it.

- Galaxies on a grid, spiral arms, star classes, solar systems with 2 to 8 planets, generated names.
- True sphere planets you can walk around, with their own gravity, day length and orbit, and the island generator sampled in 3D so a planet has no seams.
- Kodya and the Vereya system: you wake up next to the control container, a small station and a landing pad.
- A ship with Newtonian flight, landing gear, flight assist, working orbits, a warp drive and an autopilot.
- A sky lit by the real star, an atmosphere that fades to black, clouds to fly through, stars and galaxies in their true directions.
- A board computer with the systems and galaxies you discovered, a humanoid robot with a screen face, boot boosters and a wingsuit, a floating companion, generated music and sound, and a black and white interface.

## 0.7: flight and feel

**Status:** released

Released on 2026-11-18, with 0.7.1 the same day.

- A ship steered with the keys, and a flight assist that makes it go where it points.
- Roll and loops on the wingsuit.
- A compass and a map.
- Light derived from the real star.

## 0.8: physical planets

**Status:** released

Released on 2026-11-18, with 0.8.1 the same day. Planets get a kind, and the kind comes from physics.

- A planet record: starlight, air pressure, albedo, greenhouse warming, temperature, water and axial tilt, from the star, the orbit and the seed.
- The habitable zone from the published fit by stellar temperature.
- Six solid classes: ocean, island, desert, ice, lava and barren, each with its own ground, sea level, sky, far view, flight and sound.
- The board computer as a panel beside the running game, with an interactive map and a card per planet, and a minimap.
- 0.8.1: gas giants, moons you can land on, rings, and tidal heating.

## 0.9: climate and terrain

**Status:** released

Released on 2026-11-18.

- A climate field from the planet record: temperature by latitude, altitude and season; moisture from the sea, the wind bands and the slopes.
- Biomes by ordered rules over temperature and moisture.
- Relief from physics, landforms by class (dunes, craters, glaciers, lava flows), rivers traced downhill, weather from the same field, and seasons you can see.
- The structure for multiplayer: the world is the seed plus a log of changes, players act through intents, one clock, a fixed simulation step, stable ids and seeded randomness.

## 0.10: multiplayer

**Status:** released

Released on 2026-11-19, with 0.10.1 the same day.

- Players share one universe, as many as the server allows, with the same seed, clock and discoveries, each with their own robot, ship and companion.
- Open to LAN, a server list with ping, direct connect, passwords, and server keys remembered on first join.
- `abstractions-server` for Linux and Docker, and a public server at space.facile.studio.
- A real cockpit with a seat, dashboard and moving controls.
- Real clouds and weather: one cloud field per planet, seen the same from the ground and from orbit.
- 0.10.1: multiplayer polish, the map with explored ground, waypoints and favourites, the glider rework, step-up, and wing collisions.

## 0.11: living worlds at real size

**Status:** released

Released on 2026-11-21. Planets and the galaxy at their real size, each living planet with life that belongs to it.

- Real scale: planets, stars, orbits and galaxies at their true sizes, gravity from mass and radius (9.81 m/s² on an Earth-like planet), days from each planet's own spin, and warp speeds to match.
- Continents from tectonic plates, mountain ranges where plates meet, and rivers that drain each planet; real air with its own gases and scale height, and moons that form the way real moons do.
- Home is chosen by one rule: a planet where life climbed to skeletons, with seas and land, a mild mean temperature and gravity between 0.7 and 1.3 times 9.81 m/s². You wake on a shore in daylight, with plants and herds around you. A tidally locked home is allowed.
- Life chosen by physics: whether a planet lives and how far life has come, its chemistry, and plants shaped by its climate and its star's light.
- A food web per planet: grazers, hunters, scavengers, pollinators and builders, with herds, nests, young and carcasses.
- Animals act from their needs: they graze, hunt, flee, flock and sleep. Remove the hunters from a valley and the grazers rise, then the plants thin: cascades you can cause.
- Tracks, calls and nests lead you to animals, and the companion's field guide on K fills in as you watch.
- A first step of hunting: animals and the robot have health by part, blows have weight, animals bleed, you carry a pack and make tools, and rocks are quarried by mass.
- A redesigned ship with a working cockpit and real exhaust, a redesigned robot and companion, entry heat, and speed you can feel.
- Light that adapts: exposure and white balance follow the light of the star, one ground colour at every range, and a Lighting quality setting.
- A reworked interface: one Go command, pins in place of waypoints and favourites, a HUD that shows only what applies, and markers on screen.
- A saved place that is never lost: one seat per player on a server, orbits that come back, and a loading screen that always ends.
- Multiplayer protocol 3, save format 3. Worlds made with 0.10 keep opening with 0.10. A 0.10 game cannot join a 0.11 server, and the public server started a new world.

## 0.12: feel, sound and light

**Status:** released

Released on 2026-11-22, with 0.12.1 and 0.12.2 on 2026-11-24.

- Keys follow your keyboard layout, and every key can be rebound and reset.
- The robot wakes with a stone spear and a stone knife. Tools can be put down, thrown, found again by their marker and taken back.
- A swing goes where the crosshair points, the whole body steps into a blow, and a blow stops on what it meets.
- Calm water mirrors the robot, the companion, the ship and nearby animals.
- Clouds have depth, keep their size at any distance and ride the wind, and their shadows move with them.
- Sunrises and sunsets stay golden, and shade is lit by the blue sky.
- The ship flies twice as fast low over a planet, roars like a jet and glows on entry. Home shows from orbit and is two minutes away.
- A sound mix balanced by measurement, footsteps from each foot, and Dynamic range and Mono options.
- 0.12.1 and 0.12.2: shared ships that any player aboard can fly, animals that collide with the base, rocks, ships and each other, animal positions synced in multiplayer, and a lighter pixel filter.

## 0.13: minerals and gear

**Status:** released

Released on 2026-11-25.

- 24 real minerals in six tiers of hardness, from soft sedimentary stone to lonsdaleite. They lie under every solid world, rarer the deeper they are, and a dig takes what lies at its depth.
- Armour for the head, chest, legs and boots: mineral plates and recharging energy shields.
- The first guns, a flintlock pistol and a mineral rifle, with reloading and aiming.
- Chests with 24 slots, torches, and a pack grid with a hotbar of six slots.
- Caves carved into the ground, with glowing plants, deep minerals and cave animals.
- Giant animals up to 48 m, and a boss on each planet with special attacks you can see coming.
- Trees you can fell.
- Multiplayer protocol 7: chests, felled trees, digs, gunshots and packs are the same for every player, and 0.12.2 worlds still open.

## 0.14: fights and polish

**Status:** released

Released on 2026-12-03.

- A real fight: dodge, parry, stamina and poise, lock-on, combos of three blows with heavy, lunge and plunge blows, packs that take turns, and a boss that strings its attacks. A Combat setting: Relaxed, Normal or Hard.
- Ten hand weapons, five new guns, and special rounds made from stones: piercing, explosive, poison, fire, sleep and shock. Every player sees the same ailments.
- A pickaxe for each rung of the mining ladder.
- Hits you can read: the side a blow came from, flinches by weight, marks on hits, screen shake and impact sounds, each with a setting.
- Six kinds of cave from the ground they open in, with smooth walls, rooms by kind, and ore veins mined like the surface.
- The base is a habitat you walk into, with a repair station where you wake.
- 33 kinds of land from the climate, forests that cover whole regions, and small life around you.
- A 3D map of space from a moon out to the universe, and solar eclipses.
- The journey: an achievement tree, and quest steps for the first hour.
- A workbench, backpacks, armour shown on the robot, and a passenger seat in every ship.
- Walking, falling and landing on slopes behave the same at any frame rate, for the robot and for animals.
- Multiplayer protocol 8.

## 0.15: animals and the workshop

**Status:** released

Released on 2026-12-03, with 0.15.1 and 0.15.2 on 2026-12-04.

- Animals with one continuous skin, painted by body region, in many more body shapes, each built on two real donor animals.
- Animals fight with the moves their bodies allow and pick the move that fits where you stand. They can pause a wind-up and feint.
- Guns flash and smoke, and every shot shows where it hit.
- Recipes are learnt by carrying their key material, the hint under a missing ingredient is written for the planet you stand on, and a recipe can be tracked on the HUD.
- The pack has three tabs, Pack, Craft and Recipes, and works like other survival games. The controls on foot follow Minecraft.
- The house of the base is a shelter, and it sounds like a room.
- Multiplayer protocol 9.

## 0.16: one course for the crew

**Status:** released

Released on 2026-12-04.

- Two players in one ship share one course, and a toast says who set it.
- The right mouse button is the one use button.
- Multiplayer protocol 10.

## 0.17: things as they are

**Status:** released

Released on 2026-12-04.

- Every tool, weapon, gun and material has a new model, the same in the hand, on the ground and in the pack.
- Minerals show as what they are: crystals on a bed of rock, cubes of pyrite, nuggets of native metal.
- Tools and weapons are fixed types. The workshop no longer solves a tool from an intent.
- A ship left in the air can be boarded from the ground.

## 0.18: tunnels

**Status:** released

Released on 2026-12-05.

- Tunnels and shafts you dig, with overhangs and a roof you can walk under, the same for every player.
- Block and level digging for flat floors, straight walls and stairs.
- Ore veins run through the planet as bands you can follow by digging, with crystals in the walls.
- Mining has weight: cracks, chunks, hitstop and sound by stone.
- Edges go dull and are dressed again at a workbench.
- A new map, 27 quest steps, and stones listed on the card of each world.
- Multiplayer protocol 11.

## 0.19: smooth ground and real night

**Status:** released

Released on 2026-12-06. It fixes and finishes what 0.18 started, from the owner's test builds.

**The planets first.** Smooth, textured ground, and one seamless level of detail from orbit down to your feet.

### The night, water and caves

- Real darkness: night light is airglow and starlight, the full moon gives about 50 lux, and the eye adapts stop by stop.
- A flashlight you craft, powered by cells you make.
- Realistic water: light fades with depth, coasts are smooth, and the sea is a ball seen from orbit.
- Swimming in first person, with its own sounds.
- Cave mouths and tunnel walls without holes, and caves lit by glowing fungi you can pick.

Known issues in 0.18.2 fixed in 0.19:

- The game can crash during a dive near 1750 m.
- The game freezes for 1.8 s the first time an animal appears.
- The knife misses small animals that stand low.

### Fights and the robot

- While a gun reloads, the prompt says "Reloading" and the slot fills as each round goes in. In 0.18 it kept asking you to reload.
- In first person, the gun moves through the reload and a hand reaches in as the load seats.
- The robot walks with a longer, livelier stride.

### The world and caves

- Every cave room is tall enough to stand in, so nothing pokes through its roof.
- A crystal, plant or stone over ground you dig falls to the new floor instead of floating.
- A cave appears without a stutter.

### Screens and HUD

- The Make button looks like it works, and so do the other main buttons.
- Splitting a stack in a chest works on a small window too.
- The note that says how to learn more recipes is no longer cut off.
- Make, Make 5 and Make all fit on one line.
- The item details show how far a weapon reaches or a gun shoots.
- When your full hand keeps you from boarding a ship, a quiet note says "Free your hand to board".
- The death panel promises only the gear that really waits where you fell.

### Sound

- The first blow after a repair sounds like a hit, not a bump.
- No stray pickup tick when a world opens or when you take stones from a chest.
- The new hurt, repair and mining sounds are tuned by ear in the game.
- A broken or unplugged sound device can no longer fill your disk with the game's log.

### Multiplayer

- A friend's robot is solid. You no longer walk through it.
- Friends see your dodge as you do: the tuck, the turn and the quick get-up.
- A passenger who rejoins is back in the seat, not falling from a ship in orbit.
- When a friend's robot breaks nearby, you hear it power down where it fell and see their name.

### Animals

- Animals stop at cave walls and low rocks, flyers no longer pass into things, and none appears inside a rock or a plant.
- A dead animal lies flat on the ground, head and hips included.
- Long necks flare into the shoulders instead of looking stuck on.
- Horns, tusks and shells get a real surface, and wings let the sky through.
- A large swarm never drops the frame rate.

## 0.20: voices

**Status:** released

Released on 2026-12-07. Arc: into space. Friends play together, and today they cannot hear each other in the game. Voice comes first: it is small, it needs nothing from space, and every version after it is better with it. This version also makes the player what the story now says: a human in a sealed suit.

**The lesson.** Sound needs a medium. In vacuum astronauts talk by radio, and two helmets pressed together carry a voice through the visors. A radio has a narrow band, a squelch and static, and it stops when a planet stands between the two ends. These rules make voice part of the world instead of a lobby feature.

- **A human in a sealed suit.** The helmet covers the whole face: no screen face and no human face. The voice comes from the helmet speaker, and the suit shows what a face would: a light, a gesture, the set of the head.
- **Voice in the air.** You hear a player near you from where they stand. The voice falls with distance and is muffled behind rock. Thin air makes it faint, thick air carries it far and low, and the speed of sound in that air shifts its timbre a little.
- **No sound in vacuum.** On an airless world or in space you hear nobody through the air. Helmets touching, or two players on the same hull, carry a dull version.
- **Voice over the radio.** Band limited to about 300 to 3,400 Hz, compressed, with a squelch click and hiss at each end and static that grows with distance. A planet between the two ends cuts it.
- **Light delay.** Radio travels at the speed of light. Across a planet the delay is nothing. Between planets it is minutes, so a far call is a message, not a conversation.
- **Push to talk by default.** An open microphone is a setting. Each player has a volume and a mute.
- **A cost test per player.** Voice has a bandwidth budget on the server, like every other stream. It uses Opus, the standard voice codec.

**Played, not assumed.** Friends talk in the game instead of in another app, and use the radio on purpose when they split up.

## 0.21: the belt

**Status:** planned

Arc: into space. Asteroid belts and comets, with what the ship needs to work them: a hold, a mining gun and mounts. Heat, mass and the hold are the base of everything that follows in space.

**The lesson.** EVE Online makes fitting a ship a real choice with slots and budgets, and its own makers call its learning curve "a necessary evil". Starfield's ship builder is loved, but you cannot look inside a ship before you pay. A gun with nothing to shoot is a backdrop, so the first gun of the ship is a tool.

- **Belts where physics puts them.** A giant planet's resonances clear gaps in a belt, and a belt with no giant beside it has another shape. Trojans sit 60 degrees ahead of and behind a giant.
- **Three kinds of rock, each useful.** Dark carbon-rich rock holds water and organics, stony rock holds the minerals of 0.13, metal rock is the core of a broken world: iron and nickel in mass.
- **Small asteroids are rubble piles.** Bennu, about 500 m across, is boulders and gravel held by almost no gravity. A shot scatters a rubble pile and barely marks a metal one. A hard jump leaves for good.
- **Comets** whose two tails point the way physics says, and that outgas near their star: ice made easy, and a sight.
- **A ship hold.** Large from the start, shared by the crew, built on the chests that already exist. It is a base on another planet: land by a vein, mine, empty the pack into the ship, mine again.
- **The hold has mass.** Flight is Newtonian, so a full hold accelerates less, brakes earlier and lands heavier. A hold too full to lift off says so before you try: "Too heavy to lift off here: 2.1 t over".
- **Mounts with physical budgets.** A fixed mount is sturdy and aims where the ship points; a turret turns and takes less. Every mount spends mass, power and heat.
- **Heat is the limit.** In vacuum heat leaves only as light: a radiator at 500 K sheds about 3.5 kW per square metre per face, at 1,000 K about 57 kW. A laser held on too long heats the ship, and more radiators weigh more.
- **Cargo bays you craft.** Each bay takes a mount and adds its own mass, so space for cargo is space taken from guns. Insulated and pressurised holds follow.
- **A mining laser,** the first gun of the ship. Diffraction sets its reach: a 1 µm beam from a 1 m mirror makes a spot of about 12 cm at 100 km, ten times wider at ten times the distance. It mines close.
- **A collector** brings the drifting chunks into the hold, as the magnet of the pack draws heaps on the ground.
- **See before you build.** The workshop shows the mass, heat and power of a fitting before it is made.

**Played, not assumed.** A player flies to a belt for a metal the home world lacks, and comes back with a hold that changed how the ship lands.

## 0.22: the sky as it is

**Status:** planned

Arc: into space. Real space, first planned for 0.14, in two versions: what is out there (this one), and how you learn it (0.23). Space is beautiful because of what is in it. Every object below comes from physical rules and is a place you can fly to. Nothing is painted.

**The lesson.** Elite Dangerous builds its galaxy from the top down: a disc of gas and dust around each star, planets that grow from it over simulated time, and terrain driven by what each planet is made of and how hot it is inside. When its Odyssey update blended ready-made terrain types instead, players reported tiles that repeat. A new sight that changes nothing in play is read as a backdrop, so each object below changes how you fly or what you can do there.

- **Planets that form.** A disc per star from the metals and age of its region of the galaxy, a snow line, rock and iron inside it, ice and gas outside it, giants that migrate. Each planet gets a core share, a density, an inner heat and an age.
- **Ground that tells its age.** Old, cold and airless worlds are covered in craters. Hot and young ones are resurfaced by lava. Plates move only on large, wet worlds. Without air and liquid, sharp relief stays sharp for billions of years.
- **Planet kinds from 7 to about 19.** Iron worlds, carbon worlds, super-Earths, mini-Neptunes, ice giants, hot Jupiters, stripped cores, lava ocean worlds with a molten day side, eyeball worlds with one open sea under a fixed sun, steam worlds like Venus, methane worlds like Titan, moons with an ocean under the ice and geysers, rogue worlds with no star. Each kind changes what you can do there.
- **Systems like the ones we found.** Double and triple stars with two shadows, metal-rich stars with more giants toward the galaxy core, red dwarfs crowded with small close worlds, giants that cleared their inner system, planets in resonant chains.
- **Stars that live and die.** Giants, white dwarfs, neutron stars and black holes from mass and age. Brown dwarfs that glow only in infrared. Supernovae and their expanding remnants. Pulsars flashing at their real spin, with a beam you can fly through.
- **Black holes** at every galaxy centre and from dead stars, bending the light behind them, with a glowing disc only when something feeds them. Their pull is real, an orbit near one is a piece of flying, and time runs slower close to them.
- **Nebulae** from the real gas of the arms: red and teal glow around young hot stars, blue dust lit by nearby stars, dark clouds that hide what is behind them, shells around dying stars.
- **Star clusters,** young and blue in the arms, old and gold in the halo, with a night sky to match on their planets.
- **Kuiper belts and far comet clouds,** beyond the belts and comets of 0.21.
- **Light from physics.** Star colours from their heat, stars reddened behind dust, zodiacal light after sunset, aurorae where a magnetic field meets the stellar wind, the green airglow on the night limb, planetshine on a moon's dark side, the shadow of a planet on its rings.
- **A hard frame budget:** all of space together costs at most 1 ms of GPU time.
- **A new universe.** These rules change every seed. The public server starts a new world, and the home rule is tested over many seeds.

**Played, not assumed.** Players go out of their way to reach an object they first saw as a dot in the sky.

## 0.23: instruments and data

**Status:** planned

Arc: into space. What you know about a place now has a source. Arriving no longer reveals a planet's whole record: you measure it, and you bring the measurement home.

**The lesson.** In Elite Dangerous a scanner screen stands in for the flight, and an explorer wrote that strange planets "now appear all the same". Kerbal Space Program makes transmitted science worth less than science carried home. The scout of Outer Wilds is a camera you launch: it shows a place and never marks a reward. Real probes are the model for ours: Venera 13 lasted 2 hours and 7 minutes on Venus, and the Galileo probe never reached a surface on Jupiter.

- **Every fact has a source.** Each value on the card shows the instrument that gave it and how sure it is: a planet's mass goes from "at least 3 Earths (wobble)" to "4.2 ± 0.4 (its moon's orbit)" to "4.21 (your orbit)". A guess can be wrong, and the card says what changed its mind.
- **Instruments need the ship somewhere.** A telescope resolves what its mirror allows and blurs when the ship turns. A light curve needs time and the right angle to see a transit. A spectrometer reads a star's metals and a planet's gases. Infrared shows heat and brown dwarfs; radar sees the ground under clouds from a low orbit. No separate scan screen, no percentage.
- **Instruments are mounts.** Each takes mass, power and heat from the budget of 0.21. A telescope and a mining laser compete for the same mounts.
- **Mapping is an orbit.** The map fills in along your ground track as the planet turns. A polar orbit covers everything, an equatorial one leaves the poles blank. Flying an orbit also gives the exact mass.
- **Probes: a camera that falls.** You release it from the ship and watch through it on the way down. Its life follows from the planet: minutes on a lava world, hours on a cold one, and in a gas giant it sinks until the pressure ends it. Too fast and it burns; on a small asteroid it bounces. The ship is the relay, so the picture stops when the ship passes behind the planet. A probe is lost for real and stays where it came to rest.
- **What a probe brings back:** what you would need to survive there (heat, pressure, acid, air). That is a reason to build protection in 0.32.
- **Data has a size.** A light curve is kilobytes, a spectrum megabytes, a radar map of a whole planet about 50 GB.
- **Disks.** Data goes on disks: items in the pack, the hold or a chest, crafted in tiers of capacity. Data on a disk is yours; it becomes the crew's, on every card, when it reaches the archive at the base. Until then the companion keeps your notes.
- **Radio is slow and partial.** Within a system you can send a summary home at the speed of light, at reduced resolution, while the base is in line of sight. Between stars only a carried disk works: warp is the one thing faster than light.
- **Data can be lost.** When you die, the disks you carried lie where you fell, for the crew to recover.
- **Credit at delivery, dated at measurement.** The first crew member whose data reaches the archive is named on the value.
- **A card that shows knowledge.** The panel on the right gets a header with the kind and how sure it is, the best picture so far, each fact with its uncertainty and instrument, unknown facts greyed with the instrument that would answer them, small true plots (the light curve, the spectrum with its lines, a probe's fall), and the open questions from the companion's log.
- **A station for a crew.** One flies, one guides the probe or holds the telescope, one carries the disks home.
- **The study tablet.** The field guide becomes a tablet you carry: the bestiary, the behaviours you noted, and sensor modules you craft and plug in (microphone and hydrophone, fast photometer, motion camera, electric sensor, chemical sniffer, antenna).
- **Animal calls first.** The tablet records animal calls with what was happening around them, and works out a few meanings (danger, food, young) from what comes back together. It is the loop of contact (0.36), learned with nothing at stake.

**Played, not assumed.** A player warps to a star because of a dip in its light curve and can say why. A player risks a dangerous return to recover the disks they lost.

## 0.24: derelicts

**Status:** planned

Arc: into space. Dead peoples first. A dead civilization does not talk, trade or think, so stations, interiors and alien technology arrive without the hard parts of a living people.

**The lesson.** Starfield placed the same few buildings on a thousand planets. The derelict freighters of No Man's Sky read to players as a maze of storage rooms, not as ships. Elite Dangerous makes you sweep the sky at random for a signal and then does not promise what it holds. EVE Online's Sleepers work: an ancient people whose relics you reverse engineer into a ship, by degrees of success. Its players also learned every Sleeper site by heart. The ruins of Outer Wilds tell everything without a cutscene.

- **A civilization layer.** One pure function of the seed gives, for each system, the species that lives or lived there: its home world, its tier, its age and its fate (living, dead or gone). Tiers are energy, after Kardashev: stone, metal, industrial, orbital, interplanetary, interstellar. Everything later reads this record and nothing else: stations, ships, villages, religions, markets. A station exists only where an orbital people lives or lived.
- **Only the dead show in this version.** The living are in the data already and appear later without a change.
- **Derelicts age by physics.** Low orbits decay, so the stations of a people long dead sit high or at Lagrange points, and the ones that were low lie broken on the planet below, where you can dig them out. A station that spun keeps spinning for thousands of years unless a hit set it tumbling.
- **Beacons die by their isotope.** Plutonium 238 halves in 87.7 years and keeps about 0.04 percent of its power after a thousand; americium 241 halves in 432 years and keeps about 20 percent. A beacon you hear on the radio of 0.20 tells you how long ago its people died.
- **Age shows on the hull.** Micrometeorites pit it and cloud the windows.
- **How it died decides its rooms.** Power lost: frozen and whole. A hit: a breach, rooms without air, things thrown about. An evacuation: empty bays, missing pods.
- **Interiors from rooms made by hand.** The role of the station and the needs of its species give a graph of rooms; hand-made rooms with door sockets are laid on a ring or a spine under rules: the reactor far from the quarters, docks outside, radiators in shadow. About 30 rooms, each in several states. The variety comes from the assembly, the species and the death, not from the count of models.
- **Gravity from spin.** At 2 turns a minute, the comfort limit since the 1970s NASA and Stanford studies, 1 g needs a radius of about 224 m; at 4, 56 m, which the inner ear dislikes. You dock at the hub, on the axis: the rim of a 224 m ring moves at about 47 m/s.
- **Taking their technology.** A salvaged module is taken apart at the workshop and gives a full recipe, a worse one, or a clue to the material it needs. Their technology follows their world: a heavy world builds squat and strong, a hot world builds better radiators. Salvaged parts repair salvaged parts.
- **Taking apart is dangerous for real reasons,** as in Hardspace: Shipbreaker: a reactor still warm, a tank under pressure, a line you must not cut.
- **Wrecks point to wrecks,** as in Starsector: a dead probe shows where its mother ship was.
- **Archives nobody can read yet.** A dead people leaves its manuals, science, scriptures and chronicles on the medium its senses allowed (see 0.34). They are the first alien texts of the game, and a reason to come back once you know the language.
- **Events with a cause, on a schedule.** Each is a pure function of the system seed and a window of the universe clock, like the hunts of animals, so every player sees the same event: a flare from the star's class, a comet's outburst at perihelion, a meteor shower where a planet crosses a comet's trail, a debris field from a real wreck, a beacon from a real derelict, a collision where two orbits cross. Nothing hides in space: anything warm shines in the infrared against a 3 K sky.

**Played, not assumed.** A player hears a beacon, guesses its age, and finds a station whose rooms say how its people died.

## 0.25: fitting the ship

**Status:** planned

Arc: into space. The mounts of 0.21 take more than tools: turrets, shields, more radiators and the modules taken from derelicts.

**The lesson.** Momentum is conserved, for the shooter and for the target. DART shortened the orbit of Dimorphos by 33 minutes in 2022, about twice what the hit alone would do, because the thrown debris pushed too.

- **Turrets, shields and more radiators,** all crafted, within the mounts and the mass of the hull.
- **A kinetic impactor.** A 1 kg slug at 5 km/s carries 12.5 MJ, about 3 kg of TNT, and on a 20 t ship each shot takes 0.25 m/s back. A burst pushes the shooter.
- **Hitting a small asteroid moves it,** by its mass and by the debris it throws.
- **Modules taken from derelicts** fit the same mounts.

**Played, not assumed.** A player gives up cargo space for a gun, or a gun for cargo, and can say why.

## 0.26: a people in space

**Status:** planned

Arc: into space. One living spacefaring people from the civilization layer of 0.24, complete before any other.

- **A station you dock at,** from the rooms of 0.24, with people who live in it through their day.
- **Trade by barter** of what they lack and what they have. Words come with contact (0.36).
- **No hostility without a cause.** A newcomer is never the target of a late-game enemy.

**Played, not assumed.** A player comes back to the same station because of something its people have.

## 0.27: their ships

**Status:** planned

Arc: into space. The people of 0.26 fly between their stations, and their ships can be met, fought, boarded and taken.

- **Real transfer orbits** between their stations, so where a freighter is at any hour is known.
- **Fights, boarding, and taking a ship.** What can be boarded shows on the ship, and a taken ship is repaired with salvaged parts.
- **A second hull** needs the ship's mass, thrust and mounts to come from data. That work is planned on its own first.

**Played, not assumed.** A crew plans an interception from a freighter's known orbit.

## 0.28: together

**Status:** planned

Arc: worlds worth crossing. The people who play Abstractions play it with friends. This version is for them. Planned for 0.15 at first.

Already there: shared ships with a passenger seat, one course for the crew (0.16), shared chests, digs and felled trees, and voices (0.20).

**The lesson.** The makers of Sea of Thieves share every reward among the crew "so there's no disharmony", and do not separate friends by power, because then "you either have to play at the same pace or very close". Hello Games found that being in the same world was "of almost no value to the player" until there were things worth doing together. Death Stranding showed that the tracks of people who are not there still make you feel them.

- **One crew, one progress.** What a crew finds, learns and earns belongs to all of it: the field guide, the charts, the archive, the pins and the recipes. Nobody is left behind for missing an evening.
- **Useful on the first evening.** Nothing a friend owns is out of reach of a newcomer. Gear can be lent and tools can be handed over.
- **Names.** Whoever finds a place, a species or a comet names it, and the name carries who found it.
- **Traces.** Players leave tracks like animals do. Ground walked often wears into a path. You can build a cairn and leave a mark that others find.
- **While you were away.** The companion tells you what your friends found and where they went since you last played.
- **Stations aboard.** One flies, one reads the chart, one runs the instruments. The stations ask for attention, not for levels.
- **Things in the world, not menus.** A course is plotted on a chart everyone aboard can see and point at.
- **A shared stock,** and shared earthworks from 0.30. A shared base follows when building arrives in 0.32.
- **No harm between players** unless both ask for it.
- **A cost test per player.** Players spread across a planet multiply the server's work, so each added player has a budget.

**Played, not assumed.** A friend who joins for the first time is doing something that matters within ten minutes.

### Proposed

- Stand on a ship a friend is flying, ride on it, and push each other.
- A shared chest says who left each item, and when.
## 0.29: places worth the trip

**Status:** planned

Arc: worlds worth crossing. A real-size planet has thousands of times more ground than the small ones before it. This version makes sure that ground is worth crossing. Planned for 0.12 at first.

**The lesson.** The team behind Breath of the Wild fixed how fast the player moves, then how many things pull the eye, and only then the size of the map. Starfield made large planets without fixing either number, and its own former designer says the planets "start to feel very samey". Size was not the mistake. Large planets also give what small ones cannot: a far horizon with something on it.

- **Two numbers come first.** For walking, gliding and low flight, we set how many distinct things come into sight per minute of travel. The generators are held to those numbers.
- **Landmarks from the physics that is already there,** seen from far away: volcano plumes, impact basins, canyons, river deltas, glacier fronts, storm cells, a herd raising dust.
- **Relief that hides and shows.** A range blocks the view and a pass opens on what comes next, so each crest is a small discovery. The plates of 0.11 are checked for relief at three scales: the landmark, the screen and the step.
- **Rare things stay rare.** A few kinds of landform exist on one planet in hundreds. The companion says so when you find one.
- **A hand-drawn set of landmark kinds** that the rules place and vary. Pure noise does not make a place you remember.
- **A planet's numbers change how you move.** Thin air does not carry a wingsuit, heavy gravity shortens a jump, a fast spin gives short days. Each world asks something different of you.
- **Low flight is a pleasure.** The wingsuit rides ridge lift and rising warm air from the real wind and the sunlit ground. The ship can hold a height above the terrain.
- **No shortcut across a planet.** You fly, glide or walk there. Warp stays for the distance between worlds.
- **Seen and not reached.** The companion keeps what you looked at from afar and did not visit, as open questions. It never tells you where to go.
- **Follow a friend.** From the board computer you choose a friend and tell your ship to follow theirs, and you stop it with one key. Your ship keeps a set distance behind and to the side, matches their speed, climbs, lands near them and never touches their ship. It works over a planet, in space and through warp: when they spool, you spool, and you drop out beside them. The computer says what it is doing and why it stopped. Both players see who follows whom.
- **A seat for the companion.** The ship gets a socket of its own for the drone, as an astromech droid has on a fighter. When you board, it flies to its place, locks in and rides there, seen from the cockpit and from outside.
- **Small worlds stay small.** Moons and asteroids at their real size are places you walk around in minutes.
- **The sight test.** The probe lands on a thousand seeded points per planet kind, counts what is in sight, travels, and counts again. A kind below the numbers fails the build. It also saves one picture per planet on a sheet, to catch planets that look alike.

**Played, not assumed.** On a planet nobody has seen, each player can say at any moment where they are heading and why.

### Proposed

- A base lit at night shows from orbit as a small warm light, so home and a friend's base can be found on the dark side.
## 0.30: ground you can shape

**Status:** planned

Arc: worlds worth crossing. You can fill, flatten and shape the ground anywhere, and the ground is as light in memory as it can be, because shaping a real-size planet is only possible if it is. Planned for 0.13 and 0.17 at first.

Already there: digs that take the minerals of their depth and a pick that must be harder than the rock (0.13), tunnels and block and level digging (0.18), the same holes for every player.

**The lesson.** No game studied runs a full volume at real size: the planets of Space Engineers stop at 120 km across. No Man's Sky caps how many edits it keeps, and past the cap the ground grows back over bases, which players took for a bug. Astroneer stopped at four players because the host works out the dug ground for each of them. Valheim had to rewrite its ground after one network object per dig made loading slow. Subnautica removed its digging tool because "you can just dig your way anywhere". Each of these costs has a rule below.

What you can do:

- **Fill and flatten anywhere.** Pits, trenches, terraces, ramps, roads and walls of earth. The ground is smooth and sculpted, not made of cubes: a grid of cubes does not fit a round planet.
- **What comes out is real.** A dig yields material by mass, and which material follows from the geology of that spot: soil, then rock, with veins and ice where the planet put them.
- **Gravity and mass count.** Moving a hill is work, and more so on a heavy world. What you dug has to go somewhere.
- **Large works show.** A big enough pit or wall is seen from the air.
- **Everyone sees the same ground.** What a friend dug is there when you arrive, and still there next month.
- **Nothing grows back in silence.** There is no hidden limit. If a limit is ever reached, the game says so, and the ground around a base is never undone.

How it stays light:

- **Only what was dug is stored.** The planet comes from the seed. A dig is a change laid over it.
- **One record per piece of ground,** never one per stroke of the tool, compressed with zstd.
- **You receive the ground near you.** A joining player is not sent every dig in the universe.
- **The server stores and passes on.** It never builds ground.
- **The ground you see is rebuilt to be lean:** points shared between triangles, no constant data carried per point, and a collision shape made from heights.
- **Changes are kept in a compact binary file,** not as text in the save.

Budgets, each one a test that fails the build:

| What | Budget |
| --- | --- |
| One stroke of the tool | 5 bytes |
| One changed piece of ground (64 m) on disk | a few hundred bytes |
| A planet with 10,000 changed pieces | about 3 MB |
| The ground drawn near you | about a fifth of the memory it takes in 0.11 |

These numbers were computed from the data layout, not measured. The first task of this version is to measure them.

**Played, not assumed.** Players reshape a place and come back to it.

### Proposed

- Digging moves what stands on the ground: a tree tips over, a boulder rolls into the pit, an undercut crystal falls and can be picked up.
## 0.31: the thread

**Status:** planned

Arc: worlds worth crossing. A reason to go far: the story of who you are, of how you came to this world, and of what else is out there. The owner writes the story; this version builds what carries it.

**The lesson.** Outer Wilds gives nothing but knowledge, and it works because the game keeps track of it for you: "Keeping track of what they've learned should not be the challenging part of the game." Caves of Qud keeps "a static backbone" of fixed, hand-made places inside its generated world. A generated universe needs that spine.

- **A hand-written spine** of fixed places and finds, set in the generated universe from the seed.
- **You advance by what you understand.** The places of the thread could always be reached. You did not know where they were or what they meant.
- **The companion's log** holds what you certainly saw, linked as open questions. It records and never guesses for you.
- **Clues are things in the world,** not pages of text: a structure, a signal, a track, an orbit that should not be there.
- **Each clue points somewhere,** and each important one exists in more than one place. A clue that players misread is a clue to fix.
- **Three depths.** What you see first raises a question. What you find by looking points onward. The answers are where nobody arrives by accident.
- **The thread crosses worlds.** It follows one question from planet to planet and gives a reason to visit the kinds you would skip.
- **For a crew.** A clue found by one is in the log of all, with who found it. The large answers need the crew in the same place.

**Played, not assumed.** A player who stops for two weeks opens the log and knows what to do next.

## 0.32: survival and building

**Status:** planned

Arc: worlds worth crossing. Staying alive as a human far from the base, and a base of your own. This version finishes the loop of hunting, mining and making.

Already there: the pack, the hotbar and three tabs, recipes learnt by carrying their key material, fixed tool and weapon types (0.17), 24 minerals mined by hardness, ore veins and tunnels, armour, guns and special rounds, chests and a workbench, felled trees, animals that fight with their bodies, and bosses.

**The lesson.** Subnautica made sure "all the stuff that you crafted would help you traverse and find stuff". Valheim's food rewards and never kills. No Man's Sky spent years undoing small inventories and recharge timers. The makers of Noita warn that a physics simulation is hard to turn into a game. So this version starts small and every item must take you somewhere.

- **Air, food and water.** The suit holds air for hours and refills at the ship, at the base, or from air you can breathe. Water must be found or made safe, and food comes from the hunt and the harvest. They drain slowly, so a far trip is planned rather than interrupted, and the ship and the base keep a stock. Unlike Valheim's food, running out kills, because that is what makes distance real.
- **Death is real.** When you die, that explorer is gone. You start again as a new one at the base. What reached the archive stays with the crew, and the gear and disks you carried lie where you fell, for the crew or your next explorer to recover.
- **Tolerances.** Armour is checked against the planet record: heat, cold, pressure, acid, blow. Insulation needs low conductivity and thickness, plates need hardness, and all of it weighs, which costs speed and jump height, more so on heavy worlds. A lava world breaks an unprotected suit; the plates of a heat-dweller open it. Each planet's life opens the next.
- **More than one way through a hazard.** A hot world can be met with plates, with a treatment, or by landing on the night side.
- **The planet is the workshop.** Treatments are physical and use where you are: dry hide in strong sunlight, fire-harden bone at a lava shore, freeze-set gel on an ice world, etch crystal in an acid sea. A world with no heat source cannot harden anything; you carry the piece to one that can.
- **The planet is also the judge.** The same hammer is heavier on a heavy world: swing time follows the item's inertia, your strength and local gravity.
- **The right tool gives the right yield.** Skinning needs an edge sharper than the hide; cracking a shell needs a crusher; draining a gland whole needs a careful pierce. The wrong tool ruins the tissue. Breaking a part in a fight drops that part, and a crew shares the yield.
- **Mining by geology.** Outcrops and boulders where the rules put them: veins near basalt, dense metal in craters, minerals in the river beds, ice cores. The scanner gives odds, not a map.
- **Gravity inside is real.** It weakens as you go down and is zero at the centre. Jump into a shaft through an asteroid and you fall past the middle and rise to the far side.
- **Repair by piece.** Items wear and break at their weakest part. You replace that piece and keep the rest. Better materials wear much more slowly, so a fine item is a thing you keep.
- **Building.** A base of your own: walls, floors, roofs and doors from materials whose strength is real, assembled on a round planet, not stacked cubes. A wall of hide and bone does not hold what a wall of stone holds.
- **Fair fights.** Animals act for themselves, which can be unfair to a player. Every attack can be seen coming, and there is always a way to leave.
- **A ladder per planet** follows from the food web: plants, grazers, hunters, then the apex, each rung's materials beating the next. The apex is the planet's boss without a script.
- **A zen server setting.** A server can turn off attacks on players and damage from planets, for a quiet game. The default is the full game.

Open question, held since 0.17 made tools fixed types: whether gear is also built by function, from what you carry. In that design you ask to cut, pierce, crush or block, and the game assembles grip, shaft, head and guard from tissues whose numbers decide how well it works ("edge too soft for shell", "too heavy to swing on this world"), with patterns you can make again from better material. It returns only if fixed types stop being enough.

Follows later: ranged weapons from energy-store tissues, drill rigs, decay of untreated organic tissue, and gas harvesting from giants.

**Played, not assumed.** Players make something because of a place they want to reach, and can say which place.

### Proposed

- A wind-up lasts as long as the body needs: a long neck winds up longer, so every species gives you time to dodge.
- Animals react to where they were hit: a struck leg limps, a struck head staggers, a blow from behind makes them turn.
- A herd bolts together in one wave, the young in the middle, and a hunter can split off the slowest.
- Animals keep hours: night animals sleep in dens by day, grazers gather at water at dusk, hunters hunt at dawn.
- Big animals feel heavy: a large one blocks a path and shoves the robot aside, a small one is pushed away, and a herd flows around rocks.
- A mined crystal or rock breaks into pieces that fall and roll, sized by its hardness: hard crystal shatters, soft rock crumbles.
- A tap with any tool tells by ear whether your pick can break this rock.
- A blow in a tunnel comes back off the walls: a long echo in a large room, a short one in a narrow shaft.
- Repair by piece is heard piece by piece: an arm, a leg and the torso each click into place.
- The death panel names every hazard that can break the robot, such as "Overheated on a lava plain", so you know which armour to build next.
- Hands show in first person, for the reload, the aim, the strike and placing things.
- Hand weapons sit under Arms, where a newcomer looks for them.
- The recipe list says "Workbench" when a recipe needs a place you are not at.
## 0.33: life odds

**Status:** planned

Arc: worlds worth crossing. The core rule, which planets live and how far life got, came with 0.11. This version widens it. The dice are biased, not the physics: every planet stays coherent, and living ones are only more common than in reality.

- **Life on moons and cold worlds,** where tidal heating and thick ice shells allow it, on the ocean-under-ice moons of 0.22.
- **Life under the ice and in the deep,** around vents.
- **Dead worlds stay interesting:** fossils, the ruins of ecosystems, strange geology, and the silence.
- **A first trip always finds something alive.** The region around Vereya is tuned for it.

**Played, not assumed.** A player sends a probe under the ice of a moon because of a plume they saw from orbit.

### Proposed

- A reef is solid: corals, sponges and clams are things you move around, and small animals hide in them.
## 0.34: sapient species

**Status:** planned

Arc: peoples. Some worlds have people.

**The lesson.** This is where comparable projects ran out of years. Ultima Ratio Regum, which generates cultures, reached its version 0.8 after almost ten years. The people in No Man's Sky stand still behind counters. So this version makes one people that is fully there before it makes many, and it shows a culture through things. RimWorld and Tomodachi Life show that people who like and dislike each other make stories on their own: an opinion of each about each, from how well they match and what happened between them.

- **One people first.** The first release has a single sapient species, complete: bodies, homes, tools, daily life. More peoples follow once one of them holds your interest for an evening.
- **A species at the top of a food web** becomes sapient with a small chance.
- **They live like the animals do.** People act from their needs through the day: they work, eat, gather and sleep. Nobody waits in place for the player.
- **Individuals.** Each person comes from the seed of the village and their rank in it: a name in their language, a body, an age, a family, a temper on a few axes (cautious or bold, gentle or hard, curious or closed), a trade from what the village produces, their beliefs, and memories of what they saw and were told.
- **They love and hate each other.** Each person holds an opinion of each other person, from how well they match and from what happened between them: help, an insult, a shared meal, a betrayal, a common loss. Opinions make the ties: acquaintances, friends, lovers, spouses, rivals, enemies. Love can go unanswered, a quarrel can last years, and a family can split over a belief.
- **Village life from social practices.** Greeting, sharing a meal, trading, mourning, quarrelling and courting are practices that offer actions to those taking part and never command them, as in Versu: each person chooses from their wants and ties. A practice is written once for any cast, so it serves every people.
- **Knowledge travels, bends and lies.** People tell each other what they saw, forget it, misremember it and lie, as in Talk of the Town. A rumour changes as it goes round the village, including rumours about you.
- **Simulated only where someone is.** A village runs in detail only near a player. On arrival it catches up from its last state in coarse steps, the same way for everyone, so every player sees the same quarrel and the same wedding. Only what players changed is stored. Each player has a budget of one detailed village of a few dozen people.
- **The companion notices the stories.** A simulation makes noise. The companion keeps the threads worth following in the log, as facts it saw: two neighbours who stopped talking after the drought, someone waiting for an answer from a person who left.
- **Their science.** What a people knows is the knowledge layer of the noosphere their level and world allow, and their path of inventions follows their materials: a carbon world with no metal near the surface takes another road than an iron world. Their manuals and scientific writings teach you concepts and methods, and their scholars have schools that can split a village over a discovery.
- **Culture** is a trait tree seeded by biome, diet and body plan: values, social structure, how they build, what they wear, how they name things.
- **Culture is in objects.** A trait exists only if you can see it in a house, a tool, a garment or a habit. A culture shares small things, such as one style of seat, that make it read as one people.
- **Variety by structure.** Not every culture varies in the same ways. One choice unlocks others, clashing options are removed, and a few hand-made archetypes are varied.
- **Uneven odds.** Common traits are common and rare ones are rare, so a rare culture reads as rare.
- **Villages and cities** take their style from the culture, not from the biome.
- **Technology levels** from stone to spaceflight, read from the civilization layer of 0.24.
- **The noosphere.** One hand-written table of about 300 concepts every language draws from, in three layers: primitives every sapient species has (I, you, someone, good, bad, want, know, before, after, near, far), the world (fire, water, ice, stone, eat, hunt, young, die, sky, star), and knowledge (metal, wheel, number, atom, fusion, orbit, god, law). It also holds concepts humans cannot perceive, such as magnetic north or electric taste, which you only learn through a species that senses them.
- **A concept needs a reason to exist.** Each one has conditions read from data that is already there: the planet record (ice only where water freezes where they live, star only under a sky they can see), the senses of the body (colour needs eyes), the technology level (fusion from the orbital tier), and the food web (care for the young where they raise young). A people under a sky that is always overcast has no word for star until radio astronomy.
- **Concepts follow mind and technology.** Concepts form a graph of prerequisites: fusion needs atom and star, atom needs matter and number, metalworking needs fire. A concept is reachable only when all its prerequisites are, so a people without fire never speaks of fusion, and a test checks this over thousands of generated species. Two separate axes decide the rest: the mind of the species (its brain, its social life and how far life climbed, from 0.11) sets how abstract its concepts can go, from danger and food up to number, law, god and cause; its technology level sets what it has found among what it can think. Animals sit at the bottom of the same scale, which is why their calls (0.23) are a first language. Clever does not mean technical: a clever people under the sea cannot make fire, so it never smelts metal, yet it can have number, law, gods and a rich philosophy.
- **A channel from the body and the world.** A species talks by sound, clicks, light, movement, electric pulses, scent, ground vibration or, rarely, radio. Physics limits the choice: no sound without air, clicks and light in a dark ocean, no light signals in thick haze.
- **A medium for what they keep.** How a people stores knowledge follows its senses and its hands: cuts in clay for sighted species with claws, knotted cords read by touch like the Inca khipu, sung epics for species that hear, light patterns kept in crystal, scent archives. Their manuals, science, scriptures and chronicles are objects on that medium.

**Played, not assumed.** A player can tell two peoples apart from their villages alone, before meeting anyone.

## 0.35: religion and history

**Status:** planned

Arc: peoples. What a people believes, thinks and remembers, shown in the world.

**The lesson.** Caves of Qud does not simulate centuries. It writes the account a people gives and lets the player join the dots, and it turns history into places and objects, so that knowing a story leads you somewhere. Dwarf Fortress simulates everything, and its author says "you need to do post-processing or investigation to find any good moments".

- **A creation myth** built from the sky they actually see: the colour of their sun, their moons, their neighbours.
- **Deities with domains,** tenets, and sects that split from them.
- **Philosophies.** A people answers a few questions in its own way, in concepts of the noosphere: what is good (harmony, mastery, survival, knowledge, pleasure), self or group, whether time is a cycle, a line or still, what death is, whether truth comes from authority, tradition or observation, and whether nature is for using, keeping or fearing. The physics of their world pushes the answers: a tidally locked world has no daily cycle, a herd species leans to the group, and observation as a method comes only with some levels. Each people has a dominant view and rival schools, and each person holds their own positions.
- **History as events** on rulers, places and relics. It is generated as the story a culture tells about itself, not as a simulation of centuries.
- **A small shared structure.** Each people has a few themes, and every event, relic and shrine carries one of them. Nothing stands alone.
- **Told through things:** shrines, ruins, murals, inscriptions, festivals, the way a temple is built.
- **History leads somewhere.** A place named in a story is a place you can find, and a relic named in a story is an object you can hold and use.
- **A myth can shape the land.** A story about a fallen star can put a crater where the story says.
- **The companion sorts it.** What you learned is kept by people and by time, so a story read in pieces holds together.

**Played, not assumed.** A player follows a story to a place and finds what the story said.

## 0.36: contact

**Status:** planned

Arc: peoples. Meeting them, and learning their words.

**The lesson.** Heaven's Vault and Chants of Sennaar choose each word for what the player needs next, and a word understood changes what the player can do. No Man's Sky hands out words in no useful order and explains each scene anyway, so the language can be ignored. No game found has made a generated language that players learn, so this part is new ground and is tested early: 30 generated sentences on paper, and someone must learn 10 words. Real science gives the method. Project CETI found the units of sperm whale codas with machine learning before knowing what they mean. Children and adults learn words from scenes that are each ambiguous by counting what comes back together (Yu and Smith, 2007).

- **A language per species.** Each concept of the noosphere the species has gets one word. The grammar comes from the seed with the shapes real languages take: the order of subject, verb and object, where adjectives go, how plurals, negation and questions are marked. A word is a sequence of units of the species' channel: sounds, click rhythms, colour pulses, poses. The regional vocabulary of 0.11 is part of it, so the creature names you heard for hours turn out to mean something.
- **Every sentence means something exact.** A sentence is made from a tree of concepts, then said in the alien language. The game shows it in your language with the words you know, and leaves the others in their alien form.
- **Find how they talk.** Watch a people with the tablet of 0.23 and look for the channel that carries structure, not noise. You can be wrong: a species that flashes may talk by vibration.
- **Calibrate.** Craft the sensor for that channel and tune its band, frame rate and gain until the units separate cleanly.
- **Record a corpus.** The tablet asks for a quantity of recordings, in gigabytes, each kept with what was happening around it. They travel on the disks of 0.23 to the archive at the base.
- **Train the translation model.** At the base, the interspecies translation model works out which word goes with which concept from what comes back together across recordings. The amount of data it asks for is the real number of utterances a word needs to pass a confidence threshold. It proposes candidates with their confidence and never decides: you confirm each word.
- **Speak in their channel.** A speaker for sound, a light panel for light, and the drone dances for a people that talks by movement. How they react confirms a word or rejects it. A concept they lack is information too: say ice to a people with no ice and you learn something about their world.
- **A dictionary per language,** each word unknown, candidate or confirmed, with the recordings behind it and who found it.
- **The words you need come first.** What a people says to you draws on the words for what is in front of you.
- **Understanding changes what you can do.** Nothing explains a scene for you. A word you know opens a trade, a door or a warning.
- **A crew learns together.** A word learned by one is known to all.
- **Trade** and what each culture values. The economy behind it is 0.37.
- **Reputation** per culture and an opinion of you held by each person, shaped by what you do and by what they heard.
- **Coherent dialogue.** Nothing anyone says is written in advance. A line is a tree of concepts made from the practice under way, what the speaker knows (false rumours included), what they feel for you, and what they believe. Someone who hates you speaks curtly, someone who heard a rumour about you repeats it, a scholar of a rival school contradicts a neighbour. Every line translates exactly.
- **Their talk is the corpus.** What people say to each other is what the tablet records. The words of love are learned by listening to lovers, the words of death at a funeral.
- **Words with the people in space** of 0.26 and 0.27, whose stations and ships you already know.
- **Your companion as interpreter.** The more words of a people you know, the better you bargain.
- **Their archives open.** The texts found in derelicts (0.24) become readable as their language fills in.

**Played, not assumed.** A player uses a word they learned to get something they wanted.

## 0.37: economy

**Status:** planned

Arc: peoples. A local economy that comes from the same data as everything else. What a settlement sells depends on what lives and grows around it. What it buys depends on what it lacks and what its culture values. This version and the next are far ahead; each is cut to what a player can see and act on when its turn comes.

- **Stock from the area.** Each settlement produces from its ecosystem and its ground, and consumes by its population. A village by a slime marsh sells gel; a mountain village sells crystal.
- **Prices from scarcity and culture.** Rare here means dear here: heat scales are worth a fortune on an ice world and little at home. Culture adds taste: a people that values light pays well for anything that glows.
- **Local makers** make goods from local materials in the culture's style, so a trader's gear tells where it comes from.
- **Ways to exchange** follow culture and technology: barter for small groups; object money for village networks, where a rare, durable, light material of the region becomes the currency (shells, crystals, hard seeds); minted coins for advanced cultures, limited by their real reserves; gift and debt for communal cultures, where reputation is the currency.
- **Exchange rates** come from the value of each currency's backing material in each region. Gaps between planets make trade worth it, and the ship becomes a freighter.
- **Order books.** Settlements post buy and sell orders from their stock and shortages. In multiplayer, players add their own orders on top.
- **Transport costs physics, not fuel.** The hold has mass since 0.21, so a full ship accelerates less and brakes earlier.
- **Risk pays.** Rare materials sit where planets are dangerous: hazards, dense predators, hostile peoples.
- **Information is a resource.** You only know the prices of places you visited, as of your visit, and news travels at the speed of light or on a disk. The companion records prices with their date. A survey on a disk can be sold.
- **Requests from shortages.** A settlement short of something posts a request, because weather or overhunting really cut its supply. No quest is written by hand.
- **Taboos.** A religion from 0.35 can make a species or a mountain sacred. Hunting or drilling there closes that people's market, or earns a contract to protect it.
- **Another way through tolerances.** If you cannot survive the lava world yet, buy the scales from a people who live there.
- **Courier contracts with a deposit:** carry goods for a settlement or another player, and the deposit covers the cargo.
- **Nothing runs in the background.** A settlement's stock and prices are a pure function of its seed and the time. Only what you changed is stored. Sell 50 gels and the price drops, then recovers by formula, like populations.
- **Everything is physical.** No money comes from nowhere. Life and ground produce; wear, decay and consumption destroy. A view of what enters and what leaves the economy catches inflation early.
- **The companion summarises:** where to sell, what is missing, which price is old. No spreadsheet needed.

Hunter, trader and maker are three ways to progress, and any mix works. Perishable goods, cargo mass and local currencies keep markets local, so no single hub swallows all trade.

**Played, not assumed.** A player carries a cargo between two worlds because they saw the price gap themselves.

## 0.38: geopolitics and conflict

**Status:** planned

Arc: peoples. Peoples with enough technology form states, draw borders, trade, ally, expand and fight, within their own species and between species. It stays coherent because it follows the same rule as everything else: history is a pure function of the seed, the universe clock and what players changed. Nothing runs in the background.

- **Polities from geography and culture.** States form around fertile basins, rivers and coasts (from 0.11 terrain and 0.37 stock). Their size is limited by how far their technology can hold land, so stone-age peoples have tribes and valleys, and industrial ones have nations and empires. Culture from 0.34 sets how they govern and what they value.
- **Borders and claims.** A border is where two polities' reach meets, shaped by mountains, rivers and seas. Contested land is where reach overlaps.
- **Diplomacy with reasons.** Alliances, rivalries and treaties come from shared or opposed interests: the same scarce resource, the same enemy, the same religion (0.35), trade that pays both sides (0.37).
- **Wars that make sense.** A war starts from a cause the world holds: scarcity after a bad season, a border on a rich deposit, a sacred site, a broken treaty. Its course follows strength, supply lines, terrain and technology. Its outcome moves borders, ruins towns and shows in the world as forts, battlefields, refugees and new ruins. Wars are scheduled events like hunts, so every player sees the same war.
- **Between species.** Two sapient species on one planet, or a spacefaring one meeting another, compete for the same land or worlds, or find a niche apart. Body plans and needs matter: a species that breathes ammonia does not want the same planets as one that breathes water, so some neighbours never fight at all.
- **Expansion into space.** A spacefaring species spreads through nearby systems over centuries, its frontier growing along the stars it can reach and colonise (a percolation model: not every colony sends more colonies, so empires have holes and edges). The universe at a given time shows where each frontier stands.
- **Players change it.** Trade, gifts, taking sides and broken deals enter the change log. A polity's state is the formula plus that log, so what a player does shifts history for everyone on that server.
- **You are a visitor, not a ruler.** You can help, trade, mediate and take sides. Running a state is not part of the game.

**Played, not assumed.** A player can say why two peoples are at war, and what would end it.

## Later

**Status:** not yet ordered

- Underwater structures and things under the ice. They use the same local volumes as the tunnels of 0.18.
- Crews that specialise (one hunts, one crafts, one hauls) and trade in any local currency. Items carry their maker's name.
- Eccentric orbits. Binary and multiple stars arrive with 0.22.
- A galaxy map you can fly through.
- Mod support for generators.

## Research behind this

- Philosophies, living villages and coherent dialogue (0.34 to 0.36), in French: https://mycelium.facile.studio/artifacts/2026-12-06-abstractions-philosophies-villages-vivants-et-dialogues-coh-rents-16891b
- The noosphere, alien languages and the study tablet (0.23, 0.24, 0.34 and 0.36), in French: https://mycelium.facile.studio/artifacts/2026-12-06-abstractions-la-noosph-re-les-langues-extraterrestres-et-la-tablette-d-tude-6bf768
- The sky as it is, and learning it like a scientist (0.20, 0.22 and 0.23): https://mycelium.facile.studio/artifacts/2026-12-06-abstractions-the-sky-as-it-is-and-learning-it-like-a-scientist-f0b5fb, in French: https://mycelium.facile.studio/artifacts/2026-12-06-abstractions-le-ciel-tel-qu-il-est-et-l-apprendre-comme-un-scientifique-18d239
- The belt, derelicts and the ship's guns (0.21 and 0.24 to 0.27), in French: https://mycelium.facile.studio/artifacts/2026-12-05-abstractions-la-ceinture-les-paves-et-les-canons-e54f3e
- Universe, planets and life (0.8 to 0.32): https://mycelium.facile.studio/artifacts/2026-11-17-procedural-universe-for-abstractions-research-and-roadmap-november-2026-5fb680
- What exploration games do well and badly (the order from 0.12 on): https://mycelium.facile.studio/artifacts/2026-11-20-what-exploration-games-do-well-and-badly-and-what-it-changes-in-the-abstractions-roadmap-november-2026-2b8d92

The sources quoted in this file:

- Breath of the Wild, the CEDEC 2017 talk on pull and density: https://game.watch.impress.co.jp/docs/news/1078569.html
- Starfield's former designer on its planets: https://www.pcgamer.com/games/rpg/former-bethesda-designer-says-starfield-fell-flat-because-of-its-reliance-on-procgen-planets-i-dont-think-its-in-the-same-calibre-as-the-other-two-fallout-or-skyrim
- Outer Wilds on wandering with a reason and on small planets: https://www.mobiusdigitalgames.com/news/the-intentionality-of-wandering
- Outer Wilds on knowledge and the ship log: https://media.gdcvault.com/GDC+2021/beachum_gdc_2021(1).pdf
- Kate Compton on generated things that look alike: https://galaxykate0.tumblr.com/post/139774965871/so-you-want-to-build-a-generator
- Hello Games on looking at generated planets at scale: https://gamesbeat.com/unraveling-the-mysteries-of-no-mans-skys-18-quintillion-planets/
- Space Engineers on the size of its planets: https://blog.marekrosa.org/2015/11/planets-because-you-wanted-them_12
- A player's study of the edit cap in No Man's Sky: https://steamcommunity.com/sharedfiles/filedetails?id=2526352095
- Astroneer on the cost of dug ground with several players: https://blog.astroneer.space/p/day-1-multiplayer-and-beyond/
- Valheim's rewrite of its ground: https://steamcommunity.com/games/892970/announcements/detail/5411613798265437193
- Subnautica's director on removing digging: https://forums.unknownworlds.com/discussion/comment/2287209
- The scout of Outer Wilds: https://outerwilds.fandom.com/wiki/Scout_Launcher
- Stellar Forge, how Elite Dangerous generates its galaxy: https://80.lv/articles/generating-the-universe-in-elite-dangerous/
- Elite Dangerous Odyssey's new planet generation: https://www.pcgamer.com/heres-how-frontier-rebuilt-a-galaxys-worth-of-planets-for-elite-dangerous-odyssey
- Players on repeated terrain in Odyssey: https://forums.frontier.co.uk/goto/post?id=9259121
- Science in Kerbal Space Program, transmitted and recovered: https://wiki.kerbalspaceprogram.com/wiki/Tutorial:Science
- Scanning in Mass Effect 2, in its director's words: https://www.gamewatcher.com/2010-21-05-mass-effect-3-will-keep-the-mining-mini-game-it-serves-a-purpose
- An explorer on the Elite Dangerous scanner: https://forums.frontier.co.uk/threads/why-fss-erased-a-lot-of-what-made-exploration-interesting.467000/
- Venera 13 on Venus: https://nssdc.gsfc.nasa.gov/imgcat/html/object_page/v13_vg261_262.html
- The Galileo probe in Jupiter: https://science.nasa.gov/mission/galileo-jupiter-atmospheric-probe/
- Sea of Thieves on shared progress: https://www.windowscentral.com/the-sea-of-thieves-vision-interview
- Sean Murray on multiplayer in No Man's Sky: https://www.eurogamer.net/the-big-sean-murray-interview
- Hideo Kojima on traces in Death Stranding: https://gameinformer.com/interview/2019/09/16/hideo-kojima-answers-our-questions-about-death-stranding
- Natural semantic metalanguage and its 65 primitives: https://en.wikipedia.org/wiki/Natural_semantic_metalanguage
- Project CETI on the units of sperm whale codas: https://news.mit.edu/2024/csail-ceti-explores-sperm-whale-alphabet-0507
- Yu and Smith on learning words across situations: https://cogdev.sitehost.iu.edu/labwork/PsychSci_Yu07.pdf
- The Inca khipu, knotted cords read by touch: https://www.worldhistory.org/quipu/
- Talk of the Town, characters who observe, tell, misremember and lie: https://ojs.aaai.org/index.php/AIIDE/article/view/12825
- James Ryan on curating simulated storyworlds: https://escholarship.org/content/qt1340j5h2/qt1340j5h2.pdf
- Versu and its social practices: https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf
- Opinions in RimWorld: https://rimworldwiki.com/wiki/Opinion
- Relationships in Tomodachi Life: Living the Dream (a fan guide): https://simscommunity.info/2026/04/20/all-relationship-types-tomodachi-life-living-the-dream-guide/
- Caves of Qud on a fixed backbone: https://www.gamedeveloper.com/design/tapping-into-the-potential-of-procedural-generation-in-caves-of-qud
- Caves of Qud on generated history: https://www.pcgworkshop.com/archive/grinblat2017subverting.pdf
- Charlie Cleveland on crafting in Subnautica: https://cdn.arstechnica.net/wp-content/uploads/2019/06/b6791daa-1334-4615-9693-0da4af5a297dmezzanine.txt
- Iron Gate on food in Valheim: https://www.pcgamer.com/valheim-developer-says-zelda-and-skyrim-were-bigger-influences-than-survival-games/
- No Man's Sky's inventory rework: https://www.nomanssky.com/2022/10/waypoint-update
- The makers of Noita on physics and play: https://www.rockpapershotgun.com/the-noita-devs-on-how-to-make-a-fun-game-when-everything-is-falling
- Rain World on animals that act for themselves: https://www.gamedeveloper.com/design/crafting-the-complex-chaotic-ecosystem-of-i-rain-world-i-
- Ultima Ratio Regum, ten years of generated culture: https://www.gamedeveloper.com/design/the-10-year-journey-of-ultima-ratio-regum-the-culture-generating-roguelike
- Mark Johnson on culture you can see: https://www.rockpapershotgun.com/how-to-procedurally-generate-culture
- Tarn Adams on simulated history: https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams
- Heaven's Vault on a language you decipher: https://www.gamedeveloper.com/design/how-inkle-developed-its-own-ancient-language-for-i-heaven-s-vault-i-
