//! Pure shape logic: which rectangles a number can make, and how shapes change
//! when a piece grows, shrinks, splits or merges. No Bevy types here so it is
//! easy to unit-test.

/// A rectangle of unit blocks: `cols` wide, `rows` tall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shape {
    pub cols: u32,
    pub rows: u32,
}

impl Shape {
    pub const fn new(cols: u32, rows: u32) -> Self {
        Self { cols, rows }
    }

    pub const fn value(self) -> u32 {
        self.cols * self.rows
    }
}

/// Every rectangle that `n` blocks can form, from the tallest (1 × n) to the
/// flattest (n × 1). This is also the order that reshaping cycles through.
pub fn shapes_for(n: u32) -> Vec<Shape> {
    if n == 0 {
        return Vec::new();
    }
    (1..=n)
        .filter(|c| n.is_multiple_of(*c))
        .map(|c| Shape::new(c, n / c))
        .collect()
}

/// The resting shape for a number: the most square shape, preferring tall
/// over wide (4 → 2×2, 6 → 2×3, 8 → 2×4, 10 → 2×5, primes → 1×p).
pub fn default_shape(n: u32) -> Shape {
    let mut best = Shape::new(1, n);
    for s in shapes_for(n) {
        if s.cols <= s.rows && s.cols > best.cols {
            best = s;
        }
    }
    best
}

/// The next shape in the reshape cycle after `current`, wrapping round.
/// Returns `None` if the number has only one shape (1).
pub fn next_shape(current: Shape) -> Option<Shape> {
    let all = shapes_for(current.value());
    if all.len() < 2 {
        return None;
    }
    let i = all.iter().position(|s| *s == current).unwrap_or(0);
    Some(all[(i + 1) % all.len()])
}

/// Candidate shapes for a piece whose value changed from `old` to `new_value`,
/// best first. Callers pick the first one that fits in the world.
///
/// Preference: a piece still in its default shape moves to the new default
/// shape (so 1 → 2 → 3 stand tall). Otherwise keep the same height, then the
/// same width, then the default shape, then the closest proportions.
pub fn resize_candidates(old: Shape, new_value: u32) -> Vec<Shape> {
    let mut all = shapes_for(new_value);
    let old_ratio = old.cols as f32 / old.rows as f32;
    all.sort_by(|a, b| {
        let ra = (a.cols as f32 / a.rows as f32 / old_ratio).ln().abs();
        let rb = (b.cols as f32 / b.rows as f32 / old_ratio).ln().abs();
        ra.total_cmp(&rb)
    });
    let mut out = Vec::new();
    let push = |s: Shape, out: &mut Vec<Shape>| {
        if s.value() == new_value && !out.contains(&s) {
            out.push(s);
        }
    };
    if old == default_shape(old.value()) {
        push(default_shape(new_value), &mut out);
    }
    if new_value.is_multiple_of(old.rows) {
        push(Shape::new(new_value / old.rows, old.rows), &mut out);
    }
    if new_value.is_multiple_of(old.cols) {
        push(Shape::new(old.cols, new_value / old.cols), &mut out);
    }
    push(default_shape(new_value), &mut out);
    for s in all {
        push(s, &mut out);
    }
    out
}

/// Candidate shapes for a fresh piece of value `n` (after a split or merge),
/// best first: the default shape, then the others from most to least square.
pub fn fresh_candidates(n: u32) -> Vec<Shape> {
    resize_candidates(default_shape(n), n)
}

/// The shape needed to ride a k-ray: k blocks across the ray, one on each
/// strand. A vertical ray takes k columns, a horizontal one k rows. `None` if `value` isn't a multiple of k.
pub fn ray_shape(k: u32, vertical: bool, value: u32) -> Option<Shape> {
    if k == 0 || !value.is_multiple_of(k) {
        return None;
    }
    Some(if vertical {
        Shape::new(k, value / k)
    } else {
        Shape::new(value / k, k)
    })
}

/// The shape for racing: low and long like a car, as square as it can be
/// while no taller than `max_rows` and no taller than it is wide
/// (12 → 4×3, 7 → 7×1, 100 with 5 rows → 20×5).
pub fn race_shape(value: u32, max_rows: u32) -> Shape {
    shapes_for(value)
        .into_iter()
        .filter(|s| s.rows <= max_rows.max(1) && s.rows <= s.cols)
        .max_by_key(|s| s.rows)
        .unwrap_or(Shape::new(value, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn race_shapes_are_low_and_long() {
        assert_eq!(race_shape(12, 5), Shape::new(4, 3));
        assert_eq!(race_shape(7, 5), Shape::new(7, 1));
        assert_eq!(race_shape(9, 5), Shape::new(3, 3));
        assert_eq!(race_shape(100, 5), Shape::new(20, 5));
        assert_eq!(race_shape(36, 4), Shape::new(9, 4));
        assert_eq!(race_shape(1, 5), Shape::new(1, 1));
    }

    #[test]
    fn shapes_of_six() {
        let s = shapes_for(6);
        assert_eq!(
            s,
            vec![
                Shape::new(1, 6),
                Shape::new(2, 3),
                Shape::new(3, 2),
                Shape::new(6, 1)
            ]
        );
    }

    #[test]
    fn primes_have_two_shapes() {
        assert_eq!(shapes_for(7), vec![Shape::new(1, 7), Shape::new(7, 1)]);
        assert_eq!(shapes_for(1), vec![Shape::new(1, 1)]);
        assert!(shapes_for(0).is_empty());
    }

    #[test]
    fn defaults() {
        assert_eq!(default_shape(1), Shape::new(1, 1));
        assert_eq!(default_shape(2), Shape::new(1, 2));
        assert_eq!(default_shape(4), Shape::new(2, 2));
        assert_eq!(default_shape(6), Shape::new(2, 3));
        assert_eq!(default_shape(9), Shape::new(3, 3));
        assert_eq!(default_shape(10), Shape::new(2, 5));
        assert_eq!(default_shape(7), Shape::new(1, 7));
    }

    #[test]
    fn reshape_cycles_and_wraps() {
        let mut s = Shape::new(1, 6);
        let mut seen = vec![s];
        for _ in 0..4 {
            s = next_shape(s).unwrap();
            seen.push(s);
        }
        assert_eq!(seen.first(), seen.last());
        assert_eq!(seen.len(), 5);
        assert_eq!(next_shape(Shape::new(1, 1)), None);
    }

    #[test]
    fn growing_keeps_height_when_possible() {
        // Default shapes stay default: 1 → 2 stands tall, 2×2 + 2 → 2×3.
        assert_eq!(resize_candidates(Shape::new(1, 1), 2)[0], Shape::new(1, 2));
        assert_eq!(resize_candidates(Shape::new(2, 2), 6)[0], Shape::new(2, 3));
        // Reshaped pieces keep their height: flat 3×1 + 1 → 4×1.
        assert_eq!(resize_candidates(Shape::new(3, 1), 4)[0], Shape::new(4, 1));
        // Can't keep 4 rows with 6, so keep the width: 1×4 + 2 → 1×6.
        assert_eq!(resize_candidates(Shape::new(1, 4), 6)[0], Shape::new(1, 6));
    }

    #[test]
    fn candidates_cover_every_shape_once() {
        for n in 1..=24 {
            let c = resize_candidates(Shape::new(2, 3), n);
            let mut all = shapes_for(n);
            let mut c_sorted = c.clone();
            c_sorted.sort_by_key(|s| s.cols);
            all.sort_by_key(|s| s.cols);
            assert_eq!(c_sorted, all, "n = {n}");
        }
    }
}
