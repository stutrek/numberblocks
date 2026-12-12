//! Picture sentences: what the game tells a child who can't read yet, as a
//! row of pieces, numbers and little pictures ("door 6, you 8, so split 2").
//! A sentence in words rides along as a small caption for grown-ups.
//!
//! Pure data with no Bevy; `ui::pics` paints the pictures and lays a
//! sentence out.

use crate::piece::shape::default_shape;

/// Something there's a picture of in a sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pic {
    /// A door that only lets its number in.
    Door,
    /// A club door: its times table gets in.
    Club,
    /// The level's exit flag.
    Flag,
    /// A staircase step.
    Step,
    /// A ray going up (or down): riders need its number of columns.
    RayUp,
    /// A ray going across: riders need its number of rows.
    RayAcross,
    Planet,
    LaunchPad,
    Rocket,
    /// Split: one piece into two.
    Split,
    /// Find more blocks.
    Collect,
    /// Change shape.
    Shape,
    /// Two pieces joining into one.
    Join,
    /// Something in the way.
    Wall,
    /// A Terrible Two.
    Two,
    /// Asleep, waiting.
    Zzz,
    Star,
    /// A piece wondering what to do: a thought bubble.
    Think,
}

/// One thing in a picture sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// A piece in its colours, with its number on top.
    Piece { value: u32, cols: u32, rows: u32 },
    /// A big numeral.
    Num(u32),
    /// A maths sign: '+', '-', 'x', '=', '>'.
    Op(char),
    /// A picture, with a number on it if `n` is set (the door's number, the
    /// ray's strands).
    Icon { pic: Pic, n: Option<u32> },
    /// A red cross over the glyph before it: "not this".
    Not,
    /// A fat arrow: "so do this".
    Then,
}

impl Glyph {
    /// A piece of `value` in its usual shape.
    pub fn piece(value: u32) -> Self {
        let s = default_shape(value.max(1));
        Self::Piece {
            value,
            cols: s.cols,
            rows: s.rows,
        }
    }

    pub fn shaped(value: u32, cols: u32, rows: u32) -> Self {
        Self::Piece { value, cols, rows }
    }

    pub fn icon(pic: Pic) -> Self {
        Self::Icon { pic, n: None }
    }

    /// A picture with a number on it.
    pub fn tagged(pic: Pic, n: u32) -> Self {
        Self::Icon { pic, n: Some(n) }
    }
}

/// A picture sentence and its caption in words.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Say {
    pub glyphs: Vec<Glyph>,
    pub caption: String,
}

impl Say {
    pub fn new(glyphs: Vec<Glyph>, caption: impl Into<String>) -> Self {
        Self {
            glyphs,
            caption: caption.into(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.glyphs.is_empty() && self.caption.is_empty()
    }
}

/// Words with no pictures, for messages not yet drawn.
impl From<String> for Say {
    fn from(caption: String) -> Self {
        Self {
            glyphs: Vec::new(),
            caption,
        }
    }
}

impl From<&str> for Say {
    fn from(caption: &str) -> Self {
        caption.to_string().into()
    }
}

/// "You're `value` but this wants `want`": the thing, you, and what to do
/// about it (split off the extra, or find the rest).
pub fn wants(thing: Glyph, want: u32, value: u32, caption: String) -> Say {
    let fix = if value > want {
        [Glyph::icon(Pic::Split), Glyph::Num(value - want)]
    } else {
        [Glyph::icon(Pic::Collect), Glyph::Num(want - value)]
    };
    let mut glyphs = vec![thing, Glyph::piece(value), Glyph::Then];
    glyphs.extend(fix);
    Say::new(glyphs, caption)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_alone_have_no_pictures() {
        let s: Say = "hello".into();
        assert!(s.glyphs.is_empty());
        assert_eq!(s.caption, "hello");
        assert!(Say::default().is_empty());
    }

    #[test]
    fn wanting_says_what_to_do() {
        let door = Glyph::tagged(Pic::Door, 6);
        let big = wants(door.clone(), 6, 8, String::new());
        assert_eq!(
            big.glyphs,
            vec![
                door.clone(),
                Glyph::piece(8),
                Glyph::Then,
                Glyph::icon(Pic::Split),
                Glyph::Num(2)
            ]
        );
        let small = wants(door, 6, 4, String::new());
        assert_eq!(small.glyphs[3], Glyph::icon(Pic::Collect));
        assert_eq!(small.glyphs[4], Glyph::Num(2));
    }

    #[test]
    fn pieces_take_their_usual_shape() {
        assert_eq!(Glyph::piece(6), Glyph::shaped(6, 2, 3));
        assert_eq!(Glyph::piece(0), Glyph::shaped(0, 1, 1));
    }
}
