# Plan for 0.14.0: review and polish before release

Owner request of 2026-12-03: review the whole game, plan, then release a clean, polished, fast 0.14.0 with coherent rules, a clean UI, coherent minerals, a great fight, good sounds and animations, a map that feels natural, nice biomes and forests, better caves, pickaxes, and movement on slopes and in concave places that is not weird, for the robot and for animals.

Nine read-only reviews ran first. Their reports are the source of each stream below.

| Stream | Branch | Source review | Owns |
| --- | --- | --- | --- |
| Fight | `polish-combat` | combat, av H3 and M5 | parry rule, unparryable blows, boss openings, motion values, one hit-stop clock, guard verdict, reactions by poise, dead timing tables, input buffer, ailment caps, PvP melee |
| Rules | `polish-rules` | rules | crafting inputs, tool tier ladder, pickaxes, mineral data and names, stack sizes, journey and item text |
| UI | `polish-ui` | ui | lock-on marker, sea glint, labels, condition corner, reload hint, one model for shake, flash and motion settings, keys, settings layout |
| Map | `polish-map` | map | spin on the 3D map, one control scheme, zoom to the pointer, levels in and out, legend from bindings, side panel cost |
| World | `polish-world` | world | climate lines for plants, forest by tract, rivers from the air, tree variety, grass over holes, LOD heights, cave darkness |
| Sound | `polish-audio` | av | a sound per gun, voice stealing, pellet merge, reaction blending, voice normaliser |
| Net and saves | `polish-net` | net | 0.13 guns in chests, kill never dropped, explosions seen by all, door on join, clamps |
| Movement | `polish-move` | move | slope speed, landing, slide state, coyote and buffer, feet on slopes, animals on the ground and around rocks |
| Code | `polish-code` | code | blast knockback frame, layer imports, footfall message, filet findings |
| Caves | `caves-inside` | owner, world | smooth walls, rounded ends, chambers by kind, minerals mined through the normal path, mouth tests |

Agents never compile. The lead merges one branch at a time, compiles, runs the tests of the areas touched, then the full gate.

## Release

1. Merge every stream into `int-0.14`; fix compile errors and tests after each merge.
2. Full gate on Rust 1.98.1: `cargo fmt --all --check`, `cargo clippy --workspace --features dev --all-targets -- -D warnings`, `cargo test --workspace --features dev -- --skip flat_output_is_frozen`, `filet check .`.
3. Build and launch the game; read the log for shader errors and panics.
4. `int-0.14` to `staging`, release dry run, `main`, tag `v0.14.0`, then the website.

Anything that cannot be made solid in time stays out of 0.14.0 and is listed for 0.15.
