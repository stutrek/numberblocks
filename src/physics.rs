//! Pure tile-grid physics: boxes moving against a grid of tiles, one axis at
//! a time. No Bevy ECS here, only maths types, so it is easy to unit-test.
//!
//! World units are pixels with y pointing up. Tile (0, 0) is the bottom-left
//! tile of the level.

use bevy::math::Vec2;

/// Size of one tile, and of one unit block, in pixels.
pub const TILE: f32 = 32.0;
/// Tolerance so that touching edges don't count as overlapping.
const EPS: f32 = 0.01;
/// Longest distance moved in one collision step, to avoid tunnelling.
const MAX_STEP: f32 = TILE / 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Solid,
    Lava,
    Spikes,
    /// A platform you can jump up through and stand on.
    OneWay,
}

impl Tile {
    pub fn is_hazard(self) -> bool {
        matches!(self, Tile::Lava | Tile::Spikes)
    }
}

#[derive(Clone, Debug)]
pub struct TileGrid {
    pub width: i32,
    pub height: i32,
    tiles: Vec<Tile>,
}

impl TileGrid {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            tiles: vec![Tile::Empty; (width * height) as usize],
        }
    }

    /// Build a grid from rows of text, top row first. `#` solid, `L` lava,
    /// `^` spikes, `=` one-way platform, anything else empty. Used by tests.
    #[cfg(test)]
    pub fn from_ascii(rows: &[&str]) -> Self {
        let height = rows.len() as i32;
        let width = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
        let mut g = Self::new(width, height);
        for (r, line) in rows.iter().enumerate() {
            let y = height - 1 - r as i32;
            for (x, ch) in line.chars().enumerate() {
                let t = match ch {
                    '#' => Tile::Solid,
                    'L' => Tile::Lava,
                    '^' => Tile::Spikes,
                    '=' => Tile::OneWay,
                    _ => Tile::Empty,
                };
                g.set(x as i32, y, t);
            }
        }
        g
    }

    pub fn set(&mut self, x: i32, y: i32, t: Tile) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            self.tiles[(y * self.width + x) as usize] = t;
        }
    }

    /// The tile at (x, y). Outside the level the left and right edges are
    /// solid walls, and above and below are open.
    pub fn get(&self, x: i32, y: i32) -> Tile {
        if x < 0 || x >= self.width {
            return Tile::Solid;
        }
        if y < 0 || y >= self.height {
            return Tile::Empty;
        }
        self.tiles[(y * self.width + x) as usize]
    }

    pub fn tile_rect(x: i32, y: i32) -> Aabb {
        let min = Vec2::new(x as f32, y as f32) * TILE;
        Aabb {
            min,
            max: min + Vec2::splat(TILE),
        }
    }

    /// Whether `rect` overlaps lava or spikes.
    pub fn any_hazard(&self, rect: Aabb) -> bool {
        self.tiles_in(rect).any(|(_, _, t)| t.is_hazard())
    }

    /// Every tile that `rect` overlaps (not just touches).
    pub fn tiles_in(&self, rect: Aabb) -> impl Iterator<Item = (i32, i32, Tile)> + '_ {
        let x0 = ((rect.min.x + EPS) / TILE).floor() as i32;
        let x1 = ((rect.max.x - EPS) / TILE).floor() as i32;
        let y0 = ((rect.min.y + EPS) / TILE).floor() as i32;
        let y1 = ((rect.max.y - EPS) / TILE).floor() as i32;
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (x, y, self.get(x, y))))
    }

    pub fn size_px(&self) -> Vec2 {
        Vec2::new(self.width as f32, self.height as f32) * TILE
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec2,
    pub max: Vec2,
}

impl Aabb {
    pub fn new(pos: Vec2, size: Vec2) -> Self {
        Self {
            min: pos,
            max: pos + size,
        }
    }

    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    pub fn translated(&self, d: Vec2) -> Self {
        Self {
            min: self.min + d,
            max: self.max + d,
        }
    }

    pub fn shrunk(&self, by: f32) -> Self {
        Self {
            min: self.min + Vec2::splat(by),
            max: self.max - Vec2::splat(by),
        }
    }

    /// True if the boxes share some area (merely touching edges doesn't count).
    pub fn overlaps(&self, o: &Aabb) -> bool {
        self.min.x < o.max.x - EPS
            && self.max.x > o.min.x + EPS
            && self.min.y < o.max.y - EPS
            && self.max.y > o.min.y + EPS
    }

