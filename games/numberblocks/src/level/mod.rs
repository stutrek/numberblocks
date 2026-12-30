//! Levels: loading the LDtk project into plain level data.

pub mod endless;
pub mod ldtk;
pub mod spawn;

use std::collections::HashMap;

use bevy::math::{IVec2, Vec2};
use serde_json::Value;

use crate::physics::{Aabb, TILE, Tile, TileGrid};

/// The LDtk project baked into the binary, so the web build needs no file
/// access. Native builds can reload from disk with F5 (see `load_project`).
pub const EMBEDDED_PROJECT: &str = include_str!("../../assets/levels/world.ldtk");
#[cfg(not(target_arch = "wasm32"))]
pub const PROJECT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/levels/world.ldtk");

/// What sort of level this is, which sets its look and some rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LevelKind {
    /// Walk, jump, reshape and split.
    #[default]
    Land,
    /// Ride numbered rays: a 3-ray carries multiples of 3.
    Rays,
    /// Space: become Rocket Ten and fly to numbered planets.
    Rocket,
    /// Run along two lanes through math gates ("+4", "x2").
    Race,
}

#[derive(Clone, Debug)]
pub struct LevelData {
    pub name: String,
    pub hint: String,
    pub kind: LevelKind,
    /// Which world it belongs to on the level menu (0 = Training Ground).
    pub world: u32,
    /// The number this level is aiming for, shown on the HUD (0 = none).
    pub goal: u32,
    /// The camera shows the whole level and doesn't scroll ("Camera": "Fixed").
    pub fixed_camera: bool,
    pub grid: TileGrid,
    pub entities: Vec<EntityData>,
}

/// An entity placed in the level, in y-up tile coordinates.
#[derive(Clone, Debug)]
pub struct EntityData {
    pub kind: String,
    /// Bottom-left tile.
    pub tile: IVec2,
    /// Size in tiles (at least 1×1).
    pub size: IVec2,
    pub fields: HashMap<String, Value>,
}

impl EntityData {
    pub fn rect(&self) -> Aabb {
        Aabb::new(self.tile.as_vec2() * TILE, self.size.as_vec2() * TILE)
    }

    pub fn int(&self, name: &str, default: i64) -> i64 {
        self.fields
            .get(name)
            .and_then(Value::as_i64)
            .unwrap_or(default)
    }

    pub fn float(&self, name: &str, default: f64) -> f64 {
        self.fields
            .get(name)
            .and_then(Value::as_f64)
            .unwrap_or(default)
    }

    /// A block's or a start's number ("Value", at least 1).
    pub fn value(&self) -> u32 {
        self.int("Value", 1).max(1) as u32
    }

    /// Which staircase round a block or scenery belongs to (0 = always there).
    pub fn round(&self) -> u32 {
        self.int("Round", 0).max(0) as u32
    }

    /// A block that doubles you instead of adding to you ("Op": "Double").
    pub fn is_doubler(&self) -> bool {
        self.string("Op").eq_ignore_ascii_case("double")
    }

    pub fn string(&self, name: &str) -> String {
        self.fields
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    }
}

impl LevelData {
    pub fn first(&self, kind: &str) -> Option<&EntityData> {
        self.entities.iter().find(|e| e.kind == kind)
    }

    pub fn size_px(&self) -> Vec2 {
        self.grid.size_px()
    }
}

/// Parse an LDtk project into levels, in project order.
pub fn parse_project(json: &str) -> Result<Vec<LevelData>, String> {
    let project: ldtk::Project = serde_json::from_str(json).map_err(|e| e.to_string())?;
    project.levels.iter().map(convert_level).collect()
}

/// Load the project: from disk on native builds when available (so edits in
/// LDtk show up without recompiling), otherwise the embedded copy.
pub fn load_project() -> Vec<LevelData> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(text) = std::fs::read_to_string(PROJECT_PATH) {
        match parse_project(&text) {
            Ok(levels) if !levels.is_empty() => return levels,
            Ok(_) => bevy::log::warn!("{PROJECT_PATH} has no levels; using embedded copy"),
            Err(e) => bevy::log::error!("{PROJECT_PATH}: {e}; using embedded copy"),
        }
    }
    parse_project(EMBEDDED_PROJECT).expect("embedded level project is valid")
}

