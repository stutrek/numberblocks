---
name: numberblocks-level-design
description: Add, change, reorder or fix levels in the Number Blocks game (land, rays and rocket levels), using tools/make_levels.py and the LDtk project, and prove each level can be finished. Use whenever a task touches levels, level layout, hints, pickups, hazards placed in levels, or level order.
---

# Designing levels

Paths here are relative to `games/numberblocks/`; run the commands from there.

Levels live in `assets/levels/world.ldtk`, but **`tools/make_levels.py` is the source of truth**: it builds every level from rectangle commands and overwrites the `.ldtk` file. Edit the script, not the `.ldtk` file, unless the user says they've switched to editing in the LDtk app. If they have, running the script would wipe their work, so ask first.

## The building blocks

Coordinates are tiles, **y-up**, and `(x, y)` is the bottom-left corner. A level is `Level(name, width, height, hint, kind)`, where `kind` is `"Land"` (the default), `"Rays"` or `"Rocket"`.

```python
l = Level("Seven_Bridge", 70, 24, "Hint shown at the top of the screen", "Land")
l.fill(x0, y0, x1, y1)        # solid ("#"); inclusive corners
l.fill(x0, y0, x1, y1, "L")   # lava;  "^" spikes;  "=" one-way platform
l.clear(x0, y0, x1, y1)       # empty
l.ent("Start", x, y, Value=4)
l.ent("Block", x, y, Value=3) # pickup worth 3
l.ent("Exit", x, y, 1, 2)
out[l.name] = l
```

Entities and their fields are listed in the script's docstring: Start, Block, Checkpoint, Exit, FireBar, Plate, Gate, Ray, LaunchPad, Planet, Asteroid. A FireBar spins around the tile at its position, so give it a solid tile there: `l.fill(x, y, x, y)`.

Then add the name to the `order = [...]` list at the bottom of `levels()`. That list is the in-game order and numbering.

### Worlds, goals and beats

`Level(..., world=1, goal=5)` puts a level on a world's tab and shows its goal number in the HUD. A world's levels must sit together in `order`, and worlds must not go backwards (a test checks this). Training levels are world 0.

A world level is built from **beats**: 3-5 rooms of about 30-45 seconds each, with a `Checkpoint` between them. They go teach, then twist (the obvious move is wrong), then combine (add an older idea), then payoff. The goal number ties them together. Useful pieces:

- `l.ent("Exit", x, y, 1, 2, Number=5)`: a flag that finishes only as exactly 5. Put a spare block or two **past** the flag, so a player who is short can walk on, collect them and come back. Too many is always fixable with SPLIT.
- `l.ent("LaunchPad", x, y, 2, 1)` on a land level ends it by blasting off. It needs `goal` 10 or more and open sky above.
- `l.ent("Plate", x, y, 2, 1, Weight=2, Target="Step")` at the foot of a wall: split off 2 next to it, and the new piece falls asleep there as a step. No WAIT or SWAP needed. The target can be a gate id that doesn't exist.
- `Block` with `Op="Double"` is a x2 pickup. Plates sharing a `Group` are balance pans.
- **Staircase levels** (see `Stair_Builder`): `Level(..., camera="Fixed")` shows one screen with no scrolling. `l.ent("Stairs", x, y, n, n)` puts n steps at the bottom-left, climbing right, with a wall just left of step 1 and open floor to the right of the last step. `l.scenery(round, x0, y0, x1, y1, ch)` and `Block`s with `Round=k` exist only while step k is being built. `--print` draws each round. Keep the Start and the step area clear in every round, and never leave a pit deeper than 3 tiles, because the player has to get back out of it.
- **Over and under** puzzles: one piece goes over a barrier and the other crawls under it (a 1-tall tunnel takes any number lying flat). To make the split matter, give each route its own number rule: a door in the tunnel, a spike dip only wide pieces cross, or a plate. Plates on each route that open the *other* route's gate force a real team. Put a weight-1 pad wherever a piece should wait: when you SWAP away, it falls asleep there instead of walking back to follow you. JOIN works within half a tile, so a follower right behind you counts.
- A piece left behind a number door stays there, and followers can't teleport through doors. That's how "leave blocks behind" (take away) works. Checkpoints count every piece, left-behind ones included.

The display name drops underscores (`Seven_Bridge` shows as "Seven Bridge"). Saved progress is keyed by that name, so **don't rename shipped levels** casually.

## Numbers to design with

- Run speed is 7 tiles/s. A jump reaches about **3.5 tiles** (3 tiles is a safe climb). A ledge 4 or more tiles up needs a parked piece to stand on, a ray, or flying.
- A **w-wide hole** is bridged by any piece wider than w. A **1-wide tube** takes only a 1-column shape, and a **1-tall tunnel** only a 1-row shape.
- Reshaping keeps the piece's bottom-centre, so leave a flat run of at least the piece's widest form before a tube or door. Otherwise the player has nowhere to change shape.
- Rays: speed is `2.5 + 0.75·k` tiles/s, capped at 9. A k-ray is k strands, one block apart, and the rider puts one block on each: a vertical k-ray takes k columns (k × `value/k`), a horizontal one k rows (`value/k` × k). Make a vertical ray's rectangle k wide and a horizontal one k tall, and leave room for the strands and for the rider's full length, including headroom above the top of an Up ray. Leaving the top of an Up ray gives a small hop, so end it **at or 1 tile above** the ledge it should drop you onto, and start that ledge at the ray's right edge.
- Blocks a rider collects must keep it a multiple of the ray's k, or the rider skips them.
- Rocket levels: the rocket is 2×5 tiles. Planets need **exactly** their number, so place spare +1 blocks near each planet in case an asteroid knocks one off.
- Checkpoints save the value you had when you touched them. Put one after every hard section.
- Each level should teach **one new idea**, and its hint should name the button to press, e.g. "SHAPE (R)".

## Workflow

1. Edit `tools/make_levels.py`.
2. `python3 tools/make_levels.py --print` writes `world.ldtk` and prints every level as ASCII, with the top row first. Check the drawing.
3. `cargo test` checks that every level has a Start, an Exit (or a Planet on rocket levels), and that the start position fits.
4. **Prove the level can be finished** with a scripted run (see the `numberblocks-playtest` skill). The desktop build reads the `.ldtk` file at startup, so you don't need to rebuild between level edits.
5. Add the solution to `SOLUTIONS` in `tools/playtest.sh`, under the level's name. Then run `tools/playtest.sh` for all levels, and `NB_BLESS=1 cargo test levels_match_golden` to record the new or changed level in `src/level/golden.txt`.
6. When the order or count changes, nothing else needs updating: the menu builds itself from the level list.

## Common fixes from past levels

- A block sitting on a ledge too high to reach: check it against the 3.5-tile jump.
- A piece walks over a tube without dropping in: it reshaped past the tube. Move the tube further along so there's flat ground before it.
- A rider falls off at the top of a ray: the ray is too narrow or ends below the ledge. Widen it and make it 1 tile taller.
- A piece re-mounts a ray forever: `ride_rays` skips rays whose direction is blocked by a wall. Keep it that way.