    /// True if the boxes overlap or are within `gap` of each other.
    pub fn near(&self, o: &Aabb, gap: f32) -> bool {
        self.min.x <= o.max.x + gap
            && self.max.x >= o.min.x - gap
            && self.min.y <= o.max.y + gap
            && self.max.y >= o.min.y - gap
    }

    pub fn overlaps_circle(&self, c: Vec2, r: f32) -> bool {
        let closest = c.clamp(self.min, self.max);
        closest.distance_squared(c) < r * r
    }
}

/// An extra solid that isn't part of the tile grid, such as a closed gate or
/// the top of another piece.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub rect: Aabb,
    pub one_way: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MoveResult {
    pub hit_x: bool,
    pub hit_up: bool,
    pub hit_down: bool,
}

/// True if `rect` doesn't overlap any wall, solid tile, or solid extra.
pub fn fits(grid: &TileGrid, rect: Aabb, extra: &[Solid]) -> bool {
    !grid.tiles_in(rect).any(|(_, _, t)| t == Tile::Solid)
        && !extra.iter().any(|s| !s.one_way && s.rect.overlaps(&rect))
}

/// Move `rect` by `delta`, x first then y, stopping at solids.
pub fn move_and_collide(
    grid: &TileGrid,
    rect: &mut Aabb,
    delta: Vec2,
    extra: &[Solid],
) -> MoveResult {
    let mut res = MoveResult::default();
    if move_axis(grid, rect, delta.x, true, extra) {
        res.hit_x = true;
    }
    if move_axis(grid, rect, delta.y, false, extra) {
        if delta.y > 0.0 {
            res.hit_up = true;
        } else {
            res.hit_down = true;
        }
    }
    res
}

