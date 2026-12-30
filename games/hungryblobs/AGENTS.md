# Hungry Blobs: guide for coding agents

Read [the guide for the whole repo](../../AGENTS.md) first: stack, commands, the sandbox and commit rules. Paths here are relative to this folder, and commands run from it.

The player rubs away sand with a finger, and a blob rolls down the tunnels and eats critters. [README.md](README.md) covers the controls and has a code map.

## Rules of the game (keep these true)

- **Sand never moves by itself.** It's there until it's rubbed away.
- **A rubbed tunnel always fits the blob:** `RUB_R` (game.rs) stays above `FULL_R` (physics.rs), the blob's size once it has eaten everything.
- **The blob grows with every critter it eats,** from `HUNGRY_R` to `FULL_R` in equal shares, however many critters the level has. It really is bigger: physics uses the same radius.
- **Critters stay where they are,** in bubbles, even with no sand under them, so one can't fall out of reach.
- **Rock can't be rubbed away,** and says so with a knock, dust and a shake.
- **No fail screen.** When the blob can't go on (`Game::stuck`), the start-again button beats. It always works, at once.
- **No words or numbers** on screen. The hint is a hand showing the first rub, until the player rubs some sand.
- The save name `hungryblobs` is reserved for this game. Nothing is saved yet.

## How the code fits together

- **The rules don't use Bevy's systems.** `Game::tick(strokes)` moves everything on by one tick and returns `Event`s; `play` in [src/main.rs](src/main.rs) runs it in `FixedUpdate` and turns events into sound and particles. Unit tests call `tick` directly and play whole levels in no time.
- **The world** is 960 x 720 units with y up, always all on screen. Rock is drawn past its edges to fill the window.
- **The ground** is two 240 x 180 grids, sand and rock, of how solid each spot is. The edge is at 0.5, with a ramp `RAMP` units wide, and a rub lowers the sand's values to the shape of the stroke. The ramp gives the blob a slope to be pushed out along, and the picture a smooth edge.
- **The blob** is a circle checked at 32 points around its edge, four times a tick. `MAX_SPEED` keeps each small step under `RAMP / 2`, the furthest it can be pushed out in one go; raise it and the blob can pass through thin walls.
- **Drawing:** [src/render.rs](src/render.rs) reads `Game` and moves the pictures to match. Nothing is spawned or despawned on restart. The sand's picture is repainted only where it changed (`Ground::take_dirty`).
- **Wobble:** the blob and the bubbles flip through 32 pictures of an uneven outline (`Wobble`, `soft_circle`). It's only for show; physics uses a true circle.
- **Input:** mouse, touches and scripts all go through `Input::press` and `lift`. A press that starts on a button never rubs.

## Commands

```sh
cargo test -p hungryblobs     # rules, physics, and the level's solution without a window
tools/playtest.sh             # the solution in the real game, and a run that does nothing; opens two windows
```

`NB_SCRIPT` plays the game from a script; [src/dev.rs](src/dev.rs) explains its steps. It works with the settings in `kit::dev`:

```sh
NB_SCRIPT="30*,30*@170:520>350:420,60*" NB_SHOTS=100 NB_SHOT_DIR=$TMPDIR NB_EXIT=110 cargo run -p hungryblobs
```

Before you commit, `tools/playtest.sh` must pass if you touched anything but the docs. If the level changes, update `SOLUTION` in it; a unit test plays the same line.

## Gotchas

- There is one level (`level::FIRST`). `render::setup` paints its rock and places its critters once at startup, so a second level needs those redone when the level changes.
- Screenshots come out black when the Mac's display is asleep. Use the log line instead: it has the phase, critters eaten and where the blob is.
- The site's workflow doesn't publish this game yet. See step 7 of the [new-game guide](../../.claude/skills/new-game/SKILL.md).
