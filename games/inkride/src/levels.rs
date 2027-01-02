//! What there is to write.

/// The three kinds of thing to write, each with a page on the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Kind {
    #[default]
    Letters,
    Words,
    Sentences,
}

pub struct Level {
    pub text: &'static str,
    /// Which picture it brings to life (see `pictures.rs`).
    pub picture: &'static str,
}

const fn l(text: &'static str, picture: &'static str) -> Level {
    Level { text, picture }
}

/// Grouped by how the pen moves, not by the alphabet: down strokes and
/// valleys, then round ones, then humps, then zigzags and tails.
const LETTERS: &[Level] = &[
    l("l", ""),
    l("i", ""),
    l("t", ""),
    l("u", ""),
    l("w", ""),
    l("e", ""),
    l("c", ""),
    l("o", ""),
    l("a", ""),
    l("d", ""),
    l("g", ""),
    l("q", ""),
    l("s", ""),
    l("f", ""),
    l("n", ""),
    l("m", ""),
    l("h", ""),
    l("r", ""),
    l("b", ""),
    l("p", ""),
    l("k", ""),
    l("v", ""),
    l("x", ""),
    l("y", ""),
    l("j", ""),
    l("z", ""),
];

const WORDS: &[Level] = &[
    l("cat", "cat"),
    l("sun", "sun"),
    l("bee", "bee"),
    l("egg", "egg"),
    l("dog", "dog"),
    l("bus", "bus"),
    l("hat", "hat"),
    l("bug", "bug"),
    l("fish", "fish"),
    l("moon", "moon"),
    l("tree", "tree"),
    l("star", "star"),
];

const SENTENCES: &[Level] = &[
    l("I see a bee.", "bee"),
    l("The cat sat.", "cat"),
    l("My dog can dig.", "dog"),
    l("The sun is hot.", "sun"),
    l("A fish can jump.", "fish"),
    l("We go on a bus.", "bus"),
];

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Letters, Kind::Words, Kind::Sentences];

    pub fn levels(self) -> &'static [Level] {
        match self {
            Kind::Letters => LETTERS,
            Kind::Words => WORDS,
            Kind::Sentences => SENTENCES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_there_once() {
        let mut all: Vec<&str> = LETTERS.iter().map(|l| l.text).collect();
        all.sort_unstable();
        let alphabet: Vec<String> = ('a'..='z').map(String::from).collect();
        assert_eq!(all, alphabet);
    }
}
