# The map, rethought: audit, design and plan

Written 2026-12-02 by `map-3d`, from the code of `next-0.14`. Nothing here was measured on a running game: every count comes from reading `src/map` and `src/computer`.

Owner request: "improve the map to have a 3D interactive map that we can zoom in and zoom out, with a better interface as well", then "I mean also a 3D map of the space, maybe the globe can stay 2D [...] the map is really hard to use at the moment, same for the right sidebar, maybe we should rethink the whole thing from scratch".

## 1. Why the map is hard to use today

The screen is one screen already: `src/computer` owns the shell, the charts of a system, a galaxy and the universe, the search and the card; `src/map` owns the flat map of a planet, the pins and the players. The two halves were joined, not designed together. That is where the trouble comes from.

### 1.1 What each common task costs

| Task | Steps today | Where the player guesses |
| --- | --- | --- |
| Find where I am | 0 on a planet: the map opens on the player, a "You" mark. In space: the arrow of the ship on the system chart | No line says the body and the coordinates of the player. The coordinates on screen are those under the pointer. After a pan, the key that comes back to the player is `0`, and nothing on screen says so |
| Find home | No direct way. The Home control in the header flies home, it does not show home. On another planet the player goes up a level, finds the home planet, double clicks it, then looks for the house mark | "Home" reads as "show me home" and does "fly the ship home" |
| Set a course to a planet | From the planet map: Backspace (not on screen) or a click on the path, then a click on the planet or its row, then Go: 3 steps. Or `/`, the name, Enter | The level must change before the planet can be picked |
| Set a course to a pin | Scroll the side panel past the facts of the card to the pins, click the pin, click its Go button | Two Go buttons at once: the card's Go acts on the selected place, the pin's Go on the pin. The pin's Go shows the Go key, but the key runs the other Go (`computer/keys.rs action_keys` reads the board only). This is a bug |
| Drop a pin | `B` at the feet (in the legend), or a right click on the map (said only in the empty text of the pins) | The right click is invisible once a pin exists |
| See what is near | Nothing. The system list runs outward from the star, not from the player. Pins give a distance, but sit under the facts | |

### 1.2 What is hidden

Backspace goes up a level. `0` recentres. W, A, S, D and the arrows pan. A double click goes into a place. A right click drops a pin. None is on screen: the legend has four entries (Select, Pin, Zoom, Close).

### 1.3 What is duplicated

- Three selections: the row of the board (`Board::cursor` with `MapView::picked`), the pin (`Places::selected`) and the marker of the flat map (`Surface::chosen`). They can all be set at once and each shows its own details.
- Two details blocks: the card of the place, and the foot of the pins with its own three buttons.
- Two lists with two scroll rules: the results are a window moved by the keys and the wheel, the facts, pins and players are a scroll area. The wheel does one or the other by where the pointer is.
- The search filters places only. Pins and players are not found by it.
- The path over the map and the list both move between levels.

### 1.4 The charts

The charts are flat, seen from above, and not to scale: a system is drawn with the logarithm of the distance, moons sit on fake tiny orbits. Each chart is its own level with its own lens, and the wheel never crosses a level, so "zoom out to see more" stops at an invisible wall three times between the ground and the universe.

## 2. Design

### 2.1 One view of space, in 3D (`src/map/space`)

- The level stays `Level::Chart`. The resource `space::Orbit` says whether the charts are shown in 3D (`on`, the default) or flat, and holds the camera. `map::flat_chart` gates the pointer of the flat chart, `space::in_space` gates the 3D view.
- The scene is the rows of the board (`Board::lines`): each row has its place in the universe (`Line::at`, from `Universe::star_position`, `PlanetSpec::position(time)` and `GalaxySpec::locate`). The star, the planets and the moons are at their true places at the current time. An orbit passes through its body and turns around its star or planet in the plane of the orbits. Stars of a galaxy and galaxies are at their true places in 3D. The ship is at `Board::ship`. Home, friends, pins and the end of the course are placed by `menus::Resolver::in_universe`. The course is a row of points from the ship to its target.
- The camera (`space::eye::Eye`) looks at a focus, a `UniPos`, from a distance in metres, with a yaw and a pitch. Every place is measured from the focus in f64 and divided by the distance, so one projection holds a moon (1e5 m) and the galaxies (1e24 m). A body smaller than its mark is drawn as its mark (the sizes of `computer::side`), so it never vanishes; nearer than that it is drawn at its true size.
- Drawn with nodes of the interface, not with a camera of the engine: `Eye::project` is a plain perspective, a body is a flat square, an orbit is 48 points, the course 32. Flat-coloured balls on a second `Camera3d` would give the same picture, and this way nothing of the renderer and no shader is touched, the pure maths is tested headless, and it costs nothing while the map is closed. The pools (`space::layer`) are spawned with the map and only moved.
- Left drag turns. Right drag, W, A, S, D (and the arrows over the map) slide the focus in the plane of the orbits. The wheel, the pinch and `+`/`-` zoom on the focus. A click selects (the row of the list: one selection) and the focus eases onto it and follows it. A double click goes into the place, as on the flat chart. `0` frames the chart again. `O` looks from straight above with north up, which is the picture of the flat chart. `P` swaps the 3D view and the flat chart.
- Zooming is continuous across the levels (`space::shift`): past six reaches of a system the board opens the galaxy around its star, past six radii of the galaxy the universe; zooming in onto a star (two reaches) opens its system, onto a galaxy (three radii) its stars, onto a planet (2.5 radii) its flat map. The camera does not move when the rows change. Back from a flat map frames the system again.

### 2.2 The planet stays flat

The flat raster and its tiles stay as they are: zoom toward the pointer, drag to pan, `0` on the player. They are reached by zooming into a planet in space, by a double click, or by a click on a row of the Here group.

