# Abstractions

A space exploration game in a gigantic universe where every world is its own. You are a human in a control container on your home planet, driving a small robot over a quantum link. A second robot floats along with you. Walk around whole planets at their real size, glide over them in a wingsuit, then take the ship through the clouds to other planets, stars and galaxies. Planets that live have plants, herds and hunters you can meet, track and hunt. Deep caves are black and moonless nights dark: light is something you build, from torches to a flashlight. Everything comes from one seed.

Where the game is going: [ROADMAP.md](ROADMAP.md).

## Controls

On foot:

| Input | Action |
| --- | --- |
| W A S D | Move |
| Mouse | Look |
| Space | Jump, or swim up. Pressed again in the air: spread the wingsuit, and once more to fold it. Off a cliff or in a fall, one press is enough |
| Shift | Sprint. Pressed in the air: boot boosters, which slow a fall with the wingsuit folded and make you fly with it spread. A sprint held over an edge does not fire them: press Shift again |
| G | Spread or fold the wingsuit in the air, as Space pressed again does. Folded, you fall belly down in a skydiver arch |
| W S in the wingsuit | Dive and climb. Hold S to loop with the boosters on. A plain glide is too slow and stalls out of the climb. Let go and the wings fly on where you pointed them, easing back to the glide over a few seconds. Rolled on edge, S turns you round in a wide drift |
| A D in the wingsuit | Roll. Hold to roll over and on round. Let go and the wings level |
| Q E in the wingsuit | Turn. With the wings spread Q and E turn, and neither drops nor opens the pack |
| Left mouse held in the wingsuit | Steer toward where you look |
| Left Ctrl | Crouch: slower, quieter, and animals notice you less. Press it while you sprint to slide along the ground; hold it on a steep slope to slide down |
| V or F5 | First or third person |
| M | Map |
| N | Minimap range, then off |
| B | Drop a pin where you stand, or remove the pin within 10 m. On the map, a pin under the pointer. You keep up to eight |
| K | Field guide: the species of the planet underfoot |
| P | Journey: the quests, from the first steps to another world and back, and the achievements. It works in the ship too. Up and Down choose, Left shows the quests and Right the achievements, C goes back to the current quest step, X skips it, H hides or shows the quest line on the HUD |
| I | The pack screen, three tabs that Tab moves through. Pack: what you carry, laid out as the map is: on the left a list you filter by kind (All, Tools, Arms, Armour, Materials) and search, in the middle what the robot wears, the grid and the hotbar, and on the right the details of the chosen item with its actions as buttons (Hold, To hotbar or To pack, Wear, Dress, Drop). Choosing a row lights its slot, and choosing a slot lights its row. With nothing chosen the right panel shows the robot. Craft: only what you can make where you stand. Away from a station it says "by hand" and the hands make planks, sticks, charcoal, torches, the workbench and the stone pickaxes; at the workbench in the habitat of the home base or a workbench you craft and place (right click it, which opens Craft) it makes everything, the flashlight and its lead cells and the ten hand weapons included: knife, sword, greatsword, glaive, axe, spear, javelin, hammer, maul and club, each a fixed type with the stone you choose as its head. Recipes: a guide that makes nothing, every recipe you know and the next ones to learn, each with where it is made and what it needs; F tracks the chosen one on the HUD. The robot wakes with a stone javelin in slot 1 and a stone knife in slot 2, empty-handed. Holding the left mouse button on a placed chest, torch or workbench breaks it and puts it in the pack with what it held. Q puts the chosen tool, or one of a stack, down on the ground, Ctrl Q the whole stack. Click a slot to take its item onto the pointer and click again to put it down, merge it or swap it; right click takes half or puts down one; Shift click sends it between the pack and the hotbar or onto the robot; 1 to 6 over a slot sends it to that hotbar slot; Esc puts the held item back; drag the robot to turn it. Seated in the ship, I opens its hold instead: the cargo the crew shares and the mounts the fittings go on |
| 1 to 6 | Hold the tool in that hotbar slot; the key of the held slot stows or draws it |
| Mouse wheel | Step through the hotbar slots. In the air and in the ship the wheel zooms the camera instead |
| Q, Ctrl Q | Drop the held item, one of a stack, or with Ctrl the whole stack. It lands about 1.5 m ahead, and no one can take a thing in its first two seconds on the ground |
| Walk over | Take a thing lying on the ground, or a thrown spear, within about 1.2 m. A pack without the room or the strength for it leaves it where it lies and says why |
| Left mouse | Swing the held tool or stab with a spear. Click again as the tool comes back for the next blow of a combo, or hold for a heavy blow. With a gun: shoot |
| Left mouse held | On a rock, an ore vein, a crystal, a tree or the ground, with bare hands, a slung tool, a pickaxe or a hammer, or an axe on a tree: strike blow after blow, each one breaking a piece off, chopping or digging. On the ground each blow breaks what its energy breaks, a couple of litres of soil or a few cubic centimetres of hard stone, which falls as a heap, and the hole opens half a metre at a time. A stone needs a pickaxe one tier below the one its own head makes: basalt, flint and most ores break by hand, copper needs a stone pickaxe, siderite a copper one, corundum a siderite one, moissanite a corundum one, and lonsdaleite, the hardest, a moissanite one. Lonsdaleite veins also start 9 m down, deeper than the 8.5 m a corundum pickaxe digs to. With an electric breaker in hand: break the ground as a siderite pickaxe, on the power of the lead cells. With a blasting charge in hand: a click lays it on the ground, and it blows a hole ten seconds later. On a placed chest, torch or workbench: break it and get it back with what it held |
| Right mouse | Decided at the press: use what you aim at, within about 2.5 m; else place the chest, torch or workbench in hand, or switch the flashlight in hand on or off; else guard with the held tool (a guard raised just before a blow parries it) or aim a gun. With a spear in hand, hold to draw it back and let go to throw it: a spear has no guard. A thrown spear is marked on the compass, the map and over the world until you pick it up. Using is how you board the ship (in multiplayer the first player aboard is the pilot and the second rides as passenger in the seat behind; both share one course, and the one either sets is the course of the other), cut a part off the carcass you look at, pull out a stuck spear, take the tool or stone you look at off the ground, open a chest or a workbench, and at the home base open or close the door of the habitat from either side, use the workshop, and start or stop the repair station while you stand in its cradle, in the repair bay. The line at the bottom of the screen names what a click uses. No key does these |
| Middle mouse | Lock the view on the animal nearest the middle of the screen, and let go again |
| F | With a pickaxe or a hammer in hand: step how it digs. Freeform opens the ground half a metre at a time where you strike. Block takes out the 1 m block behind the face you strike, on a grid, for flat floors, straight walls, stairs and rooms. Level sets the ground to one height: the first blow locks the height you aim at, each later cut takes out what stands above it within 1.5 m and fills what lies under it with basalt from the pack. A block or a level cut takes the blows its whole volume needs, each part by its own stone, and every blow drops the rubble it breaks. A fill takes its mass of basalt from the pack, about 3 t a cubic metre. The line above the prompt names the mode and how far the locked height lies over or under your feet, and the block or the height is darkened where the next blow lands |
| C | Dodge roll: a dash of about 4.5 m the way you move, or ahead when you stand, rolled over the shoulder. No blow touches you for its first 0.4 s. It costs stamina, and the next one waits a moment |
| R, Y | With a gun: reload, or load the next kind of round you carry (piercing, explosive, poison, fire, sleep or shock) |
| U | Patch the worst hurt part of the robot with what you carry. A patch stops short of whole: the repair station of the home base does the rest |
| Look down + W | Dive while swimming |
| F1 | Hide the interface, and show it again: a clean view for a screenshot. It works in the ship too |
| T, / | Open the chat, on foot or in the ship. Type a line and press Enter to show it; Esc closes the chat. / opens it with a / typed: in a development build, /help lists the commands for testing |
| H (hold) | In multiplayer, talk through the air: players near you hear you from where you stand. The open microphone in Options, Audio, talks without the key |
| O (hold) | In multiplayer, talk on the radio: the suit's, or the ship's when you sit in it. It reaches as far as its power and antennas carry it, along a line no planet cuts |
| Esc | Pause menu, or back |

