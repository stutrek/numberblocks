# Hungry Blobs: guide for coding agents

Read [the guide for the whole repo](../../AGENTS.md) first: stack, commands, the sandbox and commit rules. Paths here are relative to this folder, and commands run from it.

The player rubs away sand with a finger, and a blob rolls down the tunnels and eats critters. Trampolines, cracked rock, sleepy boulders, water, clay, worms and dinosaurs make the puzzles. [README.md](README.md) covers the controls and has a code map.

## Rules of the game (keep these true)

- **Sand never moves by itself.** It's there until it's rubbed away, except that thin bits left near a rub crumble (`Ground::crumble`): lips, spikes and crusts trapped the blob. Sand only ever goes, and never falls or piles up.
- **The finger draws the line the blob's middle rolls along.** A tunnel's floor is the blob's radius and `SPARE` below the finger, and the rest of the tunnel is above. A rub that starts on the blob or a critter starts at that one's own floor, and doesn't climb first on the way down, so no lip holds it in.
- **A rubbed tunnel always fits the blob:** `RUB_R` (game.rs) stays above `FULL_R` (physics.rs), the blob's size once it has eaten everything.
- **Touching an edge takes a sliver, not a pit.** At first the cleared circle leans up or sideways into the open (`Ground::gentlest`), and digs just `NIBBLE` past the finger. It leans less the further the finger goes, and is a full tunnel by `DRAG`, with no sudden jump. Children touch edges to tidy them, and a whole circle there dropped the blob in a hole.
- **The blob grows with every critter it eats,** from `HUNGRY_R` to `FULL_R` in equal shares, however many critters the level has. It really is bigger: physics uses the same radius.
- **Critters fall and roll** in their bubbles, like the blob, once the sand under them is gone. So a blob that's too low isn't stuck: a critter can be dug down to it. Boulders roll past them: shoved, they ended up where the blob couldn't follow. The blob eats one at a touch, without being slowed.
- **A critter in a helium balloon floats up** (`Level::balloons`) and rests against the roof, or rises up a tunnel dug above it. In the open air it pops and falls back, so it can't float out of reach.
- **Eating a balloon lifts the blob** for `FLOAT` ticks, then it pops. The balloon shivers just before.
- **A tap pops a balloon,** the blob's too. Only a finger that goes down and up in one place (`STEADY`, input.rs) is a tap, so a tunnel can be dug from a balloon.
- **Rock can't be rubbed away,** and says so with a knock, dust and a shake.
- **A trampoline throws everything the same way** (`Trampoline::launch`), however it was hit, so a level can count on where the blob goes.
- **Cracked rock** breaks for a blob that has grown past `STRONG_R`, or for any boulder that touches it. Otherwise it says no, like rock. When the blob is big enough, it grins and the rock shivers. Whatever breaks it also clears the sand just around the hole (`ROOM`), or the round end of its tunnel would pinch it there.
- **Boulders** can't be rubbed away. They sleep until dug out, push the blob about, and never eat.
- **Water never appears or disappears,** and always settles. The blob and critters float, boulders sink, and balloons ignore it. A floating blob paddles slowly along the surface to the nearest critter, or to the head of a long-neck that's awake, or the two would bob side by side for ever.
- **Clay** squelches at a finger. Water, a worm or a charging triceratops melts a whole lump at once: worn away bit by bit, it left lips that trapped the blob. The blob and boulders don't affect it.
- **A worm** wakes at a touch and digs its path once, the same way every time, through sand and clay. The blob always fits its tunnel.
- **A placed dinosaur** (`Level::dinos`) wakes once `CLEAR` of its bones have no sand on them, and stays awake. A T. rex stomps three times, and the last breaks all the cracked rock and wakes every boulder. A long-neck tosses whatever touches its head, always the same way, as often as you like. A triceratops charges along its path once.
- **Anything that opens a hole clears the sand just around it** (`Game::clear_way`), or a ring of it pinches whatever falls through.
- **No fail screen.** When the blob can't go on (`Game::stuck`: nothing has happened for 8 seconds), the start-again button beats. It always works, at once.
- **No words or numbers** on screen. The hint is a hand showing the first rub, until the player rubs some sand.
- **Every level is open** from the start. The menu has pages of sixteen, and opens on the one with the next level. It ticks the finished ones and beats the next, or the arrow towards it.
- Finished levels are saved under `hungryblobs-progress`, **by level name**. Never change that name, or a level's.

