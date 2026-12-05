# Working in this repo

Abstractions is a space exploration game written in Rust on Bevy 0.20. This file tells a coding agent how to build, check and change it. Read it before your first edit.

## Layout

| Path | What it holds |
| --- | --- |
| `src/` | The game crate, `abstractions`. One folder per area, see below. |
| `crates/net` | The multiplayer protocol and QUIC transport, shared by the game and the server. |
| `crates/server` | The dedicated server binary. |
| `assets/` | Fonts and other files the game embeds. |
| `packaging/` | Per-platform bundling for releases. |
| `docs/` | Design contracts and handoff notes. |
| `handoff/` | Notes of the 0.11 work: owner requests, plans, formats and design specs. |
| `examples/probe/` | The probe: drives the real game through a tour and saves screenshots. The lead runs it. |
| `ROADMAP.md`, `CHANGELOG.md` | Where the game is going, and what each version changed. |

Areas of `src/`, from the base to the top. A lower area must not import a higher one.

| Layer | Areas |
| --- | --- |
| Base | `universe`, `life`, `space`, `climate`, `sim`, `combat` (the shared vocabulary of a fight: Bevy only), `condition`, `speed`, `settings`, `saves` (model) |
| Drawing | `render`, `weather`, `wind`, `ui` |
| World | `world`, `home`, `effects` |
| Actors | `player`, `view`, `gear` (wingsuit and boots), `avatar`, `companion`, `fauna`, `craft`, `audio` |
| Navigation | `computer` (charts and the course), `map` |
| Ship | `ship` |
| Session | `net`, `update` |
| Guidance | `journey` (the achievement tree and the quests; it reads `screens::playing` and `screens::in_control`, as the areas under it do) |
| Screens | `menus` (with `menus/hud`), `screens` |

Some imports still point upward today, for example `screens` using `menus::Menu`. Do not add new ones. A type that two layers need belongs in the lower one.

## Commands

Run through `mise` where a task exists. The lead runs these. Agents do not: see The loop.

| Goal | Command |
| --- | --- |
| Play a dev build | `mise run dev` |
| Check on every save | `mise run watch` (bacon: `c` clippy, `t` tests, `n` net tests) |
| Edit systems in the running game | `mise run hot` (needs `dx`, the Dioxus CLI; its own cache in `target/hot`, about 30 minutes to build the first time) |
| Test one area | `cargo test --features dev --lib -- gear::` |
| Test the net and server crates | `cargo test -p abstractions-net -p abstractions-server` |
| The full gate | `mise run check` |
| See what makes a build slow | `mise run timings` |

The `dev` feature links Bevy dynamically. A dev binary only starts through `cargo run --features dev`, not by its path.

## The loop

Agents never compile. On the night of 2026-11-20 eight agents each ran a Bevy build at once and the build machine crashed. Since then the lead builds one branch at a time, and agents work without a compiler.

An agent may read and edit files, use `git` in its own worktree, run `cargo fmt --all` and run `filet check .`. An agent must not run `cargo build`, `check`, `clippy`, `test` or `run`, `bacon`, a `mise` task, `dx`, the probe, Xvfb or `rustc`, and must not kill a process.

1. Read the code that you change and the code around it. Check every type, import and signature, and every Bevy 0.20 API in `~/.cargo/registry/src/*/bevy*-0.20*`, by reading.
2. Write the change and its tests, as if you could not compile.
3. Before you commit: `cargo fmt --all`, then `filet check .`.
4. Report which tests to run (exact filters), which probe stages to run (`PROBE_STAGES` and the env), and what to look for on each screenshot.

Who checks what:

| Who | Checks | When |
| --- | --- | --- |
| An agent | Reads its change through, rewrites the tests it touches, runs `cargo fmt` and filet | Before each commit |
| The lead | It compiles, clippy, the tests of the areas touched, the probe, then the full gate: every test of the workspace | One branch at a time, after merging, before anything reaches `next` |
| The owner | Feel and looks: flight, camera, animation, plants, interface | As soon as the work lands, in a dev or hot build |

The lead drives the probe: `SMOKE_SEED=1 SMOKE_DIR=<dir> cargo run --features dev --example probe`, with stages picked by `PROBE_STAGES` (`water,grass,fauna,tour,zoo`). Passing tests are not enough: on 2026-11-20 every fauna test passed while the owner saw no animals in the game. An agent that changes something the player sees says in its report exactly what to look at.

The lead sends back the compile errors, the test output and the screenshot paths, and the agent fixes and reports again.

A change anywhere in `src/` rebuilds the whole game crate. The lead batches builds.

## The gate

The lead runs all four before a branch reaches `next`. An agent runs only `cargo fmt --all` and `filet check .` before a commit:

```sh
cargo fmt --all --check
cargo clippy --workspace --features dev --all-targets -- -D warnings
cargo test --workspace --features dev
filet check .
```

- `filet check .` must show nothing beyond the four `gen.config.inert` warnings on `filet.yml`.
- On macOS, `world::scatter::tests_frozen::flat_output_is_frozen` fails because of float rounding. CI runs on Linux, where it passes. Skip it locally with `-- --skip flat_output_is_frozen`. Skip no other test.
- Run `cargo fmt` before `filet`: formatting can push a function past its line limit.

## Code rules

`filet.yml` enforces most of these.

- A file has at most 250 lines and 8 functions. A function has at most 30 lines, 5 parameters, nesting 4 and complexity 10. Lines stop at 120 characters. A module that outgrows its file becomes a folder.
- No comments inside function bodies and no inline comments. No TODO.
- Every item, public or not, has a `///` doc comment. Every file starts with a `//!` module doc. Write plain, short sentences that say what the thing does.
- Tests live in their own files: `foo_tests.rs`, `tests_foo.rs` or a `tests/` folder. Shared test setups are `rig.rs` or `stage.rs`.
- No dead code. Delete what a change stops using.
- No new dependency without asking.
- Never weaken or delete a test to make it pass. When a change replaces a behaviour on purpose, rewrite the test to assert the new behaviour and say so in your report.
- Values come from physics where they can: gravity, air and sizes follow from the planet. Tuning constants live in a `tune.rs` with a doc comment that gives the unit.

## Bevy rules

- One plugin per area, registered in that area's `mod.rs`.
- Gate every system with a run condition. Nothing runs every frame without a reason.
- No allocation per frame in hot paths. Reuse a `Local<Vec<_>>` or `Local<String>`.
- Two queries in one system that reach the same component mutably need `Without<T>` filters. Otherwise the game panics at startup with error B0001, and every test that builds the app fails with it.
- Order systems through the existing sets, such as `ShipSet`, `ViewSet` and `MarkerSet`. Do not read last frame's `GlobalTransform` for something this frame moved.
- Shaders are `.wesl` files beside the code that uses them.

## Design rules from the owner

Direction of 2026-11-20, changed on 2026-12-02: black and white frosted glass, pill buttons and rounded containers, close to muse, the owner's own design system. Sizes, spacing and radii live in `src/ui/theme.rs`, colours in `src/ui/theme/tone.rs` (read as `theme::TEXT`), durations in `src/ui/motion.rs`, icons in `src/ui/icon.rs`.

