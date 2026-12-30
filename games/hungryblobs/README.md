# Hungry Blobs

A digging game for young kids, on a tablet or computer. Rub away the sand, and the hungry blob rolls down and eats every little green critter. There is one level so far.

## How to play

| Action | Touch | Desktop |
|---|---|---|
| Rub away sand | drag a finger (or several) | drag the mouse |
| Start again | the blue button | the button, or R / Space / Enter |

- The blob grows a bit with each critter it eats.
- The blob only falls and rolls. It can't climb, so dig downhill.
- Rock can't be rubbed away: it knocks and shakes. Dig around it.
- If the blob can't reach any more critters, it looks puzzled and the blue button beats.

## Run it

```sh
cargo run -p hungryblobs            # desktop
trunk serve --release               # from this folder: web, at http://<this-computer>:8080, for a tablet on the same Wi-Fi
```

## Code map

| File | What's in it |
|---|---|
| [src/main.rs](src/main.rs) | Setup, and the tick that turns what happened into sound and sparkles |
| [src/game.rs](src/game.rs) | The rules: rubbing, eating, winning, being stuck |
| [src/sand.rs](src/sand.rs) | The sand and rock grids |
| [src/physics.rs](src/physics.rs) | How the blob falls and rolls |
| [src/level.rs](src/level.rs) | The level |
| [src/input.rs](src/input.rs) | Mouse, touch and keys |
| [src/render.rs](src/render.rs) | Painting and moving the pictures |
| [src/sound.rs](src/sound.rs) | Sound effects |
| [src/dev.rs](src/dev.rs) | Playing from a script |
| [tools/playtest.sh](tools/playtest.sh) | Checks the level can be finished |
