//! The alphabet as pen strokes, in the order a teacher would write them, and
//! words put together from them.
//!
//! Units: small letters are 1 high, the baseline is y = 0, tall letters reach
//! 2 and tails go down to -1. A stroke is a smooth curve through its points.
//! A `!` after a point makes it a sharp one, where the pen turns back.

use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Style {
    #[default]
    Print,
    Cursive,
    /// Cursive with a broad nib: thick and thin lines.
    Nib,
}

impl Style {
    pub const ALL: [Style; 3] = [Style::Print, Style::Cursive, Style::Nib];

    /// Progress is saved under these, so never change them.
    pub fn name(self) -> &'static str {
        match self {
            Style::Print => "print",
            Style::Cursive => "cursive",
            Style::Nib => "nib",
        }
    }

    pub fn joined(self) -> bool {
        self != Style::Print
    }
}

struct Glyph {
    c: char,
    /// Strokes, with `|` between them.
    strokes: &'static str,
    /// The dot on an i, and the bars on a t: added after the word is written.
    dot: Option<(f32, f32)>,
    bars: &'static [[f32; 4]],
}

const fn g(c: char, strokes: &'static str) -> Glyph {
    Glyph {
        c,
        strokes,
        dot: None,
        bars: &[],
    }
}

const fn dotted(c: char, strokes: &'static str, x: f32, y: f32) -> Glyph {
    Glyph {
        dot: Some((x, y)),
        ..g(c, strokes)
    }
}

const fn barred(c: char, strokes: &'static str, bars: &'static [[f32; 4]]) -> Glyph {
    Glyph {
        bars,
        ..g(c, strokes)
    }
}

/// Capitals and the full stop are the same in every style. They don't join.
const ALONE: &[Glyph] = &[
    barred('A', ".65,2 0,0 | .65,2 1.3,0", &[[0.22, 0.7, 1.08, 0.7]]),
    barred(
        'I',
        ".4,2 .4,0",
        &[[0.0, 2.0, 0.8, 2.0], [0.0, 0.0, 0.8, 0.0]],
    ),
    g('M', "0,2 0,0 | 0,2 .65,.6! 1.3,2! 1.3,0"),
    barred('T', ".6,2 .6,0", &[[0.0, 2.0, 1.2, 2.0]]),
    g('W', "0,2 .4,0! .8,1.7! 1.2,0! 1.6,2"),
    dotted('.', "", 0.1, 0.06),
];

const PRINT: &[Glyph] = &[
    g('a', ".82,.78 .45,1 0,.5 .45,0 .82,.35 .85,.65 .85,1! .85,0"),
    g('b', "0,2 0,0! 0,.45 .07,.72 .45,1 .87,.5 .45,0 .05,.25"),
    g('c', ".8,.8 .45,1 0,.5 .45,0 .8,.2"),
    g('d', ".82,.78 .45,1 0,.5 .45,0 .82,.35 .85,.65 .85,2! .85,0"),
    g('e', ".03,.52 .85,.52! .45,1 0,.5 .45,0 .8,.2"),
    barred(
        'f',
        ".8,1.8 .52,2 .25,1.65 .25,1.1 .25,0",
        &[[-0.1, 1.0, 0.65, 1.0]],
    ),
    g(
        'g',
        ".82,.78 .45,1 0,.5 .45,0 .82,.35 .85,.65 .85,1! .85,0 .84,-.6 .45,-1 .05,-.8",
    ),
    g('h', "0,2 0,0! 0,.45 .07,.72 .42,1 .75,.65 .75,.3 .75,0"),
    dotted('i', "0,1 0,0", 0.0, 1.5),
    dotted('j', ".4,1 .4,.3 .4,-.6 .1,-1 -.2,-.85", 0.4, 1.5),
    g('k', "0,2 0,0 | .7,1 .02,.45! .75,0"),
    g('l', "0,2 0,0"),
    g(
        'm',
        "0,1 0,0! 0,.5 .07,.76 .35,1 .62,.7 .62,.4 .62,0! .62,.5 .69,.76 .97,1 1.24,.7 1.24,.4 1.24,0",
    ),
    g('n', "0,1 0,0! 0,.45 .07,.72 .42,1 .75,.65 .75,.3 .75,0"),
    g('o', ".7,.91 .45,1 0,.5 .45,0 .9,.5 .7,.91"),
    g('p', "0,1 0,-1! 0,.4 .07,.72 .45,1 .87,.5 .45,0 .05,.25"),
    g(
        'q',
        ".82,.78 .45,1 0,.5 .45,0 .82,.35 .85,.65 .85,1! .85,-1! 1.1,-.75",
    ),
    g('r', "0,1 0,0! 0,.45 .07,.72 .35,.97 .62,.9"),
    g('s', ".7,.82 .38,1 .08,.76 .38,.5 .7,.25 .35,0 .03,.17"),
    barred(
        't',
        ".3,1.7 .3,1 .3,.35 .52,0 .75,.12",
        &[[-0.05, 1.0, 0.68, 1.0]],
    ),
    g('u', "0,1 0,.4 .36,0 .72,.35 .75,.65 .75,1! .75,0"),
    g('v', "0,1 .4,0! .8,1"),
    g('w', "0,1 .3,0! .6,1! .9,0! 1.2,1"),
    g('x', "0,1 .75,0 | .75,1 0,0"),
    g('y', "0,1 .42,0 | .85,1 .05,-1"),
    g('z', "0,1 .7,1! 0,0! .75,0"),
];