In the ship:

| Input | Action |
| --- | --- |
| W S | Nose down, nose up |
| A D | Roll |
| Q E | Turn left, turn right |
| Shift, Ctrl | Throttle up, throttle down. Shift held at full throttle boosts. Ctrl held at idle brakes in space |
| Space, C | Vertical thrusters up and down |
| Mouse | Look around. With "Camera auto-follow" on, the view comes back to the nose by itself; off, it stays where you leave it |
| R | Bring the view back to the nose |
| X | Cut the throttle |
| Z | Flight assist on or off |
| J | Warp drive, away from a planet's gravity. As a passenger of a ship whose pilot left, take the pilot seat. Above the air of a planet, where the warp drive is locked, it starts and stops the orbital cruise: a fast flight around the planet at the height you hold. Shift and Ctrl set its speed, Q and E turn, Space and C change the height |
| M or Tab | Map. One flat map, always seen from above with north up, between a list on its left and the details of the selected thing on its right. It has four levels, each a tab with its key: 1 the surface of a world, 2 its system, 3 the stars of its galaxy, 4 the galaxies. Left and right arrows walk the tabs. A system is a diagram, not to scale: the star in the middle, each planet on its own ring, its moons in a row under it. Up and down arrows select one thing, and the list and the map light the same thing. One click on the map, or on a row of the list, selects what it hits and focuses it: the map glides onto it and frames it (a star its orbits, a planet itself and its moons), and the panel on the right shows it. The level stays; Enter or the Open button goes in. A click on bare map keeps the focus, and a drag pans. The panel on the right shows everything known about it, with "Unknown: visit to chart" for what is not, and its actions as buttons that show their keys: Enter opens it, G goes there (or stops the route), H flies home, and for a pin R renames and Delete removes. On a surface P drops a pin in the middle of the map and a right click drops one under the pointer. Wheel, pinch, + and - zoom; drag, two-finger swipe and W A S D pan; 0 shows the whole level, and the Reset view button beside the scale does the same (it is dimmed while the view is already whole); / searches the list; Page Up and Page Down scroll the facts. Backspace or the Back button goes back, and so does a right click on a diagram. Esc goes back out of a place you opened, then closes the map. Select your home planet and press Go ("Fly home"), or press H, to fly home: above it the ship turns onto the course, cruises to the base and glides down into the air, handing back to you a few kilometres short of it for you to land. Pitch up or press J to take the glide back. In the air far from the base it climbs out first; from farther away it sets the course home and cruises on arrival |
| G | Go: engage the autopilot on the course. The line at the bottom of the screen says when it cannot, and why |
| V or F5 | First or third person |
| Right mouse | Leave the landed ship |

