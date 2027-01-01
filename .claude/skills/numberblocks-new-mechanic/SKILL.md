---
name: numberblocks-new-mechanic
description: Add a new gameplay feature to Number Blocks, such as a new level entity, hazard, mechanism, piece action, ray or rocket behaviour, end to end. Covers the LDtk entity definition, spawning, systems and their order, input on every device, rendering, sound and particles, tests and a playable level.
---

# Adding a mechanic

Paths here are relative to `games/numberblocks/`; run the commands from there. `Fx`, `Burst` and the sound and picture tools are in the shared crate, `crates/kit` at the root of the repo.

Work through these layers in order. Most features touch five or six files.

## 1. Rule logic: pure and tested where possible

If the feature has a rule (which shapes fit, how fast, what's allowed), write it as a plain function in a module with no Bevy, with unit tests next to it. Examples: `src/piece/shape.rs` (`shapes_for`, `resize_candidates`, `ray_shape`) and `src/physics.rs` (`fits`, `move_and_collide`).

## 2. Level entity (if it's placed in levels)

- `tools/make_levels.py`:
  - Add an `entity_def("Name", "#RRGGBB", w, h, resizable, fields=[("Field", "Int"|"Float"|"String", default)])` to the project definitions.
  - Document it in the docstring at the top.
  - Add an ASCII mark for it in `Level.ascii`.
- `src/level/spawn.rs`: add a `"Name" => { ... }` arm in `load_pending_level`. Read fields with `e.int("Field", default)`, `e.float(..)` and `e.string(..)`, and the rectangle (pixels, y-up) with `e.rect()`.
- **Tag every spawned entity with `LevelEntity`**, or it will survive into the next level.
- If the entity can be a level's goal, update the level test in `src/level/mod.rs` (`embedded_project_parses_and_is_playable`).

## 3. Components and systems

- Put the code in the module that owns the idea: `hazards.rs`, `mechanisms.rs`, `rays.rs`, `rocket.rs`, `pickups.rs`, or `piece/`. Add a new module only for a whole new area, and declare it in `src/main.rs`.
- Gameplay systems go in `FixedUpdate` in `src/main.rs`, which is **two nested chains**, each capped at 20 systems by Bevy:
  - **First chain:** input and movement (`leader_control`, `follow_leader`, `ride_rays`, `move_pieces`, ...).
  - **Second chain:** consequences (pickups, hazard damage, planets, checkpoints, exit, fall-out, `ensure_leader`, and last, `clear_presses`).
  - Things that change how pieces move belong before `move_pieces`; things that react to where pieces ended up belong in the second chain.
- Drawing-only systems go in `PostUpdate` (`.before(TransformSystems::Propagate)`).
- Solids that aren't tiles: push them into `game.gate_solids` (rebuilt every tick in `plates_and_gates`), and pass them as the `extra` argument of `fits` and `move_and_collide`.
- Read input only through `Res<Actions>` / `ResMut<Actions>`: `actions.held(Action::X)`, or `actions.take(Action::X)` for presses.
- If a press must not trigger twice, consume it with `take`. Presses are cleared at the end of each fixed tick.

## 4. Input on every device (if there's a new action)

In `src/input.rs`:
- Add the `Action` variant.
- Map it to a key in `KEYS` and a gamepad button in `PAD`. The first entry for an action is the one its toolbar badge shows.
- Give it a toolbar button. The toolbar is in `src/ui/toolbar/`: add the button in `spawn_toolbar` (a bar across the bottom: Jump on the left, Left and Right on the right, and the contextual actions after Jump), say when it shows in `update_toolbar`, and give it a picture in `ControlIcons::for_touch` (`src/ui/controls.rs`). The layout for each screen size is in `toolbar/layout.rs`. Buttons are big for small fingers.
- Level-menu input is separate (`MenuAction`, `MENU_KEYS`, `MENU_PAD`), because the menu runs every frame rather than on the fixed tick.

Then add the key to the README's controls table and a letter to the script parser in `src/dev.rs`.

## 5. Feel: visuals, sound and particles

- Draw with the pictures in `src/render/art.rs`, which any spawn function can use without a resource: `pic(Paint::X, size)`, `tinted(Paint::X, size, color)`, `rounded(color, size, radius)` for panels and posts, `block(value, i, size)` for a number's blocks and `badge` for a number on a white plate. For a new picture, add a `Paint` variant with an id of its own, list it in `all()` and paint it in `paint()`. Colours come from `src/render/colors.rs` (`block_style`, `ray_color`, `scenery`). It must read well on grass, sand and the night sky.
- Sound: add a variant to `Sound` in `src/sound.rs` with a synthesised waveform, then call `sfx.play(Sound::X)`.
- Particles: `fx.add(Burst::sparkle(pos, color))`; there are also `puff`, `smoke` and `confetti`.
- When the game refuses something, call `game.refuse(&mut sfx, &mut piece, "why, in words a 5-year-old gets")`: it wobbles the piece, plays `Sound::Nope` and shows the toast. For something the player keeps doing every tick (pushing on a door, standing on the wrong spot), use `game.refuse_once`, which doesn't repeat the same no straight away.
- When a piece changes number, `piece::refit(game, shape, rect, new_value)` finds the shape it becomes and where.
- A new chooser panel (like split or shape) is built from `src/ui/chooser.rs`: `spawn_panel`, `card`, `label`, `highlight` and `mini_piece`.
- If the level kind matters, add a line to the HUD hint in `src/ui/hud.rs`.

## 6. Prove it

1. Run `cargo test` and `cargo clippy` with no warnings.
2. Build (or extend) a level that teaches the feature; see the `numberblocks-level-design` skill. Script a solution and add it to `tools/playtest.sh`; see the `numberblocks-playtest` skill.
3. Run `tools/playtest.sh` across all levels in the background, since shared systems affect every level.
4. If you used platform APIs, run `cargo check --target wasm32-unknown-unknown`.
5. Update README.md (controls, level kinds, code map) and AGENTS.md if you changed a rule listed there.
