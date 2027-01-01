# Number Blocks

A side-scrolling puzzle platformer about number blocks, made for kids on a tablet or computer.

You start as **1**. Collect blocks to grow, change shape to fit through gaps, split into a team, ride numbered rays, and count down from ten to blast off as a rocket.

## Levels

Levels are grouped into **worlds**, each a tab on the level menu (← → or the d-pad switch worlds). The game opens on the **Number Trail**, which never ends; Jump plays the next level on it. The **Training Ground** teaches just the basics the Trail uses, one per level: move and collect, change shape, hazards, split, club doors and = doors. **Number Meadow** is a hand-made world that repeats one theme and gets harder, ending at a launch pad.

- **Number Meadow:** make the number. Count up, build a staircase of numbers (walk into each step as its number, 1 then 2 then 3, and the room changes each round), leave blocks behind, split to send one piece over a wall and the other under it, and make 10 to blast off.

- **Number Trail:** levels made by code, for ever. Its tab is a single Continue button for the next level. Trail level *n* is built from a seed worked out from *n*, so it is the same for everyone, and finishing it makes the next. Levels come in blocks of twelve, never the same kind twice in a row: five land levels, three rays levels, two rocket levels, an exact race and a staircase. A land level is a row of beats taken from the hand-made levels, over ground that steps up and down, each picked only when the number you'll have there can get past it: collect, hop, number and club doors, crawl tunnels, take-away, a block up high that only standing tall reaches, a low window to find a shape for, bundles to skip count, plates that hold gates while you leave blocks on them, a 1-wide hole to drop down thin, lava lakes to go long over, fire, x2, step walls, array doors, copy pads, the Square Club, a ray up a high wall, a crawl under a wall while the rest of you climbs it on a step, and Octonaughty. Each land level brings in one new idea until all are out, leans on a theme of two, and from Trail 6 always has a puzzle or two; some big ones end on a launch pad. Rays levels are land levels with two or three ray crossings among the ground beats and puzzles: a ray up a tower, or across a chasm (fall in and you go back to the checkpoint). Each ray is a different one from the last, and when your number won't share out over it, collect blocks first or leave some behind. Rocket levels are make 10, blast off and visit planets as exactly their numbers, past asteroids. Goals grow from 5 up to 24 by Trail 38, then slowly on to 50 (multiplying gets you there), races aim up to 50, and staircases build steps up to 10, making the triangle numbers 6, 10, 15... 55.

Rays and rocket levels, and the other hand-made training levels, are shelved for now: their code and layouts are still in [tools/make_levels.py](tools/make_levels.py), just not in its `order` list.

A level can have a **goal number**, shown in the toolbar as a numeral and a stack of its blocks. The goal box turns green while you are that number. A goal flag ("5" on a sign over it) only finishes the level if you arrive as exactly that number. A land level with a launch pad finishes when you blast off from it.

**x2 blocks** double whoever takes them ("4 x 2 = 8"). **Bundles** are rows of blocks worth the same, drawn as cards of that number's blocks: taking them skip counts ("3, 6") and the last says "3 x 3 = 9, 4 + 9 = 13". On a **copy pad** ("x3") copies of you stamp out beside you one by one, counting "4, 8, 12", until you are "4 x 3 = 12"; each pad works once. These are used on the Number Trail. Built but not yet used in a world: **balance pans** (orange plates that share a gate) open it only while every pan holds the same weight. Each pan shows its weight below it, and the heavier side dips.

There are four kinds of level:

- **Land:** walk, jump, collect blocks, **reshape** (6 can be 1×6, 2×3, 3×2 or 6×1), **split** into pieces that follow you, and use weight plates and gates. **Number doors** only let in one number ("= 5"), a times table ("2s club": 2, 4, 6…), one rectangle (an **array door**, "3 x 4" with its grid: 12 as 2 x 6 has to change shape), or any square (the **Square Club**: 4 as 2 x 2, 9 as 3 x 3). **Octonaughty** (a magenta 8) blocks the way until you come near, then splits into four Terrible Twos that run at you: jump over them, or one grabs 2 blocks.