The compass at the top of the screen shows north, the home base, the ship, your friends, your pins and the herds you have seen ahead of you, as icons on one row. Names and distances are on the map and on the markers over the world. They fade toward its ends and hide behind you. Pins, the course, home, your ship and your friends also show over the world at their real place, and slide to the screen edge with an arrow when out of view. A marker shrinks, then hides, when you are close to what it marks. Home shows from orbit too, with its distance over the ground; when the planet stands between you and the base its marker stays where the base is, faint, and says so. The HUD shows only what means something where you are: on foot, in the ship, in orbit, in open space or in warp.

The map shows each planet flat and in colour, but only the ground someone has explored. On a server, ground one player uncovers is uncovered for everyone. Right click a place on the map of a planet to drop a pin there. Select a planet or a pin to see its Go button, which sets the course to it.

Rebind every key in Settings > Controls. Keys are bound by their place on the keyboard and shown as your layout prints them: on AZERTY the same keys read Z Q S D with nothing to rebind.

## Worlds

New world asks for a name and a seed. Leave the seed empty for a random world. The same seed always gives the same world.

The game saves where you are, your ship, what you have discovered and the time when you pause, when you quit, and every minute. Continue on the main menu reopens the last world. Worlds lists all of them, where you can rename, duplicate or delete a world.

