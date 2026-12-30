//! Number rules and sentences (in words and pictures), with no Bevy: which numbers a door lets
//! through, and the little sums shown when a piece's number changes.
//!
//! Text uses plain ASCII ("x", "-") because the built-in font has nothing else.

use crate::piece::shape::Shape;
use crate::say::{Glyph, Pic, Say, wants};
use kit::rng::XorShift;

/// Who a number door lets through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorRule {
    /// Exactly this number.
    Equal(u32),
    /// Any multiple of this number: "the 2s club" is 2, 4, 6, 8...
    Club(u32),
    /// Exactly this rectangle: 12 as 3 x 4, not 2 x 6.
    Array { cols: u32, rows: u32 },
    /// The Square Club: any number shaped as a square (4 as 2 x 2).
    Square,
}

/// The side of the square `n` makes, if it makes one: 16 is 4 x 4.
pub fn square_root(n: u32) -> Option<u32> {
    let r = (n as f64).sqrt().round() as u32;
    (r * r == n).then_some(r)
}

impl DoorRule {
    /// Read a door's `Rule`, `Number` and `Cols` fields from the level file.
    /// An array door is `Number` blocks, `Cols` wide.
    pub fn parse(rule: &str, n: u32, cols: u32) -> Self {
        let n = n.max(1);
        match rule.to_ascii_lowercase().as_str() {
            "club" => DoorRule::Club(n),
            "square" => DoorRule::Square,
            "array" if cols > 0 && n.is_multiple_of(cols) => DoorRule::Array {
                cols,
                rows: n / cols,
            },
            _ => DoorRule::Equal(n),
        }
    }

    /// The number on the door, which sets its colour (0 for the Square
    /// Club, which is for many numbers).
    pub fn number(self) -> u32 {
        match self {
            DoorRule::Equal(n) | DoorRule::Club(n) => n,
            DoorRule::Array { cols, rows } => cols * rows,
            DoorRule::Square => 0,
        }
    }

    /// Whether a piece of this shape may come in.
    pub fn admits(self, shape: Shape) -> bool {
        let value = shape.value();
        match self {
            DoorRule::Equal(n) => value == n,
            DoorRule::Club(n) => value > 0 && value.is_multiple_of(n),
            DoorRule::Array { cols, rows } => shape == Shape::new(cols, rows),
            DoorRule::Square => value > 0 && shape.cols == shape.rows,
        }
    }

    /// The sign over the door.
    pub fn label(self) -> String {
        match self {
            DoorRule::Equal(n) => format!("= {n}"),
            // Its times table, for children who can't read "club" yet.
            DoorRule::Club(n) => format!("{n} {} {}...", n * 2, n * 3),
            DoorRule::Array { cols, rows } => format!("{cols} x {rows}"),
            DoorRule::Square => "4 9 16...".into(),
        }
    }

    /// Why a piece of this shape can't come in, for a young child.
    pub fn refusal(self, shape: Shape) -> Say {
        let value = shape.value();
        let me = Glyph::shaped(value, shape.cols, shape.rows);
        match self {
            DoorRule::Array { cols, rows } if value == cols * rows => Say::new(
                vec![
                    Glyph::shaped(value, cols, rows),
                    me,
                    Glyph::Not,
                    Glyph::Then,
                    Glyph::icon(Pic::Shape),
                ],
                format!("This door wants {value} as {cols} x {rows}. Try SHAPE!"),
            ),
            DoorRule::Array { cols, rows } => {
                let n = cols * rows;
                wants(
                    Glyph::shaped(n, cols, rows),
                    n,
                    value,
                    if value > n {
                        format!(
                            "This door is for {n}, as {cols} x {rows}. You are {value}: that's {} too many!",
                            value - n
                        )
                    } else {
                        format!(
                            "This door is for {n}, as {cols} x {rows}. You are {value}: you need {} more!",
                            n - value
                        )
                    },
                )
            }
            DoorRule::Square => match square_root(value) {
                Some(r) => Say::new(
                    vec![
                        me,
                        Glyph::Not,
                        Glyph::Then,
                        Glyph::icon(Pic::Shape),
                        Glyph::shaped(value, r, r),
                    ],
                    format!("{value} can make a square! Try SHAPE: {r} x {r}."),
                ),
                None => Say::new(
                    vec![
                        Glyph::shaped(4, 2, 2),
                        Glyph::shaped(9, 3, 3),
                        Glyph::shaped(16, 4, 4),
                        me,
                        Glyph::Not,
                    ],
                    format!("Only squares get in: 1, 4, 9, 16, 25... You are {value}!"),
                ),
            },
            DoorRule::Equal(n) if value > n => wants(
                Glyph::tagged(Pic::Door, n),
                n,
                value,
                format!(
                    "This door is for {n}. You are {value}: that's {} too many! Try SPLIT.",
                    value - n
                ),
            ),
            DoorRule::Equal(n) => wants(
                Glyph::tagged(Pic::Door, n),
                n,
                value,
                format!(
                    "This door is for {n}. You are {value}: you need {} more!",
                    n - value
                ),
            ),
            DoorRule::Club(n) => {
                let members: Vec<String> = (1..=5).map(|i| (n * i).to_string()).collect();
                let mut glyphs = vec![Glyph::tagged(Pic::Club, n)];
                glyphs.extend((1..=4).map(|i| Glyph::Num(n * i)));
                glyphs.extend([Glyph::piece(value), Glyph::Not]);
                Say::new(
                    glyphs,
                    format!(
                        "Only the {n}s club: {}... You are {value}!",
                        members.join(", ")
                    ),
                )
            }
        }
    }
}

