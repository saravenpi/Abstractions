# 3D models

Optional `.glb` PBR overrides for the ship, the player avatar and the companion drone. When a file is missing from `assets/models/`, the game falls back to its procedural meshes without warnings or errors.

`ship.glb` has red-accent colours and base-colour textures shifted toward warm orange at load time so the ship matches the spacesuit's orange accents. `companion.glb` preserves the live animated `Display::face` screen: if a node named `Screen` is present, its mesh receives `Display::face`; otherwise the procedural screen stays at `SCREEN_FRONT` while the shell mesh is swapped.

| File | Asset | Author | Page | Licence | Notes |
| --- | --- | --- | --- | --- | --- |
| `ship.glb` | LIGHT FIGHTER SPACESHIP - FREE - | Kerem Kavalci | https://sketchfab.com/3d-models/light-fighter-spaceship-free-51616ef53af84fe595c5603cd3e0f3e1 | Free Standard | Red accents shifted to orange |
| `avatar.glb` | Spacesuit (Confederation of Planets) | tnnv | https://sketchfab.com/3d-models/spacesuit-confederation-of-planets-da7b5c14bc634f8283e2d21343afa7cc | CC Attribution | 15 `Seg` nodes plus `Visor` |
| `companion.glb` | 360 Sphere Robot | mikeramos | https://sketchfab.com/3d-models/360-sphere-robot-a0bd28b7133648848427a5c27975611b | CC Attribution | 30,188 faces; `Body`, `Hand`, `Screen` |

## Named nodes

Node lookup checks exact names first, then case-insensitive matches, descending into child nodes if a named group carries the mesh on a child.

| Model | Nodes read | Fallback when missing |
| --- | --- | --- |
| `ship.glb` | `Hull`, `Trim`, `Dark`, `Glass`, `Glow`, `Far`, `Leg`, `Canopy`, `CanopyGlass`, `Cockpit` | First mesh as `Hull` if none of the named nodes exist; procedural parts otherwise |
| `avatar.glb` | `Pelvis`, `Torso`, `Head`, `UpperArmL`, `UpperArmR`, `ForearmL`, `ForearmR`, `HandL`, `HandR`, `ThighL`, `ThighR`, `ShinL`, `ShinR`, `BootL`, `BootR`, `Visor` | Procedural mesh and material per unmatched segment |
| `companion.glb` | `Body`, `Hand`, `Screen` | First mesh in file for `Body`; procedural `Hand` and `Screen` at `SCREEN_FRONT` |
