# Kids' games

Browser and desktop games for young kids, on a tablet or computer, written in Rust with [Bevy](https://bevy.org). Play them at https://stutrek.github.io/numberblocks/

They work offline. Open the site once with a network and leave it open for a minute or two while it saves every game (about 45 MB on the device). On an iPad or iPhone, use Share, then Add to Home Screen, and open it once from there while still online: Safari clears what a website saved, progress included, if it isn't visited for a while, but not for an app on the home screen.

- **[Number Blocks](games/numberblocks/README.md):** a puzzle platformer where you play a number.
- **[Hungry Blobs](games/hungryblobs/README.md):** rub away sand so a hungry blob rolls down to its food. Sixty-six levels.
- **[Ink Ride](games/inkride/README.md):** write letters, words and sentences, and a little rider takes a roller coaster ride along your line. Print, cursive and a broad nib.

## Layout

| Folder | What's in it |
|---|---|
| [games/](games/) | One folder per game, each its own crate and its own web page |
| [crates/kit/](crates/kit/) | What the games share |
| [web/](web/) | The front page, where players choose a game, and scripts the games' web pages share |

## Run it

```sh
cargo run -p numberblocks                          # desktop
cd games/numberblocks && trunk serve --release     # web, at http://<this-computer>:8080 (works from a tablet on the same Wi-Fi)
tools/build-site.sh                                # the whole site, into dist/
cargo test --workspace                             # every unit test
```

The web build needs `trunk` (`cargo install trunk --locked`) and the `wasm32-unknown-unknown` target. Every push to `main` builds the site and publishes it, through [.github/workflows/pages.yml](.github/workflows/pages.yml).

Coding agents (and people) should start with [AGENTS.md](AGENTS.md).
