# Hungry Blobs

A digging game for young kids, on a tablet or computer. Rub away the sand, and the hungry blob rolls down and eats every little green critter. There are sixty-six levels.

**Play in a browser:** https://stutrek.github.io/numberblocks/hungryblobs/

## How to play

| Action | Touch | Desktop |
|---|---|---|
| Rub away sand | drag a finger (or several) | drag the mouse |
| Pop a balloon | tap it | click it |
| Start again | the round-arrow button | the button, or R |
| Pick a level | the four-squares button, then a picture | the same, or Esc |
| Turn the menu's pages | the arrows at its sides | the same, or the arrow keys |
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
17. **Rain:** the blob is at the bottom, so bring the critters to it: dig under one and it falls.
18. **Funnel:** two rock walls guide whatever falls between them to the blob.
19. **Big Slide:** one little rub, and a long ride to a heap of critters.
20. **Plugs:** a slide with sand stuck in it in two places.
21. **Umbrella:** a rock umbrella keeps critters off the blob: bring them in from the sides.
22. **Smiley:** a face: two eyes, and a smile that catches everything.
23. **Icicles:** rock icicles hang from the top, each lower than the last. Go under them.
24. **Fences:** rock fences stand in a row, each lower than the last. Go over them.
25. **Stairs:** down the stairs, one step at a time.
26. **Pinball:** one rub, and the blob bounces down between the pins.
27. **Hourglass:** everything runs down through the narrow middle.
28. **Boat:** the blob sits in a boat. The last critter has to come over the mast.
29. **Heart:** into a heart of rock, through the dip in the top.
30. **Three Doors:** a door on the left, a door on the right, and a critter under it all.
31. **House:** out of bed, down the stairs and through the door.
32. **Mole Hills:** five critters in a row: the blob gets big in little bites.
33. **Up Up:** balloons go up: dig above one and it comes to the blob.
34. **In The Middle:** one critter falls from above, the other floats up from below.
35. **Pop:** no digging: tap the balloon, and down comes the critter.
36. **Pop Pop Pop:** three balloons to tap, and each critter rolls down to the blob.
37. **Escalator:** three balloons follow the same slope up, one behind the other.
38. **Under The Roof:** the roof holds the balloons. Dig a way down, then tap.
39. **Parasol:** the blob sits on a rock shelf. Bring the balloons up round its ends.
40. **Swap:** two fall, and two float.
41. **Bubble Bath:** a cave full of balloons. Roll in, then pop them all.
42. **Lift:** the balloon carries the blob up over the edge of the bowl.
43. **Chimney:** one balloon after another, all the way up.
44. **Snake:** a long ride up, from balloon to balloon.
45. **Over The Wall:** the wall reaches the ground, so go up and over it.
46. **Top Shelf:** up to the top shelf, then along it and down.
47. **Kite:** ride up to the critter at the top, then roll down to the last.
48. **Hot Air:** the balloon slides up along the rock, and lets go over the bowl.
49. **Popcorn:** snacks pop off the trampoline like popcorn, right into the blob's mouth.
50. **Triple Hop:** three trampolines in a row, and the last one throws the highest.
51. **Basket:** the trampoline throws the blob into a basket.
52. **Domino:** one stone falls through three floors. Follow it down.
53. **Bowling:** roll the stone down the alley: it opens both doors for the blob.
54. **Crumbs:** feed the blob until it's too big for the floor it's on.
55. **Skylight:** eat up, and a balloon lifts a blob big enough to break the ceiling.
56. **Knock Knock:** two snacks make the blob strong enough to knock down the door.
57. **Bomb Bay:** the stone bounces up and breaks the ceiling, and down come the critters.
58. **Up Again:** thrown to the balloon, and the balloon does the rest.
59. **Vault:** the best one is locked in a box. Grow until you can break the lid.
60. **Greedy:** four little bites before the big one behind the floor.
61. **Twin Stones:** a stone on each side opens the way for the critter behind it.
62. **Cannon Blob:** two bites on the way down, then straight through the wall.
63. **Hole In The Wall:** through the hole in the wall, with a balloon in it.
64. **Marble Run:** a marble run with four gates of sand.
65. **Party:** everyone's invited, from above and from below.
66. **Grand Tour:** down the hill, through the floor, and off the trampoline.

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
| [src/level.rs](src/level.rs) | What a level is made of |
| [src/levels.rs](src/levels.rs) | The levels |
| [src/input.rs](src/input.rs) | Mouse, touch and keys |
| [src/render.rs](src/render.rs) | Putting up the pictures and moving them |
| [src/pictures.rs](src/pictures.rs) | Painting the pictures, and their colours |
| [src/ground.rs](src/ground.rs), [src/ground.wesl](src/ground.wesl) | How sand, rock and tunnels are drawn |
| [src/fossils.rs](src/fossils.rs) | The bones buried in each level |
| [src/scene.rs](src/scene.rs) | The sky, volcano, dinosaur and plants |
| [src/sound.rs](src/sound.rs) | Sound effects |
| [src/dev.rs](src/dev.rs) | Playing from a script |
| [tools/playtest.sh](tools/playtest.sh) | Checks every level can be finished |