/// These are joined into one line: the curve carries on from the end of one
/// letter to the start of the next. Points before a `>` are only the way in
/// from a letter that ended low.
const CURSIVE: &[Glyph] = &[
    g(
        'a',
        "-.05,.5 .35,.97 > .8,.86! .42,1 0,.5 .38,0 .78,.4 .85,1! .84,.3 1.02,0 1.3,.2",
    ),
    g(
        'b',
        ".2,.6 > .5,1.5 .28,2 .04,1.5 .03,.4 .38,0 .75,.45 .62,.95! 1.1,.9",
    ),
    g('c', "-.05,.5 .35,.97 > .75,.84! .42,1 0,.5 .42,0 .85,.2"),
    g(
        'd',
        "-.05,.5 .35,.97 > .8,.86! .42,1 0,.5 .38,0 .8,.45 .85,1 .85,2! .85,1 .84,.3 1.02,0 1.3,.2",
    ),
    g('e', ".2,.28 .68,.62 .42,1 .05,.5 .4,0 .82,.2"),
    g(
        'f',
        ".2,.6 > .52,1.5 .3,2 .06,1.5 .05,.2 .05,-.6 .25,-1 .43,-.6 .1,0! .65,.15",
    ),
    g(
        'g',
        "-.05,.5 .35,.97 > .8,.86! .42,1 0,.5 .38,0 .78,.4 .85,1! .85,0 .83,-.65 .5,-1 .3,-.7 .8,-.15 1.2,.2",
    ),
    g(
        'h',
        ".2,.6 > .5,1.5 .28,2 .04,1.5 .03,.8 .03,0! .08,.5 .45,1 .76,.65 .76,.3 .92,0 1.2,.2",
    ),
    dotted('i', "0,1! -.01,.3 .17,0 .45,.2", 0.0, 1.5),
    dotted(
        'j',
        "0,1! 0,0 -.02,-.65 -.35,-1 -.55,-.7 -.05,-.15 .35,.2",
        0.0,
        1.5,
    ),
    g(
        'k',
        ".2,.6 > .5,1.5 .28,2 .04,1.5 .03,.8 .03,0! .1,.6 .45,1 .58,.75 .12,.5! .55,.12 .75,0 1.0,.2",
    ),
    g('l', ".2,.6 > .5,1.5 .28,2 .04,1.5 .03,.4 .25,0 .55,.2"),
    g(
        'm',
        "0,.85 .15,1 .28,.75 .28,0! .35,.6 .62,1 .78,.75 .78,0! .85,.6 1.12,1 1.28,.7 1.28,.3 1.45,0 1.72,.2",
    ),
    g(
        'n',
        "0,.85 .15,1 .28,.75 .28,0! .35,.6 .64,1 .82,.7 .82,.3 .98,0 1.25,.2",
    ),
    g(
        'o',
        "-.05,.5 .3,.97 > .65,.91! .4,1 0,.5 .42,0 .85,.5 .58,.98! 1.05,.92",
    ),
    g(
        'p',
        "0,1! 0,-1! 0,.1 .1,.65 .42,1 .8,.5 .45,0 .08,.14! .5,0 .9,.2",
    ),
    g(
        'q',
        "-.05,.5 .35,.97 > .8,.86! .42,1 0,.5 .38,0 .78,.4 .85,1! .85,-.1 .86,-.65 1.02,-1 1.18,-.65 .88,0! 1.3,.2",
    ),
    g('r', "0,1.08! .18,.88 .5,.92! .5,.3 .68,0 .95,.2"),
    g('s', ".35,1.08! .6,.42 .32,0 -.05,.16! .38,0 .85,.2"),
    barred(
        't',
        "0,1.7! 0,.9 -.01,.3 .17,0 .45,.2",
        &[[-0.36, 1.0, 0.36, 1.0]],
    ),
    g('u', "0,1! 0,.35 .3,0 .7,.5 .75,1! .74,.3 .92,0 1.2,.2"),
    g('v', "0,.85 .15,1 .28,.75 .45,0! .8,.55 .82,.98! 1.25,.92"),
    g(
        'w',
        "0,1! 0,.35 .28,0 .6,.5 .62,1! .62,.35 .9,0 1.2,.5 1.22,.98! 1.65,.92",
    ),
    barred(
        'x',
        "0,.85 .15,1 .32,.75 .45,.2 .65,0 .9,.2",
        &[[0.66, 0.97, -0.1, 0.02]],
    ),
    g(
        'y',
        "0,1! 0,.35 .3,0 .7,.5 .75,1! .75,0 .73,-.65 .4,-1 .2,-.7 .7,-.15 1.1,.2",
    ),
    g(
        'z',
        "0,.85 .28,1 .5,.72 .08,0! .36,.05 .42,-.5 .12,-1 -.05,-.7 .4,-.15 .8,.2",
    ),
];