/// Why a flag that wants exactly `goal` won't finish the level for `value`.
pub fn goal_refusal(goal: u32, value: u32) -> Say {
    let caption = if value > goal {
        format!(
            "This flag wants {goal}. You are {value}: that's {} too many! Try SPLIT.",
            value - goal
        )
    } else {
        format!(
            "This flag wants {goal}. You are {value}: find {} more!",
            goal - value
        )
    };
    wants(Glyph::tagged(Pic::Flag, goal), goal, value, caption)
}

/// Why a staircase step won't take `value`: it needs exactly `step`.
pub fn step_refusal(step: u32, value: u32) -> Say {
    let caption = if value > step {
        format!(
            "This step needs {step}. You are {value}: that's {} too many! Try SPLIT.",
            value - step
        )
    } else {
        format!(
            "This step needs {step}. You are {value}: find {} more!",
            step - value
        )
    };
    wants(Glyph::tagged(Pic::Step, step), step, value, caption)
}

/// How many blocks in a staircase of `k` steps: 1 + 2 + ... + k, the
/// `k`th triangle number.
pub fn triangle(k: u32) -> u32 {
    k * (k + 1) / 2
}

/// The steps of a staircase as a sum, without the answer: "1 + 2 + 3".
pub fn staircase_terms(k: u32) -> String {
    let terms: Vec<String> = (1..=k).map(|i| i.to_string()).collect();
    terms.join(" + ")
}

/// Balance pans are level when every pan holds the same weight, and
/// something is on them.
pub fn balanced(loads: &[u32]) -> bool {
    loads
        .first()
        .is_some_and(|&w| w > 0 && loads.iter().all(|&l| l == w))
}

/// "4 + 3 = 7"
pub fn plus(a: u32, b: u32) -> String {
    format!("{a} + {b} = {}", a + b)
}

/// "7 - 2 = 5"
pub fn minus(a: u32, b: u32) -> String {
    format!("{a} - {b} = {}", a.saturating_sub(b))
}

/// A shape as a times table: "2 x 3 = 6" (columns by rows).
pub fn times(cols: u32, rows: u32) -> String {
    format!("{cols} x {rows} = {}", cols * rows)
}