A world records the version of the game that made it. A world made with 0.10 or earlier lists as "Made with 0.10" and does not open in 0.11. Play on it downloads the 0.10.1 release and opens the world with it (Linux and Windows).

Saves are one small file per world:

- Linux: `~/.local/share/abstractions/worlds/`
- macOS: `~/Library/Application Support/abstractions/worlds/`
- Windows: `%APPDATA%\abstractions\worlds\`

## Play together

Players share one universe: the same seed, the same clock and the same discoveries. A server takes 16 players by default, and up to 1000 when its owner says so. Each player keeps their own robot, ship and companion. What one player puts on the ground lies there for everyone until someone takes it, and the parts of a carcass go to whoever cuts them first.

- **On your network:** in a world, pause and pick Open to LAN. Friends on the same network see the world under Multiplayer, On your network, and join with one click. Close LAN saves the world as usual.
- **On a server:** Multiplayer lists your servers with their players and ping. Space (`space.facile.studio`) is there from the start. Add a server by its address, such as `play.example.com` or `203.0.113.4:24650`. Direct connect joins one without saving it.

The first time you join a server, the game remembers its key, as SSH does, and shows it in a banner. If the key changes later, the game refuses to join and says so. Known keys live next to the settings file, in `known_servers.toml`.

Players talk by voice. Hold H to talk through the air: your voice comes from your robot, fades with distance, carries farther in thick air and less in thin air, sounds muffled behind a hill, and does not cross a vacuum, unless the two of you touch or sit in the same ship. Hold O to talk on the radio: it sounds like a radio, in both ears, with a click and a hiss as it opens and closes and static that thickens as the link weakens. A suit radio reaches across a valley and up to orbit, a few thousand kilometres, until the curve of the planet hides the other player. A ship's dish reaches across the star system, and the base's antennas farther still. When the direct line fails, a ship or the base that sees both of you relays the call. Radio travels at the speed of light, so a call from another planet arrives minutes later as a voice message: the top left corner says who sent it and when it will arrive, and it plays when it does. Options, Audio sets the volume of the voices, the microphone and the open microphone; the Players page of the pause menu sets the volume of each player and mutes them. The game asks for the microphone the first time on macOS. Without a microphone you still hear the others.

A world on a server is saved by the server. The game writes nothing to your local worlds while you play there.

## Host a server

The server is one small program for Linux, x86_64 or arm64 (a Raspberry Pi works). The guide at https://abstractions.facile.studio/server/ walks through every step. In short:

```sh
curl -fsSL https://abstractions.facile.studio/server.sh | sh
abstractions-server
```

Or with Docker:

```sh
docker run -d --name abstractions -p 24650:24650/udp -v abstractions:/data \
  --restart unless-stopped ghcr.io/saravenpi/abstractions-server