Every time your number changes, the sum floats up: "4 + 3 = 7" when you collect, "2 x 3 = 6" when you reshape, "7 = 4 + 3" when you split, "5 - 1 = 4" when you're hit.
- **Rays:** a *k*-ray is *k* strands side by side, one block apart. A vertical *k*-ray carries pieces with *k* columns, and a horizontal *k*-ray carries pieces with *k* rows, so only multiples of *k* can ride it. Jumping onto a ray reshapes you automatically. Only the piece you control gets on rays by itself: followers that fit the ray it took come along, and the ones that don't wait where they are. Hold **Rays** to fly on your own jets: each column lifts and each block weighs, so flat shapes fly and tall shapes float.
- **Rocket:** make 10, stand on the launch pad and jump to count down and blast off. Fly to each planet as exactly its number. Extra blocks ride along as boosters; drop one with Split.
- **Race:** you run along by yourself on one of two lanes, and **Jump** hops to the other lane. Math gates come at you in pairs, one per lane ("+4", "-3", "x2", now and then "x5" or "x10"); run through one and its sum floats up ("4 x 2 = 8"). A gate that can't work (3 - 5, or going over 100) says why and leaves you as you were. The gates are random each play. In a race to be big, cross the finish line as big as you can (a gold star for reaching the level's star number). In an exact race the goal is random too, shown big at the top with a bar that fills as you grow: the track never ends, and you finish the moment you are exactly the goal. Below the goal both gates make you bigger, one of them never past it; reach double the goal and you start again from 1. Racers are as near square as they can be, with a part-filled top row when a whole rectangle would be long and thin (13 is rows of 4, 4, 4 and 1).

Each level on the level menu shows a little picture of the level. Finishing a level gives it a gold frame and a green tick, and a gold star too if you collected every block placed in it. Progress is saved in `~/.numberblocks-progress` on desktop and in browser storage on the web.

## Controls

| Action | Keyboard | Gamepad | Touch |
|---|---|---|---|
| Move | ← → / A D | stick / d-pad | `<` `>` |
| Jump (rockets: thrust) | Space / ↑ | A | JUMP |
| Change shape / Split / Join / Sleep | R / S / M / Z | X, then pick from the actions menu | their own toolbar buttons |
| Actions menu (rockets: drop a block) | E / Enter | X | (rockets: the drop button) |
| Switch piece | Tab | Y / RB | SWAP |
| Fly on your own rays | F / Shift | RT | RAYS |
| Close a menu | Esc | B / Back | |
| Choose another game (on the level menu, website only) | Backspace | Back | the arrow button, top left |

The **actions menu** shows a card for each thing the piece you control can do: **Shape** (change shape), **Split**, **Join** (with a piece touching you) and **Sleep** (stay put while you switch to the next piece). Pick one with the arrows and Jump, or tap it. Cards for things that won't work right now are faded, and picking one says why. The toolbar buttons fade the same way. On a keyboard, R, S, M and Z do these straight away, and on touch and mouse each has its own toolbar button. The menu is mainly for gamepads, which have no buttons to spare.

The piece you control has a glowing outline. Followers that land on a weight plate they're heavy enough to press fall asleep on it, holding the gate open; switch to one to wake it.

A toolbar runs across the bottom of the screen. Jump is on the left for the left thumb, and Left and Right on the right for the right thumb. Between them are the buttons for what you can do right now (Shape, Split, Join, Sleep, Switch, Rays; after using a gamepad, the actions menu button stands in for the first four), the level's name, hint and block count, and the goal. An X in the top-right corner, away from the bar so it isn't hit by accident, closes the level and goes back to the menu. The ray power meter is a ring round the Rays button. Every button works by touch or mouse, and lights up while its key is held; until the first touch, each wears a small badge with its key or gamepad button (whichever you used last). The camera frames the open area above the toolbar, so it never covers the player.

Splitting opens a chooser showing every way to split in two, drawn as the two pieces it makes: pick one with the arrows and Jump, or tap it. Changing shape opens one too, showing every shape your number can make. Shapes with no room, or that would land you on something that hurts, are faded and can't be picked. Changing shape keeps your bottom-left block where it is when it can, and otherwise budges you sideways to a safe spot, so changing shape never hurts.

Touches are hit-tested by hand so several fingers work at once (run and jump together). The first touch hides the key badges; F1 toggles them.