/// How far joined writing leans, sideways for each unit up.
const LEAN: f32 = 0.2;
/// Curves are turned into points this far apart.
const FINE: f32 = 0.04;

#[derive(Clone, Copy, Debug)]
struct Knot {
    at: Vec2,
    sharp: bool,
}

/// A word to write.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    /// The lines the pen follows, in order.
    pub strokes: Vec<Vec<Vec2>>,
    pub dots: Vec<Vec2>,
    pub bars: Vec<(Vec2, Vec2)>,
    /// From 0 to here, side to side.
    pub width: f32,
}

fn knots(text: &str) -> Vec<Knot> {
    text.split_whitespace()
        .map(|word| {
            let plain = word.trim_end_matches('!');
            let (x, y) = plain.split_once(',').expect("a point is x,y");
            Knot {
                at: Vec2::new(x.parse().expect("x"), y.parse().expect("y")),
                sharp: word.ends_with('!'),
            }
        })
        .collect()
}

/// A smooth curve through the knots, turning sharply only at sharp ones.
fn curve(knots: &[Knot]) -> Vec<Vec2> {
    let mut out = Vec::new();
    let mut from = 0;
    for i in 1..knots.len() {
        if knots[i].sharp || i + 1 == knots.len() {
            smooth(&knots[from..=i], &mut out);
            from = i;
        }
    }
    out
}

fn smooth(part: &[Knot], out: &mut Vec<Vec2>) {
    let n = part.len();
    let p = |i: usize| part[i].at;
    // Which way the curve is heading at each knot.
    let mut dir: Vec<Vec2> = (0..n)
        .map(|i| {
            if i == 0 || i + 1 == n {
                return Vec2::ZERO;
            }
            let (a, b) = (p(i) - p(i - 1), p(i + 1) - p(i));
            let (la, lb) = (a.length().max(0.01), b.length().max(0.01));
            // A little over 1 makes a round curve through the points of a circle.
            (a / la * lb + b / lb * la).normalize_or_zero() * 1.15
        })
        .collect();
    let chord = |i: usize| (p(i + 1) - p(i)).normalize_or_zero();
    if n == 2 {
        dir = vec![chord(0); 2];
    } else {
        dir[0] = (chord(0) * 2.0 - dir[1]).clamp_length_max(1.15);
        dir[n - 1] = (chord(n - 2) * 2.0 - dir[n - 2]).clamp_length_max(1.15);
    }
    if out.is_empty() {
        out.push(p(0));
    }
    for i in 0..n - 1 {
        let len = p(i).distance(p(i + 1));
        let steps = (len / FINE).ceil().max(1.0) as usize;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(
                p(i) * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + dir[i] * len * (t3 - 2.0 * t2 + t)
                    + p(i + 1) * (3.0 * t2 - 2.0 * t3)
                    + dir[i + 1] * len * (t3 - t2),
            );
        }
    }
}