```

The first start creates a world with a random seed in `./data` (`/data` in Docker) and prints the address and the key to give your friends. For players outside your network, forward UDP port 24650 to the machine, or point a domain at it. With Cloudflare, the record must be DNS only: its proxy does not carry UDP.

| Flag | Variable | Default | What it does |
| --- | --- | --- | --- |
| `--name` | `ABSTRACTIONS_NAME` | the world's name | Name in the server list |
| `--password` | `ABSTRACTIONS_PASSWORD` | none | Password players must give |
| `--port` | `ABSTRACTIONS_PORT` | 24650 | UDP port |
| `--max-players` | `ABSTRACTIONS_MAX_PLAYERS` | 16 | Players at once, 1 to 1000 |
| `--data` | `ABSTRACTIONS_DATA` | `./data` | Folder of the world and the key |
| `--import` | | | Start from a single-player world file |

`abstractions-server ping <address>` asks a server for its name, players, version and key, and exits 0 when it answers. The world is saved every 30 seconds and on shutdown, with the last 3 copies kept. Players need the same game version as the server: a 0.10 game cannot join a 0.11 server. A server that finds a 0.10 `world.toml` keeps it as `world.toml.0.10.bak` and starts a new world.

To build the image yourself: `docker build -f crates/server/Dockerfile -t abstractions-server .` from the repository root.

## Run

You need Rust and [mise](https://mise.jdx.dev).

```sh
mise run dev
mise run run
```

`dev` builds fast with dynamic linking. `run` builds an optimized release. The release binary has no assets folder: the shader is embedded.

Other tasks: `mise run test`, `mise run check`, `mise run build-release`.

To profile with [Tracy](https://github.com/wolfpld/tracy), build with `cargo run --release --features trace` and connect the Tracy profiler.

## Install

Every release publishes the same three file names, so these links always fetch the latest version:

- Linux, x86_64: https://github.com/saravenpi/Abstractions/releases/latest/download/abstractions-linux-x86_64.tar.gz
- Windows, x86_64: https://github.com/saravenpi/Abstractions/releases/latest/download/abstractions-windows-x86_64.zip
- macOS, Apple Silicon and Intel: https://github.com/saravenpi/Abstractions/releases/latest/download/Abstractions-macos-universal.dmg

The version is in the folder name inside each archive, and in the app's Get Info window on macOS.

### Linux

Extract the archive and run `./abstractions` from its folder.

A tarball cannot register a launcher entry or an icon. To add them, copy the binary onto your `PATH` and the `share` folder into your user data folder:

```sh
install -Dm755 abstractions ~/.local/bin/abstractions
cp -R share ~/.local/
```

That installs `~/.local/share/applications/abstractions.desktop` and the icons under `~/.local/share/icons/hicolor/`. The desktop entry runs `abstractions`, so `~/.local/bin` must be on your `PATH`.

### Windows

Extract the zip and run `abstractions.exe`.

### macOS

1. Download `Abstractions-macos-universal.dmg`. It runs on Apple Silicon and Intel, macOS 11 or later.
2. Open the .dmg.
3. Drag Abstractions onto the Applications folder.

The app is not notarized. Notarization needs a paid Apple Developer ID, so macOS blocks the first launch. Pick one way to open it:

- macOS 14 and older: right-click Abstractions in Applications, choose Open, then click Open.
- macOS 15 and later: try to open the app once. Then go to System Settings, Privacy & Security, scroll to "Abstractions was blocked" and click Open Anyway.
- Terminal, any version:

```sh
xattr -dr com.apple.quarantine /Applications/Abstractions.app
```

You only need to do this once.

## Updates

The game looks for a newer release once per launch, when it reaches the title screen. If there is one, the main menu shows a line such as "Version 0.9.1 is available" and an "Update" entry. Nothing is downloaded until you choose it. "Check for updates" in the main menu runs the check again at any time. To stop the check at launch, turn off Settings > General > Check for updates at launch.

The check is one HTTPS request to GitHub's public releases API. It sends no identifier: only the user agent `abstractions-updater`.

What "Download and install" does:

- Linux and Windows: it downloads the plain binary of the release next to the game, checks its size and its SHA-256, then puts it in place of the running game and offers to restart. You can cancel until the swap. A failure leaves the installed game untouched.
- macOS: the game does not rewrite its own application. It downloads the disk image to your Downloads folder, with the same checks, and offers to open it. Drag Abstractions to Applications as for a first install. If macOS blocks the first launch again, repeat the quarantine step above.
- If the game cannot write to its own folder (a package manager install, a read-only folder), it says so and offers to open https://abstractions.facile.studio instead.

The update replaces the binary only. The `share` folder of the Linux archive (launcher entry and icons) is not touched.

What the checks prove: the SHA-256 comes from a `SHA256SUMS` file of the same release, so it proves the download is whole, not truncated or corrupted. It does not prove who built it. The builds are not signed, so authenticity rests on HTTPS to GitHub alone. The game downloads only from `https://github.com/saravenpi/Abstractions/releases/download/` and follows redirects only to GitHub's own hosts.