- No borders anywhere: no decorative border, outline or edge line around a card, a panel, a button, a field or any container. Tell surfaces apart by fill, tone, blur and space. A ring or a line is allowed only where it does a job nothing else can do, and each one is named with its reason in the allow-list of `src/menus/tests/rules.rs` (`ring`). Today the list has one entry: the edge of the "Edged white" crosshair. The keyboard focus is shown by the `FOCUS` fill, not by a ring.
- Shapes come from four radius tokens. Buttons are pills: `RADIUS_PILL`. Rows, fields, slots and tiles take `RADIUS_S` (8), cards, tooltips and toasts `RADIUS_M` (16), panels and dialogs `RADIUS_L` (24). The game picture, the map pictures, the title pictures, meters and thin rules stay square: they are pictures and measures, not containers. The minimap is the owner's exception: its square takes `RADIUS_M`, and its moving ground is cut to it by `ui::RoundedImage`. A picture that fills a rounded container is clipped to that container's corners, so no square corner shows: the surface map covering its panel takes the panel's `RADIUS_L` through `ui::backdrop_frame()`. Write a radius only as `BorderRadius::all(px(theme::RADIUS_M))`, on one line: a test reads the code.
- Glass: a full screen is the blurred, darkened game (`Blurred` on `SCRIM`), and a panel on it is `ui::glass()`, the light `GLASS` fill; a card on a panel is `ui::glass_card()`, `GLASS_RAISED`. Glass has no edge: its depth is the blur, the tint and the tone step. The blur follows the rounded corners of its node.
- The font is Undefined Medium only. Never bold text: the game font renders badly in bold.
- The in-game HUD over the live world has no panels and no strips, and its elements pad nothing: each starts on the edge margin. Its texts and icons carry the HUD shadow, `HUD_SHADOW` in `src/ui/theme.rs` (the panel tint at 50 percent, 1 physical pixel down and right at 720, 2 at most from 1440, given by `ui::shade` to everything under an `OverWorld` root); text in `WARN` or `DANGER` carries `HUD_SHADOW_WARN` (70 percent). HUD text is `TEXT`: `TEXT_2` is too faint over a bright sky without a panel (only the numbers of the hotbar slots not held stay `TEXT_2`, on their slot fill). Nothing drawn on a picture (the minimap, the map) casts a shadow: mark it `Unshaded`. The hotbar slots keep the very light `SLOT_FULL` and `SLOT_EMPTY` fills. Full screens (menus, map, pack, workshop, field guide, pause, settings) keep their panels: `PANEL` over the live world, `GLASS` on top of `Blurred`, and no shadow. Never a `BoxShadow`.
- The interface is black and white. No blue, and no hue in chrome: a token is a grey, white or black, and a test reads the token file. Hue is kept for meaning and stays rare: `PIN` marks pins, `WARN` a blocked course, weather and heat warnings and a frame under 50 percent, `DANGER` a frame under 25 percent and a broken part, and a friend has one colour per player. Use no other colour in interface chrome. Colour is free in the map picture.
- State is told by fill and shape, one token each. Text is `TEXT`, secondary text `TEXT_2`, disabled text `TEXT_OFF`. A control at rest has no fill, or `GLASS_RAISED` for a field or a slot. Under the pointer it takes `HOVER`, with the keyboard focus `FOCUS`, chosen `SELECT`, held down `PRESSED`: each step is a stronger white. The primary action of a group is a filled white pill with `INK` text (`Primary`, set by `action`, `item` and `link` for a label of `Tone::Accent`): `PRIMARY` at rest, full white `ACCENT` while it is the current one. Use one per group. The course is white `ACCENT` too and is told from home, the ship and the pins by its `Go` icon, by ranking first where marks meet, and by its name on the map; home and the ship use `TEXT` and differ by icon shape.
- Icons are real pictures from `crate::ui::Icon` (Material Symbols Sharp, square, no round caps). No black box behind an icon. Every icon has a name in words somewhere on screen, and an icon-only control carries a `Tip`. The top compass is the exception by owner decision: its marks are icons with no name, named on the map and by the marker over the world. Each icon has its distance on the line under the bar, short from `ui::units::distance_short` ("340 m", "1.2 km"), 16 px in `TEXT`. A mark never leaves its bearing: where two meet, the one that ranks first is opaque in front, the other at 40 percent behind, and a distance that would print over another is left out.
- Type scale 16, 20, 32, 72 at the 720 pixel reference, at most three sizes on one screen. `UiScale` scales the whole interface with the window height, and by the HUD size (Options, Accessibility) while the HUD shows: `ui::HudShown`, set by `menus::hud`. Place every HUD element in logical pixels and it follows.
- Margins are generous and on the spacing scale `S1` to `S6` (4, 8, 16, 24, 32, 48). The screen edge is `S5` (`EDGE`) for panels and full screens, and `S3` (`HUD_EDGE`) for every element of the in-game HUD. Panels pad `S4`; the in-game HUD has no panel and pads nothing. Every position is a multiple of 4.
- A key hint shows only for an action the player cannot find by looking or clicking, and only where that action works now. Show no hint for what a click or a visible button already does, for Esc or closing, for a mouse button on something clickable, for scrolling, or for a key the screen's own controls already show.
- A screen shows 3 key hints at most, in one quiet footer line at the bottom. Never repeat a hint inside a card, a row or a tooltip. A tooltip says what a thing is, not which key does it. The hotbar numbers and the in-world prompt (one verb and its key for the thing under the crosshair) stay. The full list of keys lives in Options > Controls.
- Every empty state says why, in words.
- What the HUD shows depends on where the player is: `menus::hud::context::shown` is the one rule. Never show a reading that means nothing where the player stands.
- What the player sees is real: every light, cloud and landmark is an object at that place. Nothing is decoration.
- No dev tool takes a key, least of all a function key: the owner's keyboard has none. A dev action is a command of the chat (T, then `/name`), in `src/menus/hud/chat/commands/`, compiled only with `cfg(feature = "dev")` so no player can cheat with it. Function keys stay for player actions only.

## Commits

- Conventional Commits: `type(scope): summary`, imperative, lowercase, no trailing period, under 72 characters.
- The scope is the area touched, such as `map`, `gear` or `net`.
- No co-author line and no "Generated with" line.
- One logical change per commit. Update `CHANGELOG.md` and `README.md` when the player would notice the change.

## Several agents at once

- Each agent works in its own git worktree, on its own branch. Never commit on `next` or `main`: the lead merges.
- No agent builds. The lead builds one branch at a time.
- Do not push. Report the commit hashes, the tests and probe stages the lead should run, and what you could not check.

## Releases

A release goes from `staging`, the integration branch of the release: the lead merges the branches into it, runs the full gate, a dry run of `.github/workflows/release.yml` on a throwaway branch, then merges it to `main` and pushes the tag `vX.Y.Z`. The tag builds every platform and the server image.