fn find(table: &'static [Glyph], c: char) -> Option<&'static Glyph> {
    table.iter().find(|g| g.c == c)
}

/// Put a word together.
pub fn layout(word: &str, style: Style) -> Shape {
    let mut shape = Shape::default();
    // The joined line being put together.
    let mut line: Vec<Knot> = Vec::new();
    let mut x = 0.0;
    for (i, c) in word.chars().enumerate() {
        let alone = find(ALONE, c);
        let joined = alone.is_none() && style.joined();
        let glyph = alone
            .or_else(|| find(if joined { CURSIVE } else { PRINT }, c))
            .unwrap_or_else(|| panic!("nobody has drawn the letter {c:?}"));
        let (way_in, rest) = glyph.strokes.split_once('>').unwrap_or(("", glyph.strokes));
        let strokes: Vec<Vec<Knot>> = rest
            .split('|')
            .map(knots)
            .filter(|s| !s.is_empty())
            .collect();

        // How wide it is. Tails may reach under the letters beside it.
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let points = strokes.iter().flatten().map(|k| k.at);
        let bars = glyph
            .bars
            .iter()
            .flat_map(|b| [Vec2::new(b[0], b[1]), Vec2::new(b[2], b[3])]);
        let dot = glyph.dot.map(|(x, y)| Vec2::new(x, y));
        // A joined letter's bar hangs over the letters beside it too.
        let bars = bars.filter(|_| !joined);
        for p in points.chain(bars).chain(dot).filter(|p| p.y > -0.1) {
            lo = lo.min(p.x);
            hi = hi.max(p.x);
        }
        let gap = match (i > 0, joined) {
            (false, true) => 0.45,
            (false, false) => 0.0,
            // Room for the way in, after a capital.
            (true, true) if line.is_empty() => 0.55,
            (true, true) => 0.14,
            (true, false) => 0.38,
        };
        let shift = Vec2::new(x + gap - lo, 0.0);
        x = shift.x + hi;
        let moved = |k: Knot| Knot {
            at: k.at + shift,
            ..k
        };

        if joined {
            // In from the baseline, or from the end of the letter before.
            let high = line.last().is_some_and(|k| k.at.y > 0.5);
            if line.is_empty() {
                line.push(moved(Knot {
                    at: Vec2::new(lo - 0.42, 0.0),
                    sharp: false,
                }));
            }
            if !high {
                line.extend(knots(way_in).into_iter().map(moved));
            }
            line.extend(strokes.into_iter().flatten().map(moved));
        } else {
            if !line.is_empty() {
                shape.strokes.push(curve(&line));
                line.clear();
            }
            for s in strokes {
                let s: Vec<Knot> = s.into_iter().map(moved).collect();
                shape.strokes.push(curve(&s));
            }
        }
        shape.dots.extend(dot.map(|p| p + shift));
        for b in glyph.bars {
            let end = |x, y| Vec2::new(x, y) + shift;
            shape.bars.push((end(b[0], b[1]), end(b[2], b[3])));
        }
    }
    if !line.is_empty() {
        shape.strokes.push(curve(&line));
    }
    if style.joined() {
        let lean = |p: &mut Vec2| p.x += p.y * LEAN;
        shape.strokes.iter_mut().flatten().for_each(lean);
        shape.dots.iter_mut().for_each(lean);
        for (a, b) in &mut shape.bars {
            lean(a);
            lean(b);
        }
    }
    // Start at 0, whatever leans or hangs over.
    let all = || shape.points();
    let lo = all().map(|p| p.x).fold(f32::MAX, f32::min);
    let hi = all().map(|p| p.x).fold(f32::MIN, f32::max);
    shape.width = hi - lo;
    shape.change(|p| p - Vec2::X * lo)
}

impl Shape {
    pub fn points(&self) -> impl Iterator<Item = Vec2> + '_ {
        let bars = self.bars.iter().flat_map(|&(a, b)| [a, b]);
        self.strokes
            .iter()
            .flatten()
            .copied()
            .chain(self.dots.iter().copied())
            .chain(bars)
    }

    /// The same word with every point changed.
    pub fn change(&self, f: impl Fn(Vec2) -> Vec2) -> Shape {
        Shape {
            strokes: self
                .strokes
                .iter()
                .map(|s| s.iter().map(|&p| f(p)).collect())
                .collect(),
            dots: self.dots.iter().map(|&p| f(p)).collect(),
            bars: self.bars.iter().map(|&(a, b)| (f(a), f(b))).collect(),
            width: self.width,
        }
    }

    pub fn placed(&self, origin: Vec2, unit: f32) -> Shape {
        self.change(|p| origin + p * unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_words_are_one_line() {
        for word in ["cat", "fish", "moon", "abcdefghijklmnopqrstuvwxyz"] {
            assert_eq!(layout(word, Style::Cursive).strokes.len(), 1, "{word}");
        }
        assert_eq!(layout("cat", Style::Print).strokes.len(), 3);
        // A capital stands by itself.
        assert_eq!(layout("The", Style::Cursive).strokes.len(), 2);
    }

    #[test]
    fn a_thin_first_letter_keeps_its_distance() {
        let is = layout("is", Style::Print);
        let gap = is.strokes[1].iter().map(|p| p.x).fold(f32::MAX, f32::min) - is.strokes[0][0].x;
        assert!(gap > 0.3, "{gap}");
    }

    #[test]
    fn letters_stay_between_the_lines() {
        for c in 'a'..='z' {
            for style in Style::ALL {
                for p in layout(&c.to_string(), style).points() {
                    assert!((-1.15..=2.15).contains(&p.y), "{c} {style:?} {p}");
                    assert!(p.x >= 0.0);
                }
            }
        }
    }
}