## Run it

Run these from this folder.

**Play in a browser:** https://stutrek.github.io/numberblocks/numberblocks/ (rebuilt from `main` on every push by [.github/workflows/pages.yml](../../.github/workflows/pages.yml)).

```sh
cargo run                        # desktop
trunk serve --release            # web, at http://<this-computer>:8080 (works from a tablet on the same Wi-Fi)
cargo test                       # unit tests: shapes, physics, rays, level loading
tools/playtest.sh                # replays known level solutions and checks they still finish
```

The web build needs `trunk` (`cargo install trunk --locked`) and the `wasm32-unknown-unknown` target.

## Making levels

Levels live in [assets/levels/world.ldtk](assets/levels/world.ldtk), an [LDtk](https://ldtk.io) project. Open it in LDtk to edit or add levels. On desktop, press **F5** in the game to reload the file without recompiling. The web build embeds the file at compile time.

The layers, entities and fields the game reads are listed at the top of [tools/make_levels.py](tools/make_levels.py), the script that generated the starter levels. Running that script again **overwrites** `world.ldtk`.

## Developer testing

These environment variables drive the native build without a person at the keyboard:

```sh
NB_LEVEL=3 cargo run                                   # start on level 3 (or a name: NB_LEVEL="Trail 5")
NB_SCRIPT="10*,30*R,1*r,60*RJj" NB_SHOTS="60,120" NB_SHOT_DIR=/tmp NB_EXIT=130 cargo run
```

`NB_SCRIPT` is a list of `ticks*keys` steps. Held keys: `L` `R` `J` `F`. One-shot presses: `j` jump, `<` `>` left/right, `e` actions menu, `r` reshape (the first opens the shape chooser on the next shape that fits, the second takes it, so `1*r,1*r` reshapes once), `s` split, `m` merge, `t` switch, `z` sleep, `c` cancel. Screenshots are taken at the ticks listed in `NB_SHOTS`, with a log of every piece. `NB_SAVE=<file>` keeps test runs away from your real progress. `NB_SEED=<n>` fixes race levels' random gates (the playtest uses 1). See [src/dev.rs](src/dev.rs).

## Working on the code

Coding agents (and people) should start with [AGENTS.md](AGENTS.md). Step-by-step guides for levels, playtesting and new mechanics are in [.claude/skills/](../../.claude/skills/).

## Code map

| File | What it does |
|---|---|
| `src/physics.rs` | Tile grid and box collision (pure, unit-tested) |
| `src/piece/shape.rs` | Which rectangles a number can make (pure, unit-tested) |
| `src/piece/` | Pieces: movement, actions (reshape, split, merge, switch), followers |
| `src/rays.rs` | Ray tracks and riding them |
| `src/rocket.rs` | Launch pad, countdown, rocket flight, planets, asteroids |
| `src/hazards.rs` | Lava, spikes, fire bars, damage |
| `src/stairs.rs` | Staircase levels: steps, rounds, changing scenery |
| `src/race.rs` | Race levels: lanes, random math gates, the finish |
| `src/mechanisms.rs` | Plates, gates, number doors, checkpoints, exit, respawn |
| `src/naughty.rs` | Octonaughty and the Terrible Twos |
| `src/numbers.rs` | Door rules and the floating sums' text (pure, unit-tested) |
| `src/level/` | LDtk loading and spawning |
| `src/level/endless.rs` | The Number Trail's level generator (pure, unit-tested) |
| `src/render/` | Number colours, the painted pictures (`art.rs`), pieces and rockets, the ground (`level.rs`), sky and hills (`backdrop.rs`) |
| `src/ui/` | HUD, the floating sums (`sums.rs`), toolbar (`toolbar/`: buttons, layout, badges), level menu, the split, shape and actions choosers (`chooser.rs` is what they share) |
| `src/sound.rs` | The game's sound effects |
| `src/progress.rs` | Saving which levels are done |

Sound synthesis, particles, the picture painter, scrolling and other parts any game can use are in [crates/kit](../../crates/kit).

The lettering is [Fredoka](https://github.com/hafontia/Fredoka-One), cut down to plain English letters, under the [SIL Open Font License](assets/fonts/OFL.txt).
