# Abstractions 0.19.0: clean graphics, new planet, combat

Plan written 2026-12-06. Integration branch `lead-0.19` (worktree `~/Code/Sara/Abstractions-lead`), cut from `main` 7c9c97a8 with `planet-019` (21598df9) and `combat-plans-019` (c198d7a8) merged. It built clean on the M2.

## What the owner sees today

1. Lines and shapes flash on screen, and meshes flicker.
2. Sometimes a green screen.
3. Hard lag and freezes, worst when something new appears (the 1.8 s freeze at the first animal).
4. Lights and shadows look bad and glitchy.
5. Splashes and particles show up when flying the ship.
6. On Windows, a friend saw the game but no HUD.

## Causes found so far

| # | Symptom | Cause | Evidence |
|---|---|---|---|
| A | Stray triangles, flicker (Metal) | Bevy 0.19+ bug: a view that loses a binned phase keeps stale unpacking jobs. Triggered by shadow-casting point and spot lights, which 0.18.2 added (cave lights, robot lamp, exhaust beam) and toggles at run time | https://github.com/bevyengine/bevy/issues/25595, fix https://github.com/bevyengine/bevy/pull/26095 (open, 19 lines), `src/world/caves/shade.rs:79`, `src/avatar/lamp.rs:45`, `src/ship/exhaust/lights.rs:156` |
| B | Wrong geometry on Metal | Removing `DepthPrepass`/`NormalPrepass`/SSAO from a camera at run time | https://github.com/bevyengine/bevy/issues/26273, `src/render/shade.rs:47-61` toggles them by height and sheath |
| C | Splashes in flight | Sea spray scales with speed squared at any height: at 300 m/s it fires up to ~98 m over the sea | `src/effects/water/wash.rs:35`, `throw.rs:88-91,184` |
| D | White flecks in flight | Ambient particles turn to snow above 55 m whatever the air temperature | `src/effects/pick.rs:74` |
| E | Frozen spray after climbing | Water and soft-sheet systems stop when the ship leaves the surface frame, live sprites stay drawn | `src/effects/water/mod.rs:65`, `src/effects/soft/mod.rs:165` |
| F | 1.8 s freeze at the first animal | Skinned pipelines compile in play; the first warm-up try crashed Metal (speck drawn before its joint buffer) | branch `planet-skin-warm` 1f0b8d58, never compiled |
| G | No HUD on Windows | No Windows-only code path. Leading cause: the 1280x720 window at 125-150% scaling is taller than the screen, so the bottom HUD sits under the taskbar. Also F1 hides the HUD | `src/lib.rs:44-55`, `src/screens/gameplay.rs:86`. Ask for `%APPDATA%\abstractions\logs\` |
| H | Terrain wrong on Windows | DX12 applies morph targets to the wrong vertices; the new terrain LOD uses morph targets | https://github.com/bevyengine/bevy/issues/26798 |
| I | Green screen | Underwater fog turns on below the sea-level sphere with no water there (pits, basins, shore) | `src/render/murk/gauge.rs`, `murk.wesl:54` |
| J | Crawling lines | The 540-row game image is stretched by a fractional factor (2.67x at 1440 px) with nearest filtering | `src/render/lowres.rs:52-61`, `src/ui/camera.rs:121` |
| K | Stray triangles | Meshes edited in place are reallocated, but still entities keep stale slab offsets | `bevy_render` allocator.rs:643, `bevy_pbr` mesh.rs:1957; writers in foam, combat, soft, signs, cockpit drops, clouds |
| L | Lights and shadows | Cloud shade dims the global sun, one cascade on Low, default normal bias, shelter added after the clamp, sun shadows pop at sunrise, mirror exposure fixed | `render/daylight/track.rs`, `lighting/quality.rs`, `ground.wesl:120`, `lighting.rs:80`, `sea/mirror` |
| P | Probe shows only the loading screen on the Mac | The probe's boot stage moves on before the new loading cover (173dc812) lifts; macOS also throttles a window behind the terminal | `examples/probe/boot.rs:78-106` |

## Workstreams

Each workstream is one agent in its own worktree and branch, off `lead-0.19`. Agents do not compile (AGENTS.md, The loop). The lead builds one branch at a time on the M2, runs the tests of the area and the probe on Metal, and sends errors back. File ownership does not overlap.

### W1 render-stable (causes A, B)
- Vendor `bevy_render` and `bevy_pbr` 0.20.1 from the registry under `vendor/`, apply PR 26095, wire them with `[patch.crates-io]`. Record the upstream PR and "drop at the next Bevy release" in `vendor/README.md`.
- Never add or remove prepass components at run time. The game camera gets `DepthPrepass` and `NormalPrepass` once at spawn. SSAO stays a startup choice from the setting, applied at the next camera spawn, not toggled by height.
- Stop flipping `shadow_maps_enabled` on point and spot lights every time a setting or a distance changes. A light is born with or without shadows. The cave twins keep their cross-fade.
- Owns: `vendor/**`, `Cargo.toml` patch section, `src/render/shade.rs`, `src/render/camera.rs`, `src/world/caves/shade.rs`, `src/avatar/lamp.rs`, `src/ship/exhaust/lights.rs`.

### W2a glitch-fix (causes I, J, K)
- Murk only where real water is at the camera; integer upscale of the game image; one system marks a `Mesh3d` changed when its mesh asset is modified; NaN guards in sheath, clouds and starfield shaders.
- Owns: `src/render/fresh.rs`, `lowres.rs`, `tune.rs`, `murk/**`, `fog.rs`, `src/ui/camera.rs` scaling, the four guarded shader lines.

### W2b light-clean (cause L and the architecture)
- Animals lit like the ground, so clouds shade per pixel and the global sun stops dimming. At least 2 cascades, bias scaled with texel size, a faded sun-shadow switch, mirror exposure from the metered value, shelter inside `relit_under`.
- One shared lighting function, one height-above-sea, `render/common.wesl` for the repeated helpers.
- Owns: `src/render/lighting/**`, `src/render/daylight*`, most `.wesl` files, `src/fauna/cover/**`, `src/settings/shadows.rs`, `src/world/sea/mirror/`.

### W3 skin-warm (cause F)
- Finish `planet-skin-warm` on top of `lead-0.19`: upload the skin at least one frame before the speck shows, cover every Cover (fur, scales, bare, shell, horn, wet), the tufts and the head trims.
- Done only after a probe run on Metal past the wake and through zoo seed 1 with zero `Validation Error` lines.
- Owns: `src/render/warm*.rs`, `src/fauna/skin/**` (warm hooks only).

### W4 ship-fx (causes C, D, E)
- Bow spray only within one hull size of the water; spread and mist radius from the surface, not the height.
- Snow only in cold air.
- Park drops and clear the sheet when the ship leaves the surface frame.
- Add a probe stage: 300 m/s, 80 m over open sea, chase view.
- Owns: `src/effects/**`, `src/ship/churn.rs`, `examples/probe/dust.rs`.

### W5 windows (causes G, H)
- Open the first window maximised (or sized to the monitor work area).
- Pick the backend in code: Vulkan first on Windows, DX12 fallback, with a launch option to force one; log the choice.
- A `workflow_dispatch` job on `windows-latest` that builds the probe and shoots the title, wake and HUD stages (DX12 WARP if no Vulkan), uploading the screenshots.
- Owns: `src/lib.rs` window and render plugin setup, `.github/workflows/windows-probe.yml`.

### W6 together (handoff items)
- Wire `player::puppet_body` into the remote robot spawn, so friends' robots are solid.
- Put `net::GuestReady` into the loading cover.
- The owner tests both by hand in multiplayer.
- Owns: `src/net/**` spawn side, `src/player/puppet*`, `src/screens/ready.rs`.

### W7 probe-mac (cause P)
- The boot stage waits until the loading cover has lifted (the readiness test holds and `WarmUp` went Hidden then Idle), then the wake stage shoots.
- The probe raises its own window on macOS at start, so Metal presents frames.
- Owns: `examples/probe/**` except `dust.rs`.

## Order

1. W7 first; without a working probe nothing visual can be checked on Metal.
2. W1, W3, W4, W5, W6 in parallel. W2 starts when the audit lands.
3. The lead merges one branch at a time: build, area tests, probe stages (`climb`, `descent`, `dive`, `dust`, `zoo`, `cruise`, `tour`, a cave), zero `Validation Error`.

## Release gate

- `cargo fmt --all --check`, clippy `-D warnings` on the workspace, `cargo test --workspace --features dev` (skip only `flat_output_is_frozen` on macOS), `filet check .`.
- Probe on Metal: the stages above, screenshots read by the lead, no stray triangles, no green frame, no splash in flight.
- The Windows probe job: HUD visible in the screenshots.
- Dry run of `release.yml` on a throwaway branch, then merge to `main`, tag `v0.19.0`, `CHANGELOG.md` and `ROADMAP.md` updated.
- Protocol: bump only if W6 changes the wire format; then the server image is redeployed.

## Not in 0.19 without the owner's go

fangafunk-58's four creature items (`roadmap-proposals/fangafunk-58.md`) and the 18 proposed polish bullets in `ROADMAP.md`.

## Owner feedback on the 0.19 test build (2026-12-06)

The owner played the dry-run build (lead-0.19 at 3ec4a0cb) and liked the smooth textured terrain. Release held until these are fixed and a new test build is played.

| # | Report | Branch |
|---|---|---|
| O1 | Rocks bigger than mountains near home, popping in at close range | `fix-giant-minerals` (6b6c29a8: rock size capped at 3x above the rock line) |
| O2 | The feet must rest on the smooth drawn ground, on terrain and in mined holes | `fix-walk-collide` |
| O3 | Cave mouths: floating rock rings, odd rocks, steep slopes, terrain drawn over the opening with no collision; floating stones and blob walls inside | `fix-cave-mouths` |
| O4 | Cave walls untextured, cave lights look bad, mushrooms unrealistic and not harvestable | `fix-cave-look` |
| O5 | Green cast on the shaded side of creatures | `fix-green-shade` |
| O6 | Horns through the mouth, a spike pointing forward | `fix-horn-mount` |
| O7 | Dead bodies: head held up, a lone leg's hip not turned (red since 0.16) | `dead-lie` |
| O8 | On respawn the ground or water rose through the base above the torso, then settled | `fix-respawn-rise` |
| O9 | Tree leaves look transparent and invert the colour behind them | `fix-leaf-blend` |
| O10 | Swimming in first person shows the body with no head; no swimming sounds | `fix-swim` |
| O11 | Chunks popped on a fast low turn (regression of 05e4f046) | `review-019` (7066b4db) |
| O12 | Craft a flashlight from real resources; darkness is truly dark where no light reaches (night, dark planets, caves) | `feat-flashlight` |
| O13 | Realistic water: shore borders from altitude and orbit, shallow-to-deep colour, no pixel-art water look, smooth performance; researched online | `feat-real-water` |
| O14 | Fur shells and soft sprites read the background prepass normals like the leaves did | `fix-fur-prepass` |
| O15 | Walls inside cave tunnels that draw but have no collision | `fix-cave-mouths` (continued) |
| O16 | Base door opening and closing sounds | `feat-door-sound` |
| O17 | Stand on and climb a giant; carried by its motion | `fix-ride-giants` |
| O18 | Bosses use only spit and stomp, are trivially dodged by jumping, cannot reach a target under their legs | `feat-boss-moves` (moves), `feat-boss-brain` (choice, positioning) |
| O19 | Small creatures just as easy: same fixes as O18 | `feat-boss-moves`, `feat-boss-brain` |
| O20 | C roll looks bad, has no dash, rolls in place when standing; no discoverable slide | `feat-roll-dash` |
| O21 | Map: clicking a body does not focus it; left sidebar flickers | `fix-map-focus` |
| O22 | Through the ship windows (first person) planet surfaces look smooth and wet | `fix-wet-look` |
| O23 | Cave entrances: big flat angular slabs around the mouth | `fix-mouth-shape-2` |
| O24 | Minerals untextured and plain: redesign all minerals with textures | `feat-mineral-look` |
| O25 | Shrooms still low poly; hanging cave plants are bare triangles | `feat-cave-flora` |
| O26 | Base looks like a toy house: needs real outpost design and textures | `feat-base-look` |
| O27 | Spatial audio weird; make audio more realistic | `fix-audio-real` |
