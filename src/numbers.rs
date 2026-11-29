//! Number rules and sentences, with no Bevy: which numbers a door lets
//! through, and the little sums shown when a piece's number changes.
//!
//! Text uses plain ASCII ("x", "-") because the built-in font has nothing else.

/// Who a number door lets through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorRule {
    /// Exactly this number.
    Equal(u32),
    /// Any multiple of this number: "the 2s club" is 2, 4, 6, 8...
    Club(u32),
}

impl DoorRule {
    /// Read a door's `Rule` and `Number` fields from the level file.
    pub fn parse(rule: &str, n: u32) -> Self {
        let n = n.max(1);
        match rule.to_ascii_lowercase().as_str() {
            "club" => DoorRule::Club(n),
            _ => DoorRule::Equal(n),
        }
    }

    pub fn number(self) -> u32 {
        match self {
            DoorRule::Equal(n) | DoorRule::Club(n) => n,
        }
    }

    pub fn admits(self, value: u32) -> bool {
        match self {
            DoorRule::Equal(n) => value == n,
            DoorRule::Club(n) => value > 0 && value.is_multiple_of(n),
        }
    }

    /// The sign over the door.
    pub fn label(self) -> String {
        match self {
            DoorRule::Equal(n) => format!("= {n}"),
            DoorRule::Club(n) => format!("{n}s club"),
        }
    }

    /// Why a piece worth `value` can't come in, for a young child.
    pub fn refusal(self, value: u32) -> String {
        match self {
            DoorRule::Equal(n) if value > n => format!(
                "This door is for {n}. You are {value}: that's {} too many! Try SPLIT.",
                value - n
            ),
            DoorRule::Equal(n) => format!(
                "This door is for {n}. You are {value}: you need {} more!",
                n - value
            ),
            DoorRule::Club(n) => {
                let members: Vec<String> = (1..=5).map(|i| (n * i).to_string()).collect();
                format!(
                    "Only the {n}s club: {}... You are {value}!",
                    members.join(", ")
                )
            }
        }
    }
}

/// Why a flag that wants exactly `goal` won't finish the level for `value`.
pub fn goal_refusal(goal: u32, value: u32) -> String {
    if value > goal {
        format!(
            "This flag wants {goal}. You are {value}: that's {} too many! Try SPLIT.",
            value - goal
        )
    } else {
        format!(
            "This flag wants {goal}. You are {value}: find {} more!",
            goal - value
        )
    }
}

/// Why a staircase step won't take `value`: it needs exactly `step`.
pub fn step_refusal(step: u32, value: u32) -> String {
    if value > step {
        format!(
            "This step needs {step}. You are {value}: that's {} too many! Try SPLIT.",
            value - step
        )
    } else {
        format!(
            "This step needs {step}. You are {value}: find {} more!",
            step - value
        )
    }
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
pub fn split(keep: u32, off: u32) -> String {
    format!("{} = {keep} + {off}", keep + off)
}

/// A number split into equal parts: "8 = 2 + 2 + 2 + 2".
pub fn parts(part: u32, count: u32) -> String {
    let terms = vec![part.to_string(); count as usize];
    format!("{} = {}", part * count, terms.join(" + "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_doors_take_one_number() {
        let d = DoorRule::Equal(7);
        assert!(d.admits(7));
        assert!(!d.admits(6) && !d.admits(8) && !d.admits(14));
        assert!(d.refusal(9).contains("2 too many"));
        assert!(d.refusal(4).contains("3 more"));
    }

    #[test]
    fn clubs_take_multiples() {
        let twos = DoorRule::Club(2);
        assert!(twos.admits(2) && twos.admits(6) && twos.admits(12));
        assert!(!twos.admits(1) && !twos.admits(7));
        assert!(!twos.admits(0));
        assert!(DoorRule::Club(3).admits(9));
        assert_eq!(twos.label(), "2s club");
        assert!(twos.refusal(7).contains("2, 4, 6, 8, 10"));
    }

    #[test]
    fn parsing_door_fields() {
        assert_eq!(DoorRule::parse("Club", 3), DoorRule::Club(3));
        assert_eq!(DoorRule::parse("Equal", 5), DoorRule::Equal(5));
        assert_eq!(DoorRule::parse("", 0), DoorRule::Equal(1));
    }

    #[test]
    fn goal_flags_explain() {
        assert!(goal_refusal(5, 7).contains("2 too many"));
        assert!(goal_refusal(10, 6).contains("find 4 more"));
    }

    #[test]
    fn staircases_add_up() {
        assert_eq!(staircase_terms(1), "1");
        assert_eq!(staircase_terms(3), "1 + 2 + 3");
        assert_eq!(triangle(6), 21);
        assert_eq!(triangle(10), 55);
        assert!(step_refusal(4, 3).contains("find 1 more"));
        assert!(step_refusal(4, 6).contains("2 too many"));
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
    }
}
