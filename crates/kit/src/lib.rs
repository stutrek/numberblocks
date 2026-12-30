#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "Bevy systems take many parameters with complex query types"
)]

//! What the games share: no game's rules, and nothing here may depend on a
//! game. Something belongs here once two games need it.

pub mod app;
pub mod dev;
pub mod fx;
pub mod level;
pub mod paint;
pub mod rng;
pub mod scroll;
pub mod site;
pub mod storage;
pub mod synth;
pub mod theme;
