# Kids' games

Browser and desktop games for young kids, on a tablet or computer, written in Rust with [Bevy](https://bevy.org).

- **[Number Blocks](games/numberblocks/README.md):** a puzzle platformer where you play a number. Play it at https://stutrek.github.io/numberblocks/
- **[Hungry Blobs](games/hungryblobs/README.md):** rub away sand so a hungry blob rolls down to its food. One level so far, and not on the site yet.

## Layout

| Folder | What's in it |
|---|---|
| [games/](games/) | One folder per game, each its own crate and its own web page |
| [crates/kit/](crates/kit/) | What the games share |
| [web/](web/) | Scripts the games' web pages share |

## Run it

```sh
cargo run -p numberblocks                          # desktop
cd games/numberblocks && trunk serve --release     # web, at http://<this-computer>:8080 (works from a tablet on the same Wi-Fi)
cargo test --workspace                             # every unit test
```

The web build needs `trunk` (`cargo install trunk --locked`) and the `wasm32-unknown-unknown` target. Every push to `main` builds the site and publishes it, through [.github/workflows/pages.yml](.github/workflows/pages.yml).

Coding agents (and people) should start with [AGENTS.md](AGENTS.md).
