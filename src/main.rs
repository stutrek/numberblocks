#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "Bevy systems take many parameters with complex query types"
)]

//! A side-scrolling puzzle platformer about number blocks: grow by collecting
//! blocks, reshape to fit through gaps, and split into a team.

mod camera;
mod copy_pad;
mod dev;
mod fx;
mod game;
mod hazards;
mod input;
mod level;
mod mechanisms;
mod naughty;
mod numbers;
mod physics;
mod pickups;
mod piece;
mod progress;
mod race;
mod rays;
mod render;
mod rocket;
mod say;
mod sound;
mod stairs;
mod ui;
mod util;

use bevy::prelude::*;

use game::{Game, Levels};

fn main() {
    let progress = progress::Progress::load();
    let mut levels = Levels(level::load_project());
    levels.extend_trail(progress.trail_frontier());
    let start = dev::start_level().map(|spec| {
        levels
            .find(&spec)
            .unwrap_or_else(|| panic!("NB_LEVEL={spec}: no level by that name or number"))
    });
    let mut game = Game::new(&levels);
    // The game starts on the next Number Trail level.
    game.pending_load = levels.trail_next().or(game.pending_load);
    let script = dev::script_from_env();
    let mut menu = ui::menu::MenuOpen::default();
    if let Some(i) = start {
        game.pending_load = Some(i);
        menu.0 = false;
    }
    if script.active() {
        menu.0 = std::env::var("NB_MENU").is_ok();
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Number Blocks".into(),
                resolution: dev::window_size().map_or_else(default, |(w, h)| (w, h).into()),
                // On the web, fill the browser window and leave touch to us.
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(render::SKY))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(levels)
        .insert_resource(game)
        .insert_resource(progress)
        .init_resource::<input::Actions>()
        .init_resource::<input::MenuInput>()
        .init_resource::<input::LastDevice>()
        .insert_resource(input::TouchUi {
            enabled: std::env::var("NB_TOUCH").is_ok(),
        })
        .init_resource::<ui::toolbar::ScreenLayout>()
        .init_resource::<piece::follow::Trail>()
        .init_resource::<sound::Sfx>()
        .init_resource::<fx::Fx>()
        .insert_resource(script)
        .insert_resource(menu)
        .init_resource::<ui::menu::MenuPage>()
        .init_resource::<ui::party::Party>()
        .add_systems(
            Startup,
            (
                render::setup_art,
                sound::setup_sounds,
                camera::spawn_camera,
                (
                    ui::toolbar::spawn_toolbar,
                    ui::hud::spawn_hud,
                    ui::tip::spawn_tip,
                    ui::scenes::spawn_scene_tip,
                )
                    .chain(),
                ui::controls::paint_control_icons,
                ui::pics::paint_pics,
                ui::party::paint_party,
                ui::party::spawn_party,
                ui::menu::spawn_menu,
                ui::split::spawn_split_modal,
                ui::shape_chooser::spawn_shape_modal,
                ui::actions_menu::spawn_actions_menu,
                dev::set_speed,
                fx::spawn_saying,
            ),
        )
        .add_systems(
            PreUpdate,
            (input::gather_input, ui::toolbar::measure_screen).after(bevy::input::InputSystems),
        )
        .add_systems(
            Update,
            (
                ui::menu::menu_input,
                ui::scroll::settle_scroll,
                progress::record_completion,
                ui::menu::build_level_tiles,
                ui::menu::show_progress,
                ui::menu::show_menu_page,
                level::spawn::dev_keys,
                level::spawn::load_pending_level,
            )
                .chain(),
        )
        // Systems that spawn or despawn sprites run here, not in PostUpdate:
        // Bevy gives each new sprite a mesh by a command in PostUpdate, which
        // panics if the sprite was despawned in the same frame.
        .add_systems(
            Update,
            (
                render::rebuild_piece_visuals,
                naughty::draw_naughty,
                ui::party::run_party,
                ui::party::animate_party,
                fx::spawn_bursts,
                fx::update_particles,
            )
                .after(level::spawn::load_pending_level),
        )
        .add_systems(
            FixedUpdate,
            (
                (
                    piece::remember_positions,
                    dev::play_script,
                    piece::tick_timers,
                    piece::actions::leader_control,
                    piece::follow::follow_leader,
                    rocket::countdown,
                    rays::ride_rays,
                    race::run_race,
                    mechanisms::plates_and_gates,
                    naughty::octonaughty,
                    piece::move_pieces,
                    piece::follow::sleep_on_plates,
                    mechanisms::door_refusals,
                    rocket::rocket_flags,
                    piece::follow::record_trail,
                )
                    .chain(),
                (
                    pickups::pickup_physics,
                    pickups::collect_pickups,
                    copy_pad::copy_pads,
                    copy_pad::run_copying,
                    hazards::spin_fire_bars,
                    rocket::move_asteroids,
                    hazards::hazard_damage,
                    naughty::run_twos,
                    rocket::visit_planets,
                    mechanisms::checkpoints,
                    mechanisms::reach_exit,
                    stairs::build_stairs,
                    mechanisms::fall_out,
                    mechanisms::ensure_leader,
                    // Must run before `clear_presses`: a press is latched in
                    // PreUpdate and the fixed tick clears it before Update.
                    ui::hud::complete_screen,
                    input::clear_presses,
                )
                    .chain(),
            )
                .chain()
                .run_if(|menu: Res<ui::menu::MenuOpen>| !menu.0),
        )
        .add_systems(FixedPostUpdate, dev::shots_and_exit)
        .add_systems(
            PostUpdate,
            (
                // A tuple holds at most 20 systems: the world, then the camera and UI.
                (
                    render::sync_piece_transforms,
                    render::animate_jets,
                    render::animate_split_preview,
                    render::animate_outline,
                    rays::animate_rays,
                    render::animate_lava,
                    pickups::animate_pickups,
                    hazards::place_fireballs,
                    mechanisms::show_plates,
                    stairs::show_stair_total,
                    race::show_goal_sign,
                ),
                (
                    camera::follow_camera,
                    ui::hud::update_hud,
                    ui::split::update_split_modal,
                    ui::shape_chooser::update_shape_modal,
                    ui::actions_menu::update_actions_menu,
                    sound::play_sounds,
                    fx::show_says,
                    mechanisms::show_doors,
                    ui::toolbar::update_toolbar,
                    ui::toolbar::apply_layout,
                    ui::tip::update_tip,
                    ui::scenes::update_scene_tip,
                    ui::hud::update_goal,
                    ui::hud::update_team,
                ),
            )
                .before(TransformSystems::Propagate),
        )
        .run();
}
