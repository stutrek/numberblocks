# Ink Ride

A handwriting game for children from about five, on a tablet or computer. Write a letter, a word or a sentence, and a little rider takes a roller coaster ride along the line you drew.

**Play in a browser:** https://stutrek.github.io/numberblocks/inkride/

## How to play

| Action | Touch or pen | Desktop |
|---|---|---|
| Write | draw, starting at the rider | drag the mouse |
| Dot an i, cross a t | tap, or draw across | click, or drag |
| Set off before every berry has ink | the green arrow | the arrow, or Space / Enter |
| Start the word again | the round-arrow button | the button, or R |
| Choose letters, words or sentences, and print, cursive or broad nib | the four-squares button, then the top row | the same, or Esc |
| Choose another game (website only) | the arrow button on the menu | the same, or Backspace on the menu |
| Next one, once finished | the green arrow | the arrow, or Space / Enter |

- Put ink on every berry. Each one plays a note, and after the last the rider sets off.
- The rider goes **exactly where the pen went, in the same order.** It turns a somersault at a sharp tip, springs off a sharp bottom, and hops to the next line wherever the pen was lifted.
- A smooth line grows a rainbow behind the rider. Shaky lines rattle it, and a gap starts the rainbow again, so joined writing makes the longest ones.
- A tall letter reaches the sky, a small one stands on the grass up to the dashes, and a tail goes down in the earth.
- The dot on an i is a balloon, and the bar of a t is a plank.
- There's enough ink in the bottle for the word and plenty to spare, but not for a scribble over everything.
- Missed some? The rider looks puzzled, and you write it again over a faint copy of your last try.
- A sentence is written a word at a time. Then the rider rides all of it, in your own writing.

Finished ones get a gold frame and a tick on the menu, for each style. Progress is saved in `~/.inkride-progress` on desktop and in browser storage on the web.

## What there is to write

- **Letters:** all twenty-six small ones, in groups that move the pen the same way.
- **Words:** cat, sun, bee, egg, dog, bus, hat, bug, fish, moon, tree, star.
- **Sentences:** I see a bee. The cat sat. My dog can dig. The sun is hot. A fish can jump. We go on a bus.

## Code map

| File | What's in it |
|---|---|
| [letters.rs](src/letters.rs) | The alphabet as pen strokes, and putting words together |
| [levels.rs](src/levels.rs) | What there is to write |
| [game.rs](src/game.rs) | The rules: ink, berries, tries, sentences |
| [ride.rs](src/ride.rs) | The ride: speed, points, loops and shakiness |
| [session.rs](src/session.rs) | The menu, the buttons, saved progress |
| [input.rs](src/input.rs) | Mouse, touch and keys |
| [render.rs](src/render.rs), [brush.rs](src/brush.rs), [pictures.rs](src/pictures.rs) | Drawing |
| [sound.rs](src/sound.rs) | Sounds |
| [dev.rs](src/dev.rs) | Scripted runs |