/// A number split in two: "7 = 4 + 3".
/// Counting in `k`s up to the `taken`th: "3, 6, 9".
pub fn skip_count(k: u32, taken: u32) -> String {
    (1..=taken)
        .map(|i| (k * i).to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn split(keep: u32, off: u32) -> String {
    format!("{} = {keep} + {off}", keep + off)
}

/// A number split into equal parts: "8 = 2 + 2 + 2 + 2".
pub fn parts(part: u32, count: u32) -> String {
    let terms = vec![part.to_string(); count as usize];
    format!("{} = {}", part * count, terms.join(" + "))
}

/// Why an exact racer starts again: it got to double the goal or more.
pub fn race_too_big(value: u32, goal: u32) -> Say {
    let what = if value == goal * 2 {
        "double"
    } else {
        "more than double"
    };
    Say::new(
        vec![
            Glyph::piece(value),
            Glyph::Op('>'),
            Glyph::Num(goal),
            Glyph::Op('x'),
            Glyph::Num(2),
            Glyph::Then,
            Glyph::piece(1),
        ],
        format!("{value} is {what} {goal}! Too big. Start again from 1."),
    )
}

/// The biggest number a racer can be: past this there are too many blocks
/// to fit on a lane.
pub const RACE_MAX: u32 = 100;

/// What a race gate does to the number that runs through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaceOp {
    Add(u32),
    Sub(u32),
    Mul(u32),
}

impl RaceOp {
    /// The gate's sign: "+4", "-3", "x2".
    pub fn label(self) -> String {
        match self {
            Self::Add(n) => format!("+{n}"),
            Self::Sub(n) => format!("-{n}"),
            Self::Mul(n) => format!("x{n}"),
        }
    }

    /// The number on the gate, which sets its colour.
    pub fn number(self) -> u32 {
        match self {
            Self::Add(n) | Self::Sub(n) | Self::Mul(n) => n,
        }
    }

    /// Run `value` through the gate: the new value and the sum to show, or
    /// why it can't be done.
    pub fn apply(self, value: u32) -> Result<(u32, String), Say> {
        let (new, sum) = match self {
            Self::Add(n) => (value + n, plus(value, n)),
            Self::Sub(n) if n >= value => {
                return Err(Say::new(
                    vec![
                        Glyph::Num(value),
                        Glyph::Op('-'),
                        Glyph::Num(n),
                        Glyph::Not,
                        Glyph::Then,
                        Glyph::piece(value),
                    ],
                    if n == value {
                        format!("{value} - {n} = 0. You can't be nothing! You stay {value}.")
                    } else {
                        format!("You can't take {n} away from {value}! You stay {value}.")
                    },
                ));
            }
            Self::Sub(n) => (value - n, minus(value, n)),
            Self::Mul(n) => (value * n, format!("{value} x {n} = {}", value * n)),
        };
        if new > RACE_MAX {
            // The sum without its answer: "50 x 3".
            let question = sum.split(" = ").next().unwrap_or_default();
            let (op, n) = match self {
                Self::Add(n) => ('+', n),
                Self::Sub(n) => ('-', n),
                Self::Mul(n) => ('x', n),
            };
            return Err(Say::new(
                vec![
                    Glyph::Num(value),
                    Glyph::Op(op),
                    Glyph::Num(n),
                    Glyph::Op('>'),
                    Glyph::Num(RACE_MAX),
                    Glyph::Not,
                ],
                format!("{question} is too big! {RACE_MAX} is the most. You stay {value}."),
            ));
        }
        Ok((new, sum))
    }
}

/// The next pair of race gates for a racer worth `value`, low lane first.
///
/// A race to be big (`goal` is `None`) gets two different gates that both
/// work for `value`. In an exact race, below the goal both gates make you
/// bigger (kids pick the bigger one): one never takes you past the goal,
/// and the other adds more, sometimes too much. Past the goal, one gate
/// takes you back down towards it.
pub fn race_gates(rng: &mut XorShift, value: u32, goal: Option<u32>) -> [RaceOp; 2] {
    let pair = match goal {
        Some(goal) if value < goal => {
            let step = rng.range(1, (goal - value).min(3));
            let room = RACE_MAX - value;
            // A times gate, when one lands short of double the goal (which
            // would start you again from 1).
            let times: Vec<u32> = [2, 3, 5]
                .into_iter()
                .filter(|k| value * k <= RACE_MAX && value * k < goal * 2)
                .collect();
            let bigger = if value > step && !times.is_empty() && rng.range(0, 1) == 0 {
                RaceOp::Mul(times[rng.range(0, times.len() as u32 - 1) as usize])
            } else {
                RaceOp::Add(rng.range(step + 1, step + 4).min(room).max(step + 1))
            };
            [RaceOp::Add(step), bigger]
        }
        Some(goal) if value > goal => [
            RaceOp::Sub(rng.range(1, (value - goal).min(3))),
            RaceOp::Add(rng.range(1, 3).min(RACE_MAX - value).max(1)),
        ],
        _ => {
            let first = any_gate(rng, value);
            let mut second = any_gate(rng, value);
            for _ in 0..20 {
                if second != first {
                    break;
                }
                second = any_gate(rng, value);
            }
            [first, second]
        }
    };
    if rng.range(0, 1) == 0 {
        pair
    } else {
        [pair[1], pair[0]]
    }
}

/// A random gate that works for `value`: mostly adding, sometimes taking
/// away, and sometimes times 2, 3 or 5 while that stays in range, or times
/// 10 while you are 5 or less.
fn any_gate(rng: &mut XorShift, value: u32) -> RaceOp {
    for _ in 0..20 {
        let op = match rng.range(0, 11) {
            0..=4 => RaceOp::Add(rng.range(1, 9)),
            5..=6 => RaceOp::Sub(rng.range(1, 5)),
            7..=8 => RaceOp::Mul(2),
            9 => RaceOp::Mul(3),
            10 => RaceOp::Mul(5),
            _ if value <= 5 => RaceOp::Mul(10),
            _ => RaceOp::Mul(2),
        };
        if op.apply(value).is_ok() {
            return op;
        }
    }
    // Near the top there's little room left: take one away.
    RaceOp::Sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn race_too_big_explains() {
        assert_eq!(
            race_too_big(20, 10).caption,
            "20 is double 10! Too big. Start again from 1."
        );
        assert!(race_too_big(23, 10).caption.contains("more than double"));
    }

    #[test]
    fn race_gates_apply() {
        assert_eq!(RaceOp::Mul(2).label(), "x2");

        assert_eq!(RaceOp::Add(4).apply(3), Ok((7, "3 + 4 = 7".into())));
        assert_eq!(RaceOp::Sub(2).apply(7), Ok((5, "7 - 2 = 5".into())));
        assert_eq!(RaceOp::Mul(2).apply(4), Ok((8, "4 x 2 = 8".into())));
        // Never down to nothing, never over the top.
        assert!(
            RaceOp::Sub(5)
                .apply(3)
                .unwrap_err()
                .caption
                .contains("take 5 away from 3")
        );
        assert!(
            RaceOp::Sub(3)
                .apply(3)
                .unwrap_err()
                .caption
                .contains("nothing")
        );
        let big = RaceOp::Mul(3).apply(50).unwrap_err();
        assert_eq!(big.glyphs[4], Glyph::Num(RACE_MAX));
        let big = big.caption;
        assert!(big.starts_with("50 x 3 is too big"), "{big}");
        assert_eq!(RaceOp::Add(50).apply(50).map(|r| r.0), Ok(100));
        assert_eq!(RaceOp::Mul(10).apply(4).map(|r| r.0), Ok(40));
        assert!(RaceOp::Mul(5).apply(30).is_err());
    }

    #[test]
    fn big_races_sometimes_times_big() {
        let mut seen = std::collections::HashSet::new();
        for seed in 1..400 {
            let mut rng = XorShift::new(seed);
            for g in race_gates(&mut rng, 3, None) {
                if let RaceOp::Mul(k) = g {
                    seen.insert(k);
                }
            }
        }
        for k in [2, 3, 5, 10] {
            assert!(seen.contains(&k), "never saw x{k}: {seen:?}");
        }
    }

    #[test]
    fn exact_races_always_offer_a_step_nearer() {
        for seed in 1..200 {
            let mut rng = XorShift::new(seed);
            for (value, goal) in [(1, 10), (9, 10), (14, 10), (11, 10), (2, 20), (19, 20)] {
                let gates = race_gates(&mut rng, value, Some(goal));
                let results: Vec<u32> = gates
                    .iter()
                    .map(|g| g.apply(value).expect("race gates always work").0)
                    .collect();
                // One gate gets nearer without passing the goal.
                let (lo, hi) = (value.min(goal), value.max(goal));
                assert!(
                    results
                        .iter()
                        .any(|&v| v != value && (lo..=hi).contains(&v)),
                    "{value} -> {goal}: {gates:?}"
                );
                // Below the goal, both make you bigger, and one makes you
                // bigger still, but never to double the goal.
                if value < goal {
                    assert!(results.iter().all(|&v| v > value), "{value}: {gates:?}");
                    assert!(
                        gates
                            .iter()
                            .zip(&results)
                            .all(|(g, &v)| !matches!(g, RaceOp::Mul(_)) || v < goal * 2),
                        "{value}: {gates:?}"
                    );
                    assert_ne!(results[0], results[1], "{value}: {gates:?}");
                }
            }
        }
    }

    #[test]
    fn big_races_offer_two_gates_that_work() {
        for seed in 1..200 {
            let mut rng = XorShift::new(seed);
            for value in [1, 2, 7, 40, 60, 99, 100] {
                let [a, b] = race_gates(&mut rng, value, None);
                assert!(
                    a.apply(value).is_ok() && b.apply(value).is_ok(),
                    "{value}: {a:?} {b:?}"
                );
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn equal_doors_take_one_number() {
        let d = DoorRule::Equal(7);
        assert!(d.admits(tall(7)));
        assert!(!d.admits(tall(6)) && !d.admits(tall(8)) && !d.admits(tall(14)));
        assert!(d.refusal(tall(9)).caption.contains("2 too many"));
        assert!(d.refusal(tall(4)).caption.contains("3 more"));
    }

    fn tall(n: u32) -> Shape {
        Shape::new(1, n)
    }

    #[test]
    fn array_doors_want_one_rectangle() {
        let d = DoorRule::Array { cols: 3, rows: 4 };
        assert!(d.admits(Shape::new(3, 4)));
        assert!(!d.admits(Shape::new(4, 3)) && !d.admits(Shape::new(2, 6)));
        assert!(!d.admits(Shape::new(3, 5)));
        assert_eq!(d.label(), "3 x 4");
        assert_eq!(d.number(), 12);
        let wrong_shape = d.refusal(Shape::new(2, 6));
        assert!(
            wrong_shape.caption.contains("12 as 3 x 4"),
            "{}",
            wrong_shape.caption
        );
        assert_eq!(wrong_shape.glyphs.last(), Some(&Glyph::icon(Pic::Shape)));
        assert!(d.refusal(Shape::new(2, 7)).caption.contains("2 too many"));
        assert!(d.refusal(Shape::new(2, 5)).caption.contains("2 more"));
    }

    #[test]
    fn square_club_wants_squares() {
        let d = DoorRule::Square;
        assert!(d.admits(Shape::new(1, 1)) && d.admits(Shape::new(4, 4)));
        assert!(!d.admits(Shape::new(2, 8)) && !d.admits(Shape::new(3, 4)));
        assert!(
            d.refusal(Shape::new(2, 8))
                .caption
                .contains("Try SHAPE: 4 x 4")
        );
        assert!(d.refusal(Shape::new(3, 4)).caption.contains("Only squares"));
        assert_eq!(square_root(25), Some(5));
        assert_eq!(square_root(24), None);
        assert_eq!(square_root(1), Some(1));
    }

    #[test]
    fn clubs_take_multiples() {
        let twos = DoorRule::Club(2);
        assert!(twos.admits(tall(2)) && twos.admits(tall(6)) && twos.admits(Shape::new(3, 4)));
        assert!(!twos.admits(tall(1)) && !twos.admits(tall(7)));
        assert!(!twos.admits(tall(0)));
        assert!(DoorRule::Club(3).admits(tall(9)));
        assert_eq!(twos.label(), "2 4 6...");
        assert!(twos.refusal(tall(7)).caption.contains("2, 4, 6, 8, 10"));
        assert_eq!(twos.refusal(tall(7)).glyphs.last(), Some(&Glyph::Not));
    }

    #[test]
    fn parsing_door_fields() {
        assert_eq!(DoorRule::parse("Club", 3, 0), DoorRule::Club(3));
        assert_eq!(DoorRule::parse("Equal", 5, 0), DoorRule::Equal(5));
        assert_eq!(DoorRule::parse("", 0, 0), DoorRule::Equal(1));
        assert_eq!(DoorRule::parse("Square", 0, 0), DoorRule::Square);
        assert_eq!(
            DoorRule::parse("Array", 12, 3),
            DoorRule::Array { cols: 3, rows: 4 }
        );
        // An array that can't be made is an = door.
        assert_eq!(DoorRule::parse("Array", 12, 5), DoorRule::Equal(12));
    }

    #[test]
    fn goal_flags_explain() {
        assert!(goal_refusal(5, 7).caption.contains("2 too many"));
        assert!(goal_refusal(10, 6).caption.contains("find 4 more"));
        assert_eq!(goal_refusal(10, 6).glyphs[0], Glyph::tagged(Pic::Flag, 10));
        assert_eq!(goal_refusal(5, 7).glyphs[3], Glyph::icon(Pic::Split));
    }

    #[test]
    fn staircases_add_up() {
        assert_eq!(staircase_terms(1), "1");
        assert_eq!(staircase_terms(3), "1 + 2 + 3");
        assert_eq!(triangle(6), 21);
        assert_eq!(triangle(10), 55);
        assert!(step_refusal(4, 3).caption.contains("find 1 more"));
        assert!(step_refusal(4, 6).caption.contains("2 too many"));
    }

    #[test]
    fn balance_needs_equal_weights() {
        assert!(balanced(&[3, 3]));
        assert!(balanced(&[4, 4, 4]));
        assert!(!balanced(&[3, 4]));
        assert!(!balanced(&[0, 0]));
        assert!(!balanced(&[]));
    }

    #[test]
    fn sums_read_right() {
        assert_eq!(plus(4, 3), "4 + 3 = 7");
        assert_eq!(minus(7, 2), "7 - 2 = 5");
        assert_eq!(times(2, 3), "2 x 3 = 6");
        assert_eq!(split(4, 3), "7 = 4 + 3");
        assert_eq!(parts(2, 4), "8 = 2 + 2 + 2 + 2");
        assert_eq!(skip_count(3, 3), "3, 6, 9");
        assert_eq!(skip_count(5, 1), "5");
    }
}