### 2.3 One list, one detail, one action

The side panel, top to bottom:

1. The search line.
2. One list that scrolls, in groups: Places (the rows of the board, first because they are what the search line filters and what the arrows move through), Here (You, Home, Ship, each with its distance; a click shows it on the flat map of its planet), Pins, Players. The list takes two thirds of the free height, the details one third.
3. The details of the one selection: a place (name, kind, Go with its key, the sentence, the facts) or a pin (name, Go with its key, Rename, Remove).
4. The legend, with every key of the screen.

One selection: picking a pin lets go of the place and picking a place lets go of the pin. Go and Enter act on what is selected.

## 3. Slices

Nothing here was compiled or run: see the report of the branch.

| Slice | State | Notes |
| --- | --- | --- |
| (a) Shell and side panel on the flat planet map | Done, commit 1 | One list, one selection (`map/choice.rs`), one details block (`computer::section::details`), full legend, the Here group (`map/here.rs`). Go and Enter act on the selected pin (the bug of 1.1 is fixed). The search still filters places only. The path over the map stays |
| (b) 3D system view with selection and course | Done, commit 2 | Bodies are flat squares in `ACCENT` (selected), `TEXT` (visited) or `TEXT_2`, as the marks of the flat chart. No light, no texture, no star colour |
| (c) Galaxy and universe, continuous zoom | Done, commit 2 | The rows swap in one frame: `Board::open` empties the rows until the board fills them again, so the picture can blink for a frame at a change of level |
| (d) Globe | Not done | See 4 |

## 4. What is left, and the seams

- The globe and lit bodies. Seam: `space::layer::space_layer` is a stack of pools over the map. A picture drawn by a `Camera3d` into an image (the pattern of `craft/ui/doll.rs`) goes under the pools as one more child, with its camera set from `Eye::basis` and `Eye::dist` (positions divided by the distance, like `Eye::project`). A planet whose ball is large on screen can then take a copy of the sky's `render::bodies::BodyMaterial` (its baked surface, relief, sea, season and night side), with `orb.w = 0`. `render::bodies` must first export a way to read the material of a body. `draw::balls` then hides the square of a body the camera draws.
- Round bodies. The rule test of the map (`map/rules_tests.rs`) still bans `BorderRadius` on this branch. Once the radius tokens are merged, the balls take a full radius in `space::layer::square` and `draw::balls`, one place each.
- Glass and pills (direction of 2026-12-02): the surfaces to switch are one function each. The side panel: `computer::view::side`. A row of the list: `map::side::strip` and `computer::section::row_node`. The details card: `computer::section::details` and `map::side::pin_card`. The buttons: `map::side_buttons::button_node` and `ui::frame`.
- Zoom toward the pointer. The zoom is on the focus: click a body, then zoom.
- Marks in the 3D view have no names of their own: the ship, home and the players are named in the list.
- The flat charts (`computer/draw.rs`, `chart.rs`, `scale.rs`, `moons.rs`, `orbits.rs`, `rim.rs`, `labels.rs`, `pointer/`) duplicate the 3D view once it is proven in play. They are kept behind `P`, as the fallback, and because the minimap's space view shares `orbits.rs`. Plan: after the owner has played the 3D view, remove `P`, `computer/pointer` except `tap`, `draw.rs`, `chart.rs`, `scale.rs`, `rim.rs`, `labels.rs` and their tests, and keep `Board`, `rows.rs`, the card, Go and the atlas, which the 3D view reads.
- The search still filters places only.
- The path over the map still exists beside the list.
- Clustering: names that would overlap are left out by rank, marks are not merged.

## 5. Against the map requirements of `ui-review-0.14.md` (section 4)

Read after the code was written. What this branch covers, and what it does not.

| Requirement | State |
| --- | --- |
| M2 one selection | Partly: a place or a pin, never both. `computer/hold.rs` and the cursor of the list are kept |
| M6 complete legend | Partly: every key and gesture is named, but the legend is fixed, in the side panel, and does not follow the selection |
| S1 orbit around a pivot | Partly: left drag turns, right drag slides in the plane, no roll, pitch held between 3 and 90 degrees. The zoom is on the focus, not on the pointer, and a free pivot draws no cross |
| S2 back to me, north up | Partly: `0` frames the chart again, `O` looks from above with north up. No key eases onto the player |
| S4 continuous zoom | Universe, galaxy, system and into the flat map of a planet. The wheel on the flat map still stops at the whole planet: Backspace goes out |
| S7 labels never overlap | Own rule in `space::draw::named`: selected, hovered, then the order of the rows. `computer/labels.rs` is not reused |
| S9 one route | The course is a row of `ACCENT` points. A blocked course is not dashed |
| S14 opens on me | As before: the ground on a planet, the system in space |
| S15 eased camera | Eased at 12 per second. `Reduce motion` is not read |
| S16 keyboard alone | `+`, `-`, W A S D, arrows in the list, Enter. No key turns the view |
| S17 flat key | `P` shows the flat chart of today, `O` the 3D view from straight above |
| S19 distances on rows | The Here rows and the pins. Place rows keep their line of facts |

Not covered: M1 (the map as the page, edge to edge), M3 (a card only while something is selected), M4 (the list as a drawer with filters), M5 (global search), M7, S3 (reference plane and drop lines), S5 (moons only of the selected planet), S6 (marks by state), S8 (trail), S10 (the 3D view is to scale, so inner planets sit close to their star until the player zooms; the review asks for the logarithmic spacing), S11 (orientation mark), S12 (filters), S13 (pins at every level, more than eight), S18 (inertia after a turn), and all of 4.5 (globe, edge arrows, explored share).
