# Ink Ride: guide for coding agents

Read [the guide for the whole repo](../../AGENTS.md) first: stack, commands, the sandbox and commit rules. Paths here are relative to this folder, and commands run from it.

The player writes, and a rider takes a roller coaster ride along the ink. It's a game first: good writing makes a better ride, and nothing is ever graded. [README.md](README.md) covers the controls and has a code map.

## Rules of the game (keep these true)

- **The rider follows the pen,** in the order drawn, like a bead on a wire. So lines that cross or go back over themselves never confuse it, and the wrong order gives a different ride, not a telling-off.
- **The first line starts at the rider.** Anywhere else and it shakes its head, with a ring of sparks where to begin.
- **A sharp point is a trick:** up to a tip is a somersault, down to one is a bounce. Curves and loops are neither.
- **The rider always gets to the end.** It never goes slower than `SLOWEST`, even straight up.
- **Dots and bars aren't ridden.** They're recognised when the pen lifts, and can be drawn any time after the first line starts.
- **Wobbly writing is good enough.** Shakiness only costs speed and rainbow. `wobbly_writing_is_good_enough` checks it.
- **A scribble runs out of ink,** or it would win everything. Then the rider rides what there is.
- **Missing some isn't failing.** The try stays as a faint ghost, and the word starts again at once.
- **No scores, grades or instructions in words.** The only text is what there is to write.
- **Everything is open** from the start, in every style.
- Progress is saved under `inkride-progress` as style and text ("cursive cat"). Never change that name, a `Style::name`, or a level's text.

## How the code fits together

- **The rules don't use Bevy's systems.** `Game::tick(pens)` moves everything on by a sixtieth of a second and returns `Event`s; `play` in [src/main.rs](src/main.rs) turns them into sound and particles. Unit tests write every level in every style this way.
- **The world** is 960 x 720 units with y up, always all on screen.
- **Letters** ([src/letters.rs](src/letters.rs)) are short lists of points that a smooth curve goes through, with `!` after a sharp one. Joined letters' points are put end to end and made into one curve, so the joins draw themselves. A letter ends low (near the baseline, sweeping up) or high (b, o, v, w). Points before `>` are left out after a high one.
- **The nib** only changes how ink looks (`Brush::ink`). It writes the cursive letters.
- **A ride** ([src/ride.rs](src/ride.rs)) is made from the ink, never from the letter it should be. `Track::new` finds the sharp turns and the shaky parts.
- **A sentence** keeps each word's ink in letter units, and `start_finale` lays it out in rows for one last ride.
- **Drawing** is one mesh for what changes when the player acts, rebuilt when `Game::version` or the menu changes, and one rebuilt every frame. [src/brush.rs](src/brush.rs) draws shapes into them, later ones on top. Only the particles and the front-page button are sprites.
- **Input:** one pointer writes at a time, so a resting hand does nothing.

## Commands

```sh
cargo test -p inkride       # rules, letters, and everything written in every style, without a window
tools/playtest.sh           # a letter, a word and a sentence in the real game; opens windows
NB_LEVEL=cat NB_STYLE=cursive NB_SCRIPT=write NB_SHOTS=200,450 NB_SHOT_DIR=$TMPDIR NB_EXIT=460 NB_SPEED=10 cargo run -p inkride
```

[src/dev.rs](src/dev.rs) explains the script's steps and `NB_LEVEL`, `NB_STYLE` and `NB_MENU`. To draw in a browser, `NB_LEVEL=cat NB_STYLE=print cargo test -p inkride pens -- --ignored --nocapture` prints the lines to draw, in world units.

Before you commit, `tools/playtest.sh` must pass if you touched anything but the docs.

## Adding things to write

1. Add the text to [src/levels.rs](src/levels.rs). Each page of the menu has room for what `tile` in [src/session.rs](src/session.rs) lays out; a test checks that tiles stay on screen.
2. A word needs a picture: add it to [src/pictures.rs](src/pictures.rs).
3. Only the capitals A, I, M, T and W are drawn. Add others to `ALONE`.
4. Look at it in all three styles, and run the tests.

## Gotchas

- **Narrow loops look like points** to `Track::new`. Keep a loop's top round, or the rider somersaults in an l.
- **Give a straight stem a point in its middle,** or the curve before it makes it bulge.
- **Screenshots come out black** when another window covers the game's. Use a high `NB_SPEED`, one run at a time, or the web page.
