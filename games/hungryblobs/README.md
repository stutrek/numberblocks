# Hungry Blobs

A digging game for young kids, on a tablet or computer. Rub away the sand, and the hungry blob rolls down and eats every little green critter. There are sixteen levels.

**Play in a browser:** https://stutrek.github.io/numberblocks/hungryblobs/

## How to play

| Action | Touch | Desktop |
|---|---|---|
| Rub away sand | drag a finger (or several) | drag the mouse |
| Pop a balloon | tap it | click it |
| Start again | the round-arrow button | the button, or R |
| Pick a level | the four-squares button, then a picture | the same, or Esc |
| Choose another game (website only) | the arrow button on the menu | the same, or Backspace on the menu |
| Next level, once finished | the green arrow | the arrow, or Space / Enter |

- The blob grows a bit with each critter it eats.
- The blob only falls and rolls. It can't climb, so dig downhill.
- Critters fall and roll too. If one is out of reach above, dig it down to the blob.
- A critter in a **balloon** floats up instead. Eat it, and the blob floats too, for a few seconds. Tap a balloon to pop it, or let it out into the open air.
- Rock can't be rubbed away: it knocks and shakes. Dig around it.
- A **trampoline** mushroom throws the blob up and away.
- **Cracked rock** only breaks for something heavy: a blob that has eaten enough, or a boulder.
- A **sleepy boulder** wakes up and rolls when you dig it out.
- If nothing happens for a while, the blob looks puzzled and the start-again button beats.

Finished levels get a gold frame and a tick on the menu. Progress is saved in `~/.hungryblobs-progress` on desktop and in browser storage on the web.

## Levels

1. **First Roll:** dig downhill, and go around a rock.
2. **Pebbles:** weave between lots of little rocks.
3. **Zigzag:** three sloping shelves, back and forth.
4. **Boing:** drop onto the trampoline to reach a critter higher than you started.
5. **Ping Pong:** two trampolines throw the blob to and fro. One rub starts the show.
6. **Bounce Up:** dig upwards while the blob bounces below.
7. **Keyhole:** two rock floors, each with one gap.
8. **Smash:** eat both critters above, then you're big enough to break through.
9. **Crash:** eat three, then fall through three cracked floors at once.
10. **Sleepy:** you're too small to break the floor, but the boulder isn't.
11. **Up And Over:** a trampoline throws you over a wall.
12. **Hop Hop:** one trampoline throws you to the next.
13. **Snack First:** eat enough and a trampoline throws you through the ceiling.
14. **Double Trouble:** two cracked floors, and a boulder for each.
15. **Cannonball:** the trampoline throws the boulder through a wall.
16. **Grand Finale:** boulder, cracked rock and trampoline together.

## Run it

```sh
cargo run -p hungryblobs            # desktop
trunk serve --release               # from this folder: web, at http://<this-computer>:8080, for a tablet on the same Wi-Fi
```

## Code map

| File | What's in it |
|---|---|
| [src/main.rs](src/main.rs) | Setup, and the tick that turns what happened into sound and sparkles |
| [src/session.rs](src/session.rs) | The menu, buttons and saved progress |
| [src/game.rs](src/game.rs) | The rules: rubbing, smashing, eating, winning, being stuck |
| [src/sand.rs](src/sand.rs) | The sand and rock grids |
| [src/physics.rs](src/physics.rs) | How the blob, critters and boulders fall, roll and bounce |
| [src/level.rs](src/level.rs) | The levels |
| [src/input.rs](src/input.rs) | Mouse, touch and keys |
| [src/render.rs](src/render.rs) | Painting and moving the pictures |
| [src/ground.rs](src/ground.rs), [src/ground.wesl](src/ground.wesl) | How sand, rock and tunnels are drawn |
| [src/fossils.rs](src/fossils.rs) | The bones buried in each level |
| [src/scene.rs](src/scene.rs) | The sky, volcano, dinosaur and plants |
| [src/sound.rs](src/sound.rs) | Sound effects |
| [src/dev.rs](src/dev.rs) | Playing from a script |
| [tools/playtest.sh](tools/playtest.sh) | Checks every level can be finished |