fn convert_level(l: &ldtk::Level) -> Result<LevelData, String> {
    let layers = l.layer_instances.as_ref().ok_or_else(|| {
        format!(
            "level {} uses external level files, which aren't supported",
            l.identifier
        )
    })?;
    let level_field = |name: &str| {
        l.field_instances
            .iter()
            .find(|f| f.identifier == name)
            .and_then(|f| f.value.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let level_int = |name: &str| {
        l.field_instances
            .iter()
            .find(|f| f.identifier == name)
            .and_then(|f| f.value.as_i64())
            .unwrap_or(0)
            .max(0) as u32
    };
    let hint = level_field("Hint");
    let kind = match level_field("Kind").to_ascii_lowercase().as_str() {
        "rays" => LevelKind::Rays,
        "rocket" => LevelKind::Rocket,
        "race" => LevelKind::Race,
        _ => LevelKind::Land,
    };

    let terrain = layers
        .iter()
        .find(|li| li.layer_type == "IntGrid" && li.identifier == "Terrain")
        .ok_or_else(|| format!("level {} has no IntGrid layer called Terrain", l.identifier))?;
    let mut grid = TileGrid::new(terrain.c_wid, terrain.c_hei);
    for (i, v) in terrain.int_grid_csv.iter().enumerate() {
        let x = i as i32 % terrain.c_wid;
        let row = i as i32 / terrain.c_wid;
        let tile = match v {
            1 => Tile::Solid,
            2 => Tile::Lava,
            3 => Tile::Spikes,
            4 => Tile::OneWay,
            _ => Tile::Empty,
        };
        grid.set(x, terrain.c_hei - 1 - row, tile);
    }

    let mut entities = Vec::new();
    for layer in layers.iter().filter(|li| li.layer_type == "Entities") {
        let g = layer.grid_size as f32;
        for e in &layer.entity_instances {
            // Top-left corner in LDtk pixels (y down) → bottom-left tile (y up).
            let left = e.px[0] as f32 - e.pivot[0] * e.width as f32;
            let top = e.px[1] as f32 - e.pivot[1] * e.height as f32;
            let bottom_px = l.px_hei as f32 - (top + e.height as f32);
            let tile = IVec2::new((left / g).round() as i32, (bottom_px / g).round() as i32);
            let size = IVec2::new(
                ((e.width as f32 / g).round() as i32).max(1),
                ((e.height as f32 / g).round() as i32).max(1),
            );
            let fields = e
                .field_instances
                .iter()
                .map(|f| (f.identifier.clone(), f.value.clone()))
                .collect();
            entities.push(EntityData {
                kind: e.identifier.clone(),
                tile,
                size,
                fields,
            });
        }
    }

    Ok(LevelData {
        name: l.identifier.replace('_', " "),
        hint,
        kind,
        world: level_int("World"),
        goal: level_int("Goal"),
        fixed_camera: level_field("Camera").eq_ignore_ascii_case("fixed"),
        grid,
        entities,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::physics::fits;

    #[test]
    fn embedded_project_parses_and_is_playable() {
        let levels = parse_project(EMBEDDED_PROJECT).unwrap();
        assert!(levels.len() >= 5);
        for l in &levels {
            assert!(
                l.world < endless::WORLD,
                "{} is in the Trail's world",
                l.name
            );
            assert_playable(l);
        }
    }

    /// A level has a start that fits, a way to finish, and every entity
    /// inside it.
    pub(crate) fn assert_playable(l: &LevelData) {
        {
            let start = l
                .first("Start")
                .unwrap_or_else(|| panic!("{} has no Start", l.name));
            // Rocket levels finish by visiting every planet instead, and
            // land levels can finish by blasting off from a launch pad.
            let goal = if l.kind == LevelKind::Rocket {
                "Planet"
            } else if l.kind == LevelKind::Race {
                "Race"
            } else if l.first("Stairs").is_some() {
                "Stairs"
            } else if l.first("LaunchPad").is_some() {
                "LaunchPad"
            } else {
                "Exit"
            };
            assert!(l.first(goal).is_some(), "{} has no {goal}", l.name);
            if goal == "LaunchPad" {
                assert!(l.goal >= 10, "{}: a launch needs a goal of 10+", l.name);
            }
            // Every entity sits inside the level.
            for e in &l.entities {
                assert!(
                    e.tile.x >= 0 && e.tile.y >= 0,
                    "{} {} out of bounds",
                    l.name,
                    e.kind
                );
                assert!(
                    e.tile.x + e.size.x <= l.grid.width,
                    "{} {} too wide",
                    l.name,
                    e.kind
                );
                assert!(
                    e.tile.y + e.size.y <= l.grid.height,
                    "{} {} too tall",
                    l.name,
                    e.kind
                );
            }
            // The starting piece fits where it spawns.
            let n = start.value();
            let s = crate::piece::shape::default_shape(n);
            let r = Aabb::new(
                start.tile.as_vec2() * TILE,
                Vec2::new(s.cols as f32, s.rows as f32) * TILE,
            );
            assert!(fits(&l.grid, r, &[]), "{}: start doesn't fit", l.name);
        }
    }

    #[test]
    fn level_kinds_parse() {
        let levels = parse_project(EMBEDDED_PROJECT).unwrap();
        let kind = |n: &str| levels.iter().find(|l| l.name == n).unwrap().kind;
        assert_eq!(kind("Hello One"), LevelKind::Land);
        assert_eq!(kind("Count To Five"), LevelKind::Land);
    }

    #[test]
    fn worlds_run_in_order() {
        // The menu shows worlds in level order, so a world's levels must sit
        // together and worlds must not go backwards.
        let levels = parse_project(EMBEDDED_PROJECT).unwrap();
        for pair in levels.windows(2) {
            assert!(
                pair[1].world >= pair[0].world,
                "{} (world {}) comes after {} (world {})",
                pair[1].name,
                pair[1].world,
                pair[0].name,
                pair[0].world
            );
        }
    }

    #[test]
    fn entity_coordinates_flip_to_y_up() {
        let levels = parse_project(EMBEDDED_PROJECT).unwrap();
        let split = levels.iter().find(|l| l.name == "Split Up").unwrap();
        let gate = split.first("Gate").unwrap();
        assert_eq!(gate.tile, IVec2::new(22, 2));
        assert_eq!(gate.size, IVec2::new(1, 4));
        assert_eq!(gate.string("Id"), "A");
        assert_eq!(split.grid.get(0, 0), Tile::Solid);
        assert_eq!(split.grid.get(0, 2), Tile::Empty);
    }

    /// Everything about a level as text, in a fixed order (entity fields are
    /// a HashMap, so they're sorted), for comparing builds of it.
    pub(crate) fn dump(l: &LevelData) -> String {
        let mut out = format!(
            "{}|{}|{:?}|world {}|goal {}|fixed {}\n",
            l.name, l.hint, l.kind, l.world, l.goal, l.fixed_camera
        );
        for y in (0..l.grid.height).rev() {
            for x in 0..l.grid.width {
                out.push(match l.grid.get(x, y) {
                    Tile::Solid => '#',
                    Tile::Lava => 'L',
                    Tile::Spikes => '^',
                    Tile::OneWay => '=',
                    Tile::Empty => '.',
                });
            }
            out.push('\n');
        }
        for e in &l.entities {
            let mut f: Vec<_> = e.fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
            f.sort();
            out += &format!("{} {} {} {}\n", e.kind, e.tile, e.size, f.join(" "));
        }
        out
    }

    /// FNV-1a: a hash that, unlike std's, is the same on every Rust version.
    fn fnv(s: &str) -> u64 {
        s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
        })
    }

    const GOLDEN: &str = "src/level/golden.txt";
    const GOLDEN_TRAILS: u32 = 300;

    /// Pins every hand-made level and Trail 1..=300 to the hashes in
    /// `golden.txt`, so a refactor can't change a level by accident. Trail
    /// levels change only in a deliberate rebuild of the generator (players'
    /// progress is saved against their names, so finished levels stay
    /// finished but play differently). After a deliberate change, rewrite
    /// the file with `NB_BLESS=1 cargo test levels_match_golden`.
    #[test]
    fn levels_match_golden() {
        let mut levels = parse_project(EMBEDDED_PROJECT).unwrap();
        levels.extend((1..=GOLDEN_TRAILS).map(endless::generate));
        let now: String = levels
            .iter()
            .map(|l| format!("{:016x} {}\n", fnv(&dump(l)), l.name))
            .collect();
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/level/golden.txt");
        if std::env::var("NB_BLESS").is_ok() {
            std::fs::write(path, &now).unwrap();
            return;
        }
        let want = std::fs::read_to_string(path)
            .unwrap_or_else(|_| panic!("{GOLDEN} missing: run with NB_BLESS=1"));
        let changed: Vec<_> = now
            .lines()
            .zip(want.lines())
            .filter(|(a, b)| a != b)
            .map(|(a, _)| &a[17..])
            .collect();
        assert!(
            changed.is_empty() && now.lines().count() == want.lines().count(),
            "levels changed: {changed:?} (if the change is meant, \
             NB_BLESS=1 cargo test levels_match_golden; Trail levels should only \
             change in a deliberate rebuild)"
        );
    }
}