### Go back to the previous version

After an update the previous game stays next to the new one as `abstractions.old` (`abstractions.old.exe` on Windows). The new version deletes it once it has started. If the new version does not start, restore the old one by hand:

```sh
mv abstractions.old abstractions
```

On Windows, delete `abstractions.exe` and rename `abstractions.old.exe` to `abstractions.exe`.

## Settings

Settings live in `settings.toml` inside the `abstractions` folder of your config directory:

- Linux: `~/.config/abstractions/settings.toml`
- macOS: `~/Library/Application Support/abstractions/settings.toml`
- Windows: `%APPDATA%\abstractions\settings.toml`

A missing or broken file is replaced by the defaults.

Options, Graphics, Quality sets four presets, Low, Medium, High and Ultra, that set the lighting, the shadows, the grass and the anti-aliasing together. Options, Access, Guide hints sets when the quest step shows: Always, Briefly or Never.

## Logs

Each run writes its log to the `logs` folder beside the worlds, in the data directory, and keeps the last five:

- Linux: `~/.local/share/abstractions/logs/`
- macOS: `~/Library/Application Support/abstractions/logs/`
- Windows: `%APPDATA%\abstractions\logs\`

The log names the version, the system, the GPU and the settings at the start, each settings change, and every frame slower than 50 ms with what happened in it. Settings, General, Debug logging adds the debug lines from the next start; so does `ABSTRACTIONS_LOG=debug`. A debug overlay of the frame times, the counters and the camera can show over the game; no key opens it, the `/debug` command of the dev chat will (0.18.2).

## Source layout

- `src/lib.rs`: root plugin that wires every module together.
- `src/universe`: galaxies, stars, systems and planets, at real size, generated from the seed.
- `src/life`, `src/fauna`: whether a planet lives, its species and food web, and the herds, hunts and calls drawn around you.
- `src/craft`, `src/condition`: the pack, tools and the workshop, and the health of each part of the robot.
- `src/space`: frames of reference, the floating origin and the clock.
- `src/world`: planets as spheres, terrain, chunk streaming, plants and sea.
- `src/home`: the base on the home planet.
- `src/player`, `src/avatar`, `src/gear`, `src/view`: movement, the robot body, the wingsuit and boots, the camera.
- `src/ship`, `src/computer`: the ship, its autopilot, its course and the charts.
- `src/map`: the map, the explored ground, waypoints and favourite places.
- `src/companion`: the second robot.
- `src/audio`: generated music and sounds.
- `src/render`: low-resolution target, sun, sky, atmosphere, clouds, stars and fog.
- `src/effects`, `src/wind`, `src/weather`, `src/speed`: particles, the shared wind, clouds and weather, and what speed does to the picture and the sound.
- `src/screens`, `src/menus`, `src/ui`: states, menus and widgets.
- `src/saves`, `src/settings`: saved worlds and settings.
- `src/update`: the self-update: the check, the download, its checks and the swap.
- `src/net`: multiplayer in the game: sessions, the server list, Open to LAN, and the robots, ships and companions of other players.
- `crates/net`: the multiplayer protocol and the server's logic, without Bevy.
- `crates/server`: the `abstractions-server` program and its Docker image.

## Licence

The source is open to read, and the game is not for sale by anyone.

Abstractions is under the [PolyForm Noncommercial License 1.0.0](LICENSE). You may read the code, play, run a server, change the game and share your changes, as long as none of it is for commercial purposes. You may not sell the game, a copy of it or a game built from it.

Versions 0.10.1 and earlier were published under the MIT License and stay available under it. Font licences are in `LICENSES/`.
