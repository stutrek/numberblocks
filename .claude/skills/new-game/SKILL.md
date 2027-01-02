---
name: new-game
description: Start a new game in this workspace, from an empty folder under games/ to a window and web page that build, run and can be tested by script. Use when asked to make, add, scaffold or prototype another game here. For work on a game that already exists, read that game's AGENTS.md instead.
---

# Starting a new game

Read the root `AGENTS.md` first: its house rules apply to every game. Then agree these with the user, because they are hard to change later:

- **The idea:** what the player does with one finger, and what finishing a level looks like.
- **The folder name:** short and lowercase, `<game>` below. It is also the crate name, the save name and part of the web address.

## 1. Make the crate

Any folder in `games/` joins the workspace by itself. `games/<game>/Cargo.toml`:

```toml
[package]
name = "<game>"
version = "0.1.0"
edition.workspace = true
rust-version.workspace = true

[dependencies]
bevy.workspace = true
kit.workspace = true
```

Put a new dependency's version in the root `Cargo.toml` and use `.workspace = true` here. Changing Bevy's features there makes every game rebuild Bevy and grow, so ask first.

`games/<game>/src/main.rs`, a complete program to grow from:

```rust
#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "Bevy systems take many parameters with complex query types"
)]

//! One sentence: what the player does.

use bevy::prelude::*;

#[derive(Resource)]
struct Dev(kit::dev::Shots);

fn main() {
    App::new()
        .add_plugins(kit::app::default_plugins(
            "Game Title",
            kit::dev::window_size(),
        ))
        .insert_resource(ClearColor(Color::srgb(0.62, 0.85, 0.96)))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(Dev(kit::dev::Shots::from_env()))
        .init_resource::<kit::fx::Fx>()
        .add_systems(Startup, (spawn_camera, kit::dev::set_speed))
        // Spawning and despawning sprites belongs in Update, not PostUpdate:
        // Bevy panics if a new sprite is despawned in the frame it was made.
        .add_systems(Update, (kit::fx::spawn_bursts, kit::fx::update_particles))
        // The game's rules go in FixedUpdate, so scripted runs repeat exactly.
        .add_systems(FixedPostUpdate, shots_and_exit)
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Screenshots, logging and exit for scripted runs (see `kit::dev`).
fn shots_and_exit(mut commands: Commands, mut dev: ResMut<Dev>, mut exit: MessageWriter<AppExit>) {
    if let Some(t) = dev.0.tick(&mut commands) {
        info!("tick {t}: say here whether the level is done, and where things are");
    }
    dev.0.exit_if_due(&mut exit);
}
```

## 2. Make the web page

`games/<game>/Trunk.toml`:

```toml
[build]
target = "index.html"
dist = "dist"

[serve]
# Reachable from a tablet on the same network.
addresses = ["0.0.0.0"]
port = 8080
```

`games/<game>/index.html`: copy `games/numberblocks/index.html`, then change the `<title>` and the background colour (use the game's `ClearColor`, so there's no flash while it loads). Keep the `audio-unlock.js` link above the `rel="rust"` link: without it there is no sound on the web. Keep the `loading.js` link first: it shows something while the game loads, and a try-again button if it can't start. Keep the `offline.js` link too: it saves the site for playing offline, and `tools/build-site.sh` stops without either.

## 3. Use what's in the kit

Look in `crates/kit/src/` before writing any of this again:

| Need | Use |
|---|---|
| Sound effects | `kit::synth`: build samples with `tone`, `concat` and `mix`, then `source` |
| Pictures and icons | `kit::paint::Canvas`, painted at startup. The games ship no image or audio files |
| Particles, floating text | `kit::fx`. Floating text also needs the `spawn_saying(colour)` and `show_says` systems |
| Saving | `kit::storage::read("<game>-progress")` and `write`. The name must be the game's own, and can never change |
| A scrolling list | `kit::scroll` |
| The way back to the front page | `kit::site`: on the game's menu, if `has_front_page`, a button with `button_picture` that calls `leave`, and Backspace too. `NB_SITE=1` shows it on desktop |
| Random numbers | `kit::rng::XorShift`, seeded, so a level comes out the same every time |
| Cleaning up a level | tag its entities with `kit::level::LevelEntity`, and despawn those when the next one loads |

Number Blocks is a good example of the rest (menu, toolbar, input mapping), but its code is about number pieces and tiles. If the new game really needs the same thing, move the general part into `kit` and make both games use it; don't copy it, and don't make one game depend on another.

## 4. Build one level that can be finished, then test it by script

Get one small level playable from start to finish before adding content, and have the user try it on a tablet.

- Put the rules (what moves, what wins) in plain functions without Bevy, with unit tests beside them.
- Add a scripted player that reads `NB_SCRIPT` and feeds input to the game each fixed tick. Which steps it understands is up to the game: Number Blocks uses held keys, but a drawing game needs strokes. See `games/numberblocks/src/dev.rs`.
- Make the `tick` log line say whether the level is complete.
- Add `tools/playtest.sh`, modelled on `games/numberblocks/tools/playtest.sh`, that replays a known solution for every level. Set `NB_SAVE` to a scratch file so it never touches real progress.

## 5. Write the game's own guide

- `games/<game>/AGENTS.md`: what the game is, its rules that must stay true, how the code fits together, its commands and gotchas. Add `games/<game>/CLAUDE.md` containing `@AGENTS.md`.
- `games/<game>/README.md`: how to play, controls, code map.
- Add the game to the tables in the root `AGENTS.md` and `README.md`.
- When a job on the game has steps worth repeating, such as adding a level, write a skill named `<game>-<job>`.

## 6. Check it

```sh
cargo test --workspace && cargo clippy --workspace --all-targets
cargo check --workspace --target wasm32-unknown-unknown
NB_SHOTS=60 NB_SHOT_DIR=$TMPDIR NB_EXIT=70 cargo run -p <game>    # look at the screenshot
(cd games/<game> && trunk build --release)
node tools/webcheck.mjs games/<game> $TMPDIR/web                  # look at these screenshots too
```

## 7. Put it on the site

`tools/build-site.sh` builds every game that has an `index.html` into its own folder of the site, `/numberblocks/<game>/`, next to the front page where players choose. It fails, and so does publishing, until the front page has a picture for the game. So do this before the game reaches `main`:

1. In `web/index.html`, copy one of the `<a class="game" href="<game>/">` cards and draw a scene from the new game as inline SVG. Keep everything that matters inside the 300 x 300 `viewBox`, and draw the background well past its edges: it fills whatever shape the card is. Give `id`s names no other card uses.
2. Add the game's address to its `README.md`.
3. Build and check the whole site, and look at the `front-*.png` screenshots. If the cards no longer fit on the smallest screens, the front page needs a new layout.

```sh
tools/build-site.sh
node tools/webcheck.mjs site $TMPDIR/site
```

A push to `main` publishes the site, so ask the user before pushing.