/// Move along one axis. Returns true if something was hit.
fn move_axis(grid: &TileGrid, rect: &mut Aabb, delta: f32, is_x: bool, extra: &[Solid]) -> bool {
    let mut remaining = delta;
    while remaining.abs() > 0.0 {
        let step = remaining.clamp(-MAX_STEP, MAX_STEP);
        remaining -= step;
        let d = if is_x {
            Vec2::new(step, 0.0)
        } else {
            Vec2::new(0.0, step)
        };
        let start = *rect;
        let cand = rect.translated(d);
        // The nearest blocking edge in the direction of travel, if any.
        let mut stop: Option<f32> = None;
        let mut consider = |b: Aabb, one_way: bool| {
            if !b.overlaps(&cand) || b.overlaps(&start) {
                // Not in the way, or already stuck inside it: let us move out.
                return;
            }
            if one_way && (is_x || step > 0.0 || start.min.y < b.max.y - EPS) {
                return;
            }
            let edge = match (is_x, step > 0.0) {
                (true, true) => b.min.x - start.size().x,
                (true, false) => b.max.x,
                (false, true) => b.min.y - start.size().y,
                (false, false) => b.max.y,
            };
            stop = Some(match stop {
                None => edge,
                Some(s) if step > 0.0 => s.min(edge),
                Some(s) => s.max(edge),
            });
        };
        for (x, y, t) in grid.tiles_in(cand) {
            match t {
                Tile::Solid => consider(TileGrid::tile_rect(x, y), false),
                Tile::OneWay => consider(TileGrid::tile_rect(x, y), true),
                _ => {}
            }
        }
        for s in extra {
            consider(s.rect, s.one_way);
        }
        match stop {
            Some(edge) => {
                let size = start.size();
                if is_x {
                    rect.min.x = edge;
                    rect.max.x = edge + size.x;
                } else {
                    rect.min.y = edge;
                    rect.max.y = edge + size.y;
                }
                return true;
            }
            None => *rect = cand,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> TileGrid {
        TileGrid::from_ascii(&["..........", "......#...", "..=...#...", "##########"])
    }

    fn body(tx: f32, ty: f32, w: f32, h: f32) -> Aabb {
        Aabb::new(Vec2::new(tx, ty) * TILE, Vec2::new(w, h) * TILE)
    }

    #[test]
    fn lands_on_floor() {
        let g = grid();
        let mut r = body(1.0, 2.5, 1.0, 1.0);
        let res = move_and_collide(&g, &mut r, Vec2::new(0.0, -100.0), &[]);
        assert!(res.hit_down);
        assert_eq!(r.min.y, TILE);
    }

    #[test]
    fn stops_at_wall() {
        let g = grid();
        let mut r = body(4.0, 1.0, 1.0, 1.0);
        let res = move_and_collide(&g, &mut r, Vec2::new(100.0, 0.0), &[]);
        assert!(res.hit_x);
        assert_eq!(r.max.x, 6.0 * TILE);
    }

    #[test]
    fn no_snag_on_floor_seams() {
        let g = grid();
        let mut r = body(0.0, 1.0, 2.0, 1.0);
        let res = move_and_collide(&g, &mut r, Vec2::new(100.0, -1.0), &[]);
        assert!(!res.hit_x);
        assert!(res.hit_down);
        assert_eq!(r.min.x, 100.0);
    }

    #[test]
    fn one_way_platform() {
        let g = TileGrid::from_ascii(&["....", "..=.", "....", "####"]);
        // Jump up through it from below...
        let mut r = body(2.0, 1.0, 1.0, 1.0);
        let res = move_and_collide(&g, &mut r, Vec2::new(0.0, 60.0), &[]);
        assert!(!res.hit_up);
        // ...then land on it from above.
        let mut r = body(2.0, 3.2, 1.0, 1.0);
        let res = move_and_collide(&g, &mut r, Vec2::new(0.0, -50.0), &[]);
        assert!(res.hit_down);
        assert_eq!(r.min.y, 3.0 * TILE);
    }

    #[test]
    fn exact_width_tube() {
        // A one-wide shaft: a 1-wide body falls down it, a 2-wide body can't.
        let g = TileGrid::from_ascii(&["....", "##.#", "##.#", "####"]);
        let mut thin = body(2.0, 3.0, 1.0, 1.0);
        move_and_collide(&g, &mut thin, Vec2::new(0.0, -200.0), &[]);
        assert_eq!(thin.min.y, TILE);
        let mut wide = body(1.5, 3.0, 2.0, 1.0);
        let res = move_and_collide(&g, &mut wide, Vec2::new(0.0, -200.0), &[]);
        assert!(res.hit_down);
        assert_eq!(wide.min.y, 3.0 * TILE);
    }

    #[test]
    fn exact_height_door() {
        // A 1-tall gap in a wall: a flat body walks through, a tall one can't.
        let g = TileGrid::from_ascii(&["...#...", "...#...", ".......", "#######"]);
        assert!(fits(&g, body(3.0, 1.0, 1.0, 1.0), &[]));
        let mut flat = body(0.0, 1.0, 2.0, 1.0);
        let res = move_and_collide(&g, &mut flat, Vec2::new(5.0 * TILE, 0.0), &[]);
        assert!(!res.hit_x);
        let mut tall = body(0.0, 1.0, 1.0, 2.0);
        let res = move_and_collide(&g, &mut tall, Vec2::new(5.0 * TILE, 0.0), &[]);
        assert!(res.hit_x);
        assert_eq!(tall.max.x, 3.0 * TILE);
    }

    #[test]
    fn wide_body_bridges_a_pit() {
        let g = TileGrid::from_ascii(&["........", "##...###", "########"]);
        // 4-wide body over a 3-wide pit stays on top.
        let mut r = body(1.0, 2.0, 4.0, 1.0);
        let res = move_and_collide(&g, &mut r, Vec2::new(0.0, -10.0), &[]);
        assert!(res.hit_down);
        assert_eq!(r.min.y, 2.0 * TILE);
    }

    #[test]
    fn extra_solids_block_and_one_way_tops_carry() {
        let g = grid();
        let gate = Solid {
            rect: body(3.0, 1.0, 1.0, 2.0),
            one_way: false,
        };
        let mut r = body(1.0, 1.0, 1.0, 1.0);
        assert!(move_and_collide(&g, &mut r, Vec2::new(100.0, 0.0), &[gate]).hit_x);
        let top = Solid {
            rect: body(1.0, 1.0, 1.0, 1.0),
            one_way: true,
        };
        let mut r = body(1.0, 2.5, 1.0, 1.0);
        assert!(move_and_collide(&g, &mut r, Vec2::new(0.0, -50.0), &[top]).hit_down);
        assert_eq!(r.min.y, 2.0 * TILE);
    }

    #[test]
    fn edges_are_walls() {
        let g = grid();
        let mut r = body(0.5, 1.0, 1.0, 1.0);
        assert!(move_and_collide(&g, &mut r, Vec2::new(-100.0, 0.0), &[]).hit_x);
        assert_eq!(r.min.x, 0.0);
    }
}
