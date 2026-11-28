//! The subset of the LDtk project JSON that the game reads.
//! See https://ldtk.io/json for the full format.

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, Debug)]
pub struct Project {
    pub levels: Vec<Level>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub identifier: String,
    pub px_hei: i32,
    #[serde(default)]
    pub field_instances: Vec<FieldInstance>,
    #[serde(default)]
    pub layer_instances: Option<Vec<LayerInstance>>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LayerInstance {
    #[serde(rename = "__identifier")]
    pub identifier: String,
    #[serde(rename = "__type")]
    pub layer_type: String,
    #[serde(rename = "__cWid")]
    pub c_wid: i32,
    #[serde(rename = "__cHei")]
    pub c_hei: i32,
    #[serde(rename = "__gridSize")]
    pub grid_size: i32,
    #[serde(default)]
    pub int_grid_csv: Vec<i32>,
    #[serde(default)]
    pub entity_instances: Vec<EntityInstance>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct EntityInstance {
    #[serde(rename = "__identifier")]
    pub identifier: String,
    #[serde(rename = "__pivot")]
    pub pivot: [f32; 2],
    /// Pivot position in pixels, relative to the level's top-left corner.
    pub px: [i32; 2],
    pub width: i32,
    pub height: i32,
    #[serde(default)]
    pub field_instances: Vec<FieldInstance>,
}

#[derive(Deserialize, Debug)]
pub struct FieldInstance {
    #[serde(rename = "__identifier")]
    pub identifier: String,
    #[serde(rename = "__value")]
    pub value: Value,
}