## How the code fits together

- **The rules don't use Bevy's systems.** `Game::tick(strokes)` moves everything on by one tick and returns `Event`s; `play` in [src/main.rs](src/main.rs) runs it in `FixedUpdate` and turns events into sound and particles. Unit tests call `tick` directly and play whole levels in no time.
- **The world** is 960 x 720 units with y up, always all on screen. Rock is drawn past its edges to fill the window.
- **The ground** is two 240 x 180 grids, sand and rock, of how solid each spot is. The edge is at 0.5, with a ramp `RAMP` units wide, and a rub lowers the sand's values to the shape of the stroke. The ramp gives the blob a slope to be pushed out along, and the picture something to find the edge in.
- **The blob** is a circle checked at 32 points around its edge, eight times a tick. Critters and boulders are the same, and `physics::step` moves them all together. `MAX_SPEED` keeps each small step under `RAMP / 2`, the furthest it can be pushed out in one go; raise it and the blob can pass through thin walls.
- **Session** ([src/session.rs](src/session.rs)) holds which level is open, the menu, where the buttons are and what's finished. The menu's column on the left is for `LEAVE`, the button to the site's front page (`kit::site`), which only shows on the site or with `NB_SITE=1`. The game waits while the menu is open. A page's pictures are painted when it's first opened, one a frame, so the game starts quickly.
- **Drawing:** [src/render.rs](src/render.rs) reads `Game` and moves the pictures to match; [src/pictures.rs](src/pictures.rs) paints them. `show_level` swaps one level's pictures for the next's; starting a level again spawns nothing. Pupils are apart from the faces, to look about (`draw_pupils`).
- **The ground is drawn by a shader.** Each grid goes to the graphics card as a small picture, a byte to a cell, slightly blurred so gentle slopes don't ripple (`Grid::write`). [src/ground.wesl](src/ground.wesl) finds where it crosses 0.5 at every screen pixel, and adds the soil's layers, stones, light and shadows. Only what was dug is rewritten (`Ground::take_dirty`). It must work in WebGL2.
- **Water** ([src/water.rs](src/water.rs)) is made of drops that keep their speed, with pressure worked out on a grid of 8-unit cells twice a tick (the FLIP method). Passing water from cell to cell looked like syrup. The number of drops never changes. It sleeps once it's calm, and wakes when the ground near it changes or something moves in it. It's drawn with the ground's shader, as a plain material, from how wet each cell is.
- **Bodies and water:** `Body::swim` gives lift, drag and some of the current (`CARRY`), and things that plunge in push water down, never up. Let them tow it up, and a floating blob bounces higher and higher.
- **Water is the game's slowest part.** The crate is built for speed on the web too (`profile.wasm-release.package.hungryblobs`, in the root Cargo.toml): built for size, a slow tablet managed 3 frames a second. After a change to it, time High Tide in a browser with the processor slowed four times.
- **Worms and charges** share `Trip` ([src/worm.rs](src/worm.rs)), which follows a path.
- **Fossils** ([src/fossils.rs](src/fossils.rs)) are only for show, except the dinosaurs a level places ([src/dino.rs](src/dino.rs)), which are golden so they stand out. They share their shapes. Each level's are placed by its number, in sand that starts out whole, and painted as distances for the same shader. They show in the back of a tunnel too. Keep them pale, so they don't look like rock or critters.
- **The sky and plants** ([src/scene.rs](src/scene.rs)) are only for show too. A plant goes when the sand under it does.
- **Wobble:** the blob and the bubbles flip through 32 pictures of an uneven outline (`Wobble`, `soft_circle`). It's only for show; physics uses a true circle.
- **Input:** mouse, touches and scripts all go through `Input::press` and `lift`. A press that starts on a button never rubs.

## Commands

```sh
cargo test -p hungryblobs     # rules, physics, and every level's solution without a window
tools/playtest.sh             # the solutions in the real game, and a run that does nothing; opens a window for each
tools/playtest.sh Boing       # just that level
```

`NB_SCRIPT` plays the game from a script; [src/dev.rs](src/dev.rs) explains its steps, and `NB_LEVEL` and `NB_MENU`. It works with the settings in `kit::dev`:

