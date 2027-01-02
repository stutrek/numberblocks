# Guide for coding agents

A workspace of games for young kids, on tablet and desktop. Each game has its own guide; **read it before touching that game**:

| Folder | What it is | Guide |
|---|---|---|
| [games/numberblocks/](games/numberblocks/) | Number Blocks, a puzzle platformer about numbers | [AGENTS.md](games/numberblocks/AGENTS.md) |
| [games/hungryblobs/](games/hungryblobs/) | Hungry Blobs: rub away sand so a blob rolls to its food | [AGENTS.md](games/hungryblobs/AGENTS.md) |
| [games/inkride/](games/inkride/) | Ink Ride: write letters and words, and a rider takes a roller coaster ride along them | [AGENTS.md](games/inkride/AGENTS.md) |
| [crates/kit/](crates/kit/) | What the games share | below |
| [web/](web/) | The site's front page, where players choose a game, and scripts the games' web pages share, inlined by trunk | |

Step-by-step guides for common jobs are in `.claude/skills/` (Claude Code loads them as skills; other agents can read them as plain Markdown). One named after a game is only for that game: a level guide for one game is wrong for another.

| Job | Guide |
|---|---|
| Start a new game | [new-game](.claude/skills/new-game/SKILL.md) |
| Number Blocks: add or change a level | [numberblocks-level-design](.claude/skills/numberblocks-level-design/SKILL.md) |
| Number Blocks: add an entity, hazard or mechanic | [numberblocks-new-mechanic](.claude/skills/numberblocks-new-mechanic/SKILL.md) |
| Number Blocks: run it from a script, find a solution | [numberblocks-playtest](.claude/skills/numberblocks-playtest/SKILL.md) |

## Working on a game that exists

1. Read its `AGENTS.md`: the rules that must stay true, how the code fits together, and its gotchas.
2. If a guide above covers the job, follow it.
3. Stay inside the game's folder. If the change belongs in `kit`, see the rules for it below.
4. Run the game's own checks as well as the ones under "Before you commit".
5. If you changed a rule, a command or the way the code fits together, update the game's `AGENTS.md`, `README.md` and guides in the same commit. If you learned something the hard way, add it to its gotchas.

## House rules, for every game

The players are young children, many too young to read.

- **Touch first,** and playable on desktop too. Big buttons for small fingers.
- **No harsh failure.** Nothing scary, no lives to run out of, and trying again is quick.
- **Always explain a "no".** When the game refuses something, show and sound it at once, so it never looks broken.
- **Pictures over words.** A hint must make sense without reading it.
- **Every level can be finished,** proved by a script that plays it.
- **Saved progress is never lost** by an update.
- **A way back:** each game opens on a menu with the button to the site's front page (`kit::site`). Backspace does the same. Keep it away from where the button that opens the menu is, so a double tap doesn't leave the game.
- **Works offline:** one visit saves the whole site. Nothing may be loaded from another site, or need a server while playing.
- **Never a blank page:** every game's page has [web/loading.js](web/loading.js), which shows something bouncing while the game loads, and a face with a try-again button if it can't start or stops. Its small print says what went wrong: on a tablet, that's the only error report there is.
- No image or audio files: pictures are painted and sounds made at startup, so there's nothing extra to download. (Number Blocks has one small font, built into the game file.)

## Stack

- Rust (edition 2024) with **Bevy 0.20**, `default-features = false`, features `2d`, `ui`, `bevy_audio`, `wav`. Bevy's API changes a lot between versions, so check the 0.20 docs (docs.rs/bevy/0.20.1) rather than older examples.
- Dependency versions and build profiles are set in the root [Cargo.toml](Cargo.toml); Cargo ignores profiles anywhere else.
- Each game is its own web page and wasm file, built with `trunk` from the game's folder.
- [tools/build-site.sh](tools/build-site.sh) builds the whole site into `dist/`: the front page ([web/index.html](web/index.html)) with each game in a folder of its own. It stops if a game has no picture to tap on the front page. It also writes `dist/sw.js`, the service worker that saves every file for playing offline: [web/sw.js](web/sw.js) with a list of the files and their hashes in front. The browser always opens the saved copy, so after a deploy the first page opened is still the old version; the new one is saved in the background and shown from the next page on. Pushing to `main` publishes the site to https://stutrek.github.io/numberblocks/ through [.github/workflows/pages.yml](.github/workflows/pages.yml).

## The kit

[crates/kit](crates/kit/src/lib.rs) has window setup (`app`), scripted-run helpers (`dev`), particles and floating text (`fx`), the `LevelEntity` marker (`level`), the picture painter (`paint`), seeded random numbers (`rng`), scrolling (`scroll`), the way back to the front page (`site`), saving (`storage`), sound synthesis (`synth`) and shared colours (`theme`).

- No game's rules go in it, and it never depends on a game.
- Move something in when a second game needs it, not before.
- A change here affects every game, so run every game's checks.
- `rng` must keep giving the same numbers for a seed: Number Blocks' levels are built from it.
- Each game saves under its own name (`kit::storage`). Never change a name: players would lose their progress. Games on one site share the browser's storage, so names must differ.

## Commands

```sh
cargo build                                # everything
cargo test --workspace                     # every unit test
cargo clippy --workspace --all-targets     # must stay warning-free
cargo check --workspace --target wasm32-unknown-unknown   # quick check that the web builds compile
cargo run -p numberblocks                  # play a game
(cd games/numberblocks && trunk build --release)          # a game's web page, into its dist/
node tools/webcheck.mjs games/numberblocks <folder>       # opens that page in headless Chromium: does it start, without errors, and does a tap wake the sound? Saves screenshots into <folder>
tools/build-site.sh                        # the whole site, into dist/
node tools/webcheck.mjs site <folder>      # the same check for the whole site: the front page fits every screen size, tapping a game opens it, the game goes back, everything still works offline, and an update arrives
```

## Before you commit

1. The tests and clippy pass with no warnings.
2. The checks in the guide of each game you affected pass (Number Blocks: `games/numberblocks/tools/playtest.sh`; Hungry Blobs: `games/hungryblobs/tools/playtest.sh`; Ink Ride: `games/inkride/tools/playtest.sh`).
3. The wasm check passes if you touched anything platform-specific (`#[cfg(target_arch = "wasm32")]`, storage, input, windowing).
4. `tools/webcheck.mjs` passes on a fresh `trunk build` if you touched a web page, `web/`, sound setup or dependencies. For the front page, `tools/build-site.sh` or the workflow, run `tools/build-site.sh` and `node tools/webcheck.mjs site <folder>`.
5. Only commit a tree that builds. A push to `main` deploys the site.

## Gotchas

- **Inside the Claude Code sandbox,** `cargo`, `trunk`, `git` writes and `gh` fail (they write to `~/.cargo` and `.git`, and the proxy breaks TLS). Run them with the sandbox disabled.
