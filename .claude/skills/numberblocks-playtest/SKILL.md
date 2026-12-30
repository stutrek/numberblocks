---
name: numberblocks-playtest
description: Run the Number Blocks game from a script without a person at the keyboard. Use it to check a change works, find or update a level's solution, reproduce a gameplay bug, take screenshots, or run tools/playtest.sh, the regression check that every level can still be finished.
---

# Playtesting by script

Paths here are relative to `games/numberblocks/`; run the commands from there.

The native build has developer hooks, set with environment variables (see `src/dev.rs`, and `kit::dev` for the ones every game shares). They drive the real game loop at 60 ticks per second and log where every piece is.

```sh
cargo build
NB_SAVE=$TMPDIR/nb-progress NB_LEVEL=7 NB_SCRIPT="10*,60*R,1*r,10*,420*R" \
  NB_SHOTS="100,300,500" NB_SHOT_DIR=$TMPDIR NB_EXIT=520 \
  ../../target/debug/numberblocks 2>&1 | grep "tick " | sed 's/.*tick/tick/'
```

| Variable | Meaning |
|---|---|
| `NB_LEVEL` | Start on this level: its name (`"Stair Builder"`, `"Trail 5"`) or 1-based number. Skips the menu. |
| `NB_SCRIPT` | Comma-separated `ticks*keys` steps (details below). |
| `NB_SHOTS` | At these ticks, log every piece and save a screenshot. |
| `NB_SHOT_DIR` | Where screenshots go. |
| `NB_EXIT` | Quit at this tick. Leave a few ticks after the last shot, or the screenshot may not be written. |
| `NB_SAVE` | Progress file. **Always set it** in scripted runs so real progress isn't touched. |
| `NB_MENU` | Keep the menu open (to screenshot it). |

## Script steps

Each step is `N*keys`: keys are held, or pressed, for N ticks. An empty `N*` waits.

- Held keys (down for the whole step): `L` left, `R` right, `J` jump, `F` rays (fly).
- One-shot presses (on the step's first tick): `j` jump, `<` `>` left/right (the split and shape choosers use these), `r` reshape (opens the shape chooser on the next shape that fits; a second `r` or `j` takes it, so `1*r,1*r` reshapes once), `s` split, `m` merge, `t` switch piece, `z` sleep (park), `e` actions menu, `c` cancel.
- `N*@x:y`: autopilot steers the leader toward tile (x, y) for N ticks. Use it for rockets and free flight.

Patterns that work:

- **Start every script with `10*`** so the level finishes loading.
- **Jump:** `1*RJj,40*RJ`. You need both the press `j` and the held `J`; letting go of `J` early gives a short hop.
- **Split off pieces:** `1*s` opens the chooser, `1*<` and `1*>` change the number, and `1*s` (or `j`) confirms. Then `1*t` switches pieces and `1*z` puts one to sleep. A follower that lands on a plate it can press falls asleep there by itself.
- **Use the actions menu:** `1*e` opens it on the first card, `1*>` moves along, `1*j` picks (the cards are Shape, Split, Join, Sleep, minus the ones that don't apply).
- **Board a ray:** walk into it, e.g. `60*R`. Getting on reshapes automatically. Then wait with `N*` while it carries you.

## Reading the log

```
tick 560: level 7 Playing found 3/3 pieces: *7 1x7 at (61.2,1.0)
```

- The phase is `Playing` or `Complete`.
- `found a/b` is placed blocks collected out of the total.
- Each piece shows: `*` if it's the leader, its value, `cols x rows`, its **bottom-left corner** in tiles (y-up, not its centre), and `parked` if it's asleep.
- Rocket levels also show `planets v/n`.

To find a solution, take shots every 20–50 ticks, see where the piece stops, and adjust one step at a time. A run takes a few seconds.

## Screenshots

These are 2560×1440 PNGs, viewable with your image-reading tool. **They are all black when the Mac's display is asleep.** That's not a bug in the game, so use the log instead.

## Regression playtest

`tools/playtest.sh ["Level Name"...]` replays the known solution for each level in `SOLUTIONS` (`name|ticks|script`). A level passes if it's `Complete` at that tick. Each line prints the blocks found, e.g. `PASS Ten Friends (found 6/6)`. It runs every level at once, each at 10x speed (`NB_SPEED`, which works for any scripted run), so a full run takes about 30 seconds and opens a window per level. `NB_SPEED=1` runs them at normal speed.

When a level's layout changes, update its entry. Keep `ticks` a little after the moment the level completes.

## In the Claude Code sandbox

Run `cargo` and the game binary with the sandbox disabled; cargo writes to `~/.cargo`. In sandboxed and unsandboxed runs `$TMPDIR` points to different directories, so use the same mode when reading files a run wrote.