```sh
NB_SCRIPT="30*,30*@170:520>350:420,60*" NB_SHOTS=100 NB_SHOT_DIR=$TMPDIR NB_EXIT=110 cargo run -p hungryblobs
```

Before you commit, `tools/playtest.sh` must pass if you touched anything but the docs. 

To see how a solution goes without a window, run `trace`. It prints what happens, and `NB_MAP` saves a map with the blob's route (`NB_MAP_AT` picks the tick, `NB_TICKS` how long to play):

```sh
NB_LEVEL="Mud Pie" NB_TICKS=600 NB_MAP=$TMPDIR/map.ppm cargo test -p hungryblobs trace -- --ignored --nocapture
```

## Adding or changing a level

1. Edit `LEVELS` in [src/levels.rs](src/levels.rs); [src/level.rs](src/level.rs) says what each part is. Leave out what a level hasn't got with `..Level::EMPTY`. The menu makes its own pages. Its order is the order in the file.
2. Add its line to `SOLUTIONS` in [tools/playtest.sh](tools/playtest.sh). Unit tests play the same lines, and check they still work when each rub is a bit off (`solutions_forgive_wobbly_rubs`). If that one fails, change the level, not the test.
3. `every_gimmick_is_needed` checks the same rubs don't win without the trampolines, boulders, water, worms or dinosaurs. It doesn't check balloons. Check by hand that another route doesn't skip them.

Hard-won advice:

- **Slope a critter's tunnel by 1 in 3 or more.** It has to start rolling by itself, and a shallow start can hold it.
- **Dig towards a balloon or a moving thing one step at a time,** with waits between. Opened too early, a balloon drifts off.
- **Start a cave that follows a throw about 26 units off the trampoline,** or sand is left on top of it.
- **Keep hollows smaller than a rub.** From a roomy one, a slightly high rub leaves a lip that traps the blob.
- **A critter placed in mid-air in a cave drops to the floor** as the level starts, so place it just above where it should lie, and where a thrown blob lands. To catch one in flight, put it in a balloon at the top of the throw.
- **Where the blob will float up to a roof, put the roof's highest point over a sloping floor.** Straight above the floor's peak, the blob balances on it when it's let down.
- **Land the blob on something flat.** A bowl throws it back the way it came.
- **Start each rub in a solution where the blob will be resting,** or a little lower. Starting above it leaves a lip.
- **Plan a throw with** `x = x0 + vx t`, `y = y0 + vy t - 450 t²`, from about 35 units off the trampoline's middle, and carve the cave along it, 48 to 60 in radius.
- **Give a boulder somewhere steep to end up,** or it bounces back and blocks the way.
- **Slope shelves by 1 in 9 or more,** or friction holds the blob.
- **Don't rely on a gap catching the blob:** at speed it flies over, and a boulder filling the gap leaves crevices to stick in. A floor to break is dependable.

- **Put a new element's first level before any that mixes it** with others. `LEVELS` can be reordered freely, as progress is saved by name, but the README's list must match.
- **End clay and cracked rock at the tunnel's floor,** or stand them on rock. Lower, they leave a pit when they go.
- **Run a cave right through clay,** or a lip of sand is left where it was.
- **Put rock under a dinosaur,** so digging it out doesn't dig the floor away. A charge's floor is its path less `Dino::feet`.
- **Keep worm and charge paths `FULL_R` or more from rock** (`worms_and_charges_keep_clear_of_rock`).
- **Fill a pool to one level.** An area that ends in the middle of a cave leaves a wall of water, which falls over as the level starts (`nothing_happens_without_rubbing`). Give each pool in a level its own area.
- **Critters in a pool float to the top,** so don't count on finding one at the bottom.
- **Put rock between a pool and a falling blob** that mustn't land in it. It skims across a sand ledge.

## Gotchas

- **A mistake in the shader doesn't stop the build,** or fail `tools/webcheck.mjs`: the sand just isn't there, and the browser's console says why. Look at a screenshot after changing it. WGSL reserves words such as `from`.
- **Shapes thinner than about 2 units break up in a fossil,** as its picture has a pixel to a unit.
- Screenshots come out black when the Mac's display is asleep, and sometimes when another window covers the game's, so take them one run at a time. Use the log line instead: it has the phase, critters eaten and where the blob is.
