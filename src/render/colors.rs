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

pub const SKY: Color = rgb(159, 216, 245);
pub const CANYON_SKY: Color = rgb(255, 214, 170);
pub const SPACE: Color = rgb(14, 16, 40);
pub const TRACK_SKY: Color = rgb(206, 238, 196);

pub fn sky_for(kind: LevelKind) -> Color {
    match kind {
        LevelKind::Land => SKY,
        LevelKind::Rays => CANYON_SKY,
        LevelKind::Rocket => SPACE,
        LevelKind::Race => TRACK_SKY,
    }
}
pub const INK: Color = rgb(30, 30, 50);

pub(crate) fn darker(c: Color, f: f32) -> Color {
    let s = c.to_srgba();
    Color::srgb(s.red * f, s.green * f, s.blue * f)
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

/// (fill, border) for block `i` of a piece worth `value`. Numbers above 10
/// are tens in the 10 style (white with red borders) plus the remainder in
/// its own colours.
pub fn block_style(value: u32, i: u32) -> (Color, Color) {
    let tens = value / 10 * 10;
    if i < tens {
        return (WHITE, RED);
    }
    let rem = value - tens;
    let fill = small_number_color(rem, i - tens);
    (fill, darker(fill, 0.72))
}

/// The colour of a ray, or a set of rays: the colour of that number.
pub fn ray_color(n: u32) -> Color {
    if n == 0 { WHITE } else { block_style(n, 0).0 }
}
