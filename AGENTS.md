# Guide for coding agents

A workspace of games for young kids, on tablet and desktop. Each game has its own guide; **read it before touching that game**:

| Folder | What it is | Guide |
|---|---|---|
| [games/numberblocks/](games/numberblocks/) | Number Blocks, a puzzle platformer about numbers | [AGENTS.md](games/numberblocks/AGENTS.md) |
| [crates/kit/](crates/kit/) | What the games share | below |
| [web/](web/) | Scripts the games' web pages share, inlined by trunk | |

The skills in `.claude/skills/` are for Number Blocks.

## Stack

- Rust (edition 2024) with **Bevy 0.20**, `default-features = false`, features `2d`, `ui`, `bevy_audio`, `wav`. Bevy's API changes a lot between versions, so check the 0.20 docs (docs.rs/bevy/0.20.1) rather than older examples.
- Dependency versions and build profiles are set in the root [Cargo.toml](Cargo.toml); Cargo ignores profiles anywhere else.
- Each game is its own web page and wasm file, built with `trunk` from the game's folder. Pushing to `main` publishes to https://stutrek.github.io/numberblocks/ through [.github/workflows/pages.yml](.github/workflows/pages.yml).

## The kit

[crates/kit](crates/kit/src/lib.rs) has window setup (`app`), scripted-run helpers (`dev`), particles and floating text (`fx`), the `LevelEntity` marker (`level`), the picture painter (`paint`), seeded random numbers (`rng`), scrolling (`scroll`), saving (`storage`), sound synthesis (`synth`) and shared colours (`theme`).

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
```

## Before you commit

1. The tests and clippy pass with no warnings.
2. The checks in the guide of each game you affected pass (Number Blocks: `games/numberblocks/tools/playtest.sh`).
3. The wasm check passes if you touched anything platform-specific (`#[cfg(target_arch = "wasm32")]`, storage, input, windowing).
4. Only commit a tree that builds. A push to `main` deploys the site.

## Gotchas

- **Inside the Claude Code sandbox,** `cargo`, `trunk`, `git` writes and `gh` fail (they write to `~/.cargo` and `.git`, and the proxy breaks TLS). Run them with the sandbox disabled.
