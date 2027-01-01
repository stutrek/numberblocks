//! Number colours: each number has its own colour, like the show. Seven is
//! a rainbow, nine is three greys, ten is white with red borders, and bigger
//! numbers are tens plus the colour of what's left over.

use bevy::prelude::*;

use crate::level::LevelKind;

pub(crate) const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub const RED: Color = rgb(232, 38, 43);
const ORANGE: Color = rgb(247, 147, 30);
const YELLOW: Color = rgb(255, 210, 31);
const GREEN: Color = rgb(61, 181, 74);
const CYAN: Color = rgb(46, 183, 232);
const INDIGO: Color = rgb(106, 75, 163);
pub const MAGENTA: Color = rgb(229, 0, 126);
pub const WHITE: Color = rgb(255, 255, 255);
const RAINBOW: [Color; 7] = [
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    rgb(46, 150, 232),
    rgb(59, 75, 168),
    rgb(142, 68, 173),
];
const GREYS: [Color; 3] = [rgb(94, 96, 100), rgb(142, 144, 148), rgb(191, 193, 196)];

/// What a kind of level looks like: its sky from top to bottom, three rows
/// of hills from the furthest to the nearest, and its ground.
pub struct Scenery {
    pub sky: [Color; 2],
    pub hills: [Color; 3],
    pub earth: Color,
    /// Grass, sand or dust on top of the earth.
    pub top: Color,
}

pub fn scenery(kind: LevelKind) -> Scenery {
    match kind {
        LevelKind::Land => Scenery {
            sky: [rgb(116, 196, 242), rgb(217, 242, 251)],
            hills: [rgb(181, 223, 214), rgb(147, 207, 166), rgb(116, 189, 120)],
            earth: rgb(138, 90, 54),
            top: rgb(93, 187, 76),
        },
        LevelKind::Rays => Scenery {
            sky: [rgb(255, 185, 138), rgb(255, 233, 196)],
            hills: [rgb(244, 180, 140), rgb(231, 154, 114), rgb(213, 127, 91)],
            earth: rgb(178, 84, 54),
            top: rgb(244, 168, 100),
        },
        LevelKind::Rocket => Scenery {
            sky: [rgb(21, 19, 58), rgb(64, 44, 120)],
            hills: [rgb(43, 35, 88), rgb(58, 45, 112), rgb(75, 58, 136)],
            earth: rgb(109, 106, 134),
            top: rgb(179, 176, 204),
        },
        LevelKind::Race => Scenery {
            sky: [rgb(122, 206, 232), rgb(226, 246, 226)],
            hills: [rgb(196, 229, 205), rgb(160, 214, 160), rgb(128, 196, 118)],
            earth: rgb(84, 86, 100),
            top: rgb(245, 245, 240),
        },
    }
}
pub const INK: Color = rgb(30, 30, 50);

pub(crate) fn darker(c: Color, f: f32) -> Color {
    let s = c.to_srgba();
    Color::srgb(s.red * f, s.green * f, s.blue * f)
}

/// `c`, mixed `f` of the way to white.
pub(crate) fn lighter(c: Color, f: f32) -> Color {
    let s = c.to_srgba();
    let up = |v: f32| v + (1.0 - v) * f;
    Color::srgb(up(s.red), up(s.green), up(s.blue))
}

/// Colour of the `j`th block (counting from the bottom-left, row by row) of
/// a number below 10.
fn small_number_color(n: u32, j: u32) -> Color {
    match n {
        1 => RED,
        2 => ORANGE,
        3 => YELLOW,
        4 => GREEN,
        5 => CYAN,
        6 => INDIGO,
        7 => RAINBOW[(j % 7) as usize],
        8 => MAGENTA,
        9 => GREYS[((j / 3) % 3) as usize],
        _ => WHITE,
    }
}

/// Border of the `group`th ten in a number whose tens digit is `digit`. As
/// in the show, tens are white and the border is the colour of the tens
/// digit: 10s red, 20s orange, 30s yellow ... 70 a rainbow (one colour per
/// ten), 90 three greys.
fn tens_border(digit: u32, group: u32) -> Color {
    match digit {
        7 => RAINBOW[(group % 7) as usize],
        9 => GREYS[((group / 3) % 3) as usize],
        d => small_number_color(d, 0),
    }
}

/// (fill, border) for block `i` of a piece worth `value`. Numbers of 10 and
/// up are white blocks bordered in the colour of their tens digit (a
/// hundred is red, like a ten), plus the remainder in its own colours.
pub fn block_style(value: u32, i: u32) -> (Color, Color) {
    let hundreds = value / 100 * 100;
    if i < hundreds {
        return (WHITE, RED);
    }
    let tens = (value - hundreds) / 10 * 10;
    if i < hundreds + tens {
        return (WHITE, tens_border(tens / 10, (i - hundreds) / 10));
    }
    let rem = value - hundreds - tens;
    let fill = small_number_color(rem, i - hundreds - tens);
    (fill, darker(fill, 0.72))
}

/// One colour for a whole number, for rays, gates, planets and sparkles:
/// below 10 its own colour, a whole number of tens the colour of their
/// border (20 orange, 100 red), and otherwise the colour of what's left
/// over (23 is yellow).
pub fn number_color(n: u32) -> Color {
    match n {
        0 => WHITE,
        1..=9 => small_number_color(n, 0),
        _ if n.is_multiple_of(100) => RED,
        _ if n.is_multiple_of(10) => tens_border(n % 100 / 10, 0),
        _ => small_number_color(n % 10, 0),
    }
}

/// The colour of a ray, or a set of rays: the colour of that number.
pub fn ray_color(n: u32) -> Color {
    number_color(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tens_are_bordered_in_the_tens_digit_colour() {
        assert_eq!(block_style(10, 9), (WHITE, RED));
        assert_eq!(block_style(15, 3), (WHITE, RED));
        assert_eq!(block_style(20, 19), (WHITE, ORANGE));
        assert_eq!(block_style(34, 0), (WHITE, YELLOW));
        assert_eq!(block_style(34, 30).0, GREEN);
        assert_eq!(block_style(70, 0).1, RAINBOW[0]);
        assert_eq!(block_style(70, 69).1, RAINBOW[6]);
        assert_eq!(block_style(90, 89).1, GREYS[2]);
        assert_eq!(block_style(100, 99), (WHITE, RED));
        assert_eq!(block_style(121, 105), (WHITE, ORANGE));
        assert_eq!(block_style(121, 120).0, RED);
    }

    #[test]
    fn one_colour_per_number() {
        assert_eq!(number_color(4), GREEN);
        assert_eq!(number_color(10), RED);
        assert_eq!(number_color(20), ORANGE);
        assert_eq!(number_color(23), YELLOW);
        assert_eq!(number_color(100), RED);
    }
}
