use super::*;
use crate::level::LEVELS;

use std::sync::LazyLock;

fn level(name: &str) -> &'static Level {
    LEVELS.iter().find(|l| l.name == name).unwrap()
}

static FIRST: LazyLock<&Level> = LazyLock::new(|| level("First Roll"));
static BOING: LazyLock<&Level> = LazyLock::new(|| level("Boing"));
static SMASH: LazyLock<&Level> = LazyLock::new(|| level("Smash"));
static SLEEPY: LazyLock<&Level> = LazyLock::new(|| level("Sleepy"));

fn wait(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        game.tick(&[]);
    }
}

/// One tick, with whole drags done in it.
fn rub(game: &mut Game, drags: &[(Vec2, Vec2)]) -> Vec<Event> {
    let strokes: Vec<_> = drags
        .iter()
        .map(|&(a, b)| Stroke {
            to: b,
            ..Stroke::start(a)
        })
        .collect();
    game.tick(&strokes)
}

#[test]
fn nothing_happens_without_rubbing() {
    for level in &LEVELS {
        let mut g = Game::new(level);
        for t in 0..1200 {
            assert_eq!(g.tick(&[]), [], "{}", level.name);
            // Or its pool isn't level to begin with. It may quiver at first.
            let moved = g
                .water
                .as_ref()
                .map_or(0.0, |w| w.moved() / w.total() as f32);
            assert!(
                t < 30 || moved < 0.25,
                "{}: {moved} of the water runs off",
                level.name
            );
        }
        assert!(g.blob.pos.distance(level.start) < 25.0, "{}", level.name);
        // The hint is still showing, so the restart button stays quiet.
        assert!(!g.stuck());
    }
}

/// Everything that happens while waiting.
fn watch(game: &mut Game, ticks: u32) -> Vec<Event> {
    (0..ticks).flat_map(|_| game.tick(&[])).collect()
}

#[test]
fn the_trampoline_throws_the_blob_up_to_the_ledge() {
    // Dug a bit off centre each way, as a child would.
    for x in [-15.0, 0.0, 15.0] {
        let mut g = Game::new(*BOING);
        let down = Vec2::new(135.0 + x, 160.0);
        rub(&mut g, &[(Vec2::new(120.0 + x, 390.0), down)]);
        let events = watch(&mut g, 700);
        assert!(events.contains(&Event::Boing(0)), "{x} {:?}", g.blob);
        assert_eq!(g.eaten, [true, true, false], "{x} {:?}", g.blob);
        assert!(g.blob.pos.x > 480.0, "{x} {:?}", g.blob);
        assert!(!g.stuck());
    }
}

#[test]
fn a_blob_that_bounces_for_ever_ends_up_stuck() {
    static UP: Level = Level {
        trampolines: &[physics::Trampoline {
            at: Vec2::new(480.0, 90.0),
            launch: Vec2::new(0.0, 500.0),
        }],
        start: Vec2::new(480.0, 200.0),
        critters: &[Vec2::new(480.0, 540.0)],
        caves: &[(Vec2::new(480.0, 100.0), Vec2::new(480.0, 300.0), 50.0)],
        ..Level::EMPTY
    };
    let mut g = Game::new(&UP);
    let p = Vec2::new(800.0, 400.0);
    rub(&mut g, &[(p, p)]);
    wait(&mut g, 120);
    assert!(!g.stuck());
    wait(&mut g, 600);
    assert!(g.stuck());
}

#[test]
fn only_a_big_blob_smashes_cracked_rock() {
    let (a, b, _) = SMASH.cracked[0];
    let middle = (a + b) / 2.0;
    // Straight down, still hungry: it holds, and says so once.
    let mut g = Game::new(*SMASH);
    rub(&mut g, &[(SMASH.start, middle + Vec2::Y * 50.0)]);
    let events = watch(&mut g, 300);
    let bumps = events.iter().filter(|e| matches!(e, Event::Bump(_)));
    assert!((1..4).contains(&bumps.count()), "{events:?}");
    assert!(!events.contains(&Event::Smash(0)));
    // Both critters first, one rub at a time.
    let mut g = Game::new(*SMASH);
    let c = SMASH.critters;
    let mut events = Vec::new();
    for drag in [
        (SMASH.start, c[0]),
        (c[0], c[1]),
        (c[1], middle + Vec2::Y * 50.0),
    ] {
        rub(&mut g, &[drag]);
        events.extend(watch(&mut g, 200));
    }
    assert!(events.contains(&Event::Strong), "{:?}", g.blob);
    assert!(events.contains(&Event::Smash(0)), "{:?}", g.blob);
}

#[test]
fn a_falling_boulder_smashes_cracked_rock() {
    let mut g = Game::new(*SMASH);
    g.boulders.push(Boulder::at(Vec2::new(480.0, 420.0)));
    rub(
        &mut g,
        &[(Vec2::new(480.0, 420.0), Vec2::new(480.0, 290.0))],
    );
    assert!(watch(&mut g, 120).contains(&Event::Smash(0)));
}

#[test]
fn only_the_boulder_opens_the_floor_under_a_small_blob() {
    let to_crack = (SLEEPY.start, Vec2::new(480.0, 440.0));
    let mut g = Game::new(*SLEEPY);
    rub(&mut g, &[to_crack]);
    let events = watch(&mut g, 600);
    assert!(events.iter().any(|e| matches!(e, Event::Bump(_))));
    assert!(!events.contains(&Event::Smash(0)));
    assert!(g.blob.pos.y > 400.0, "{:?}", g.blob);
    // With the blob in the way, the boulder still gets through.
    rub(&mut g, &[SLEEPY.hint]);
    let events = watch(&mut g, 600);
    assert!(events.contains(&Event::Wake(0)));
    assert!(events.contains(&Event::Smash(0)), "{:?}", g.blob);
    assert!(g.blob.pos.y < 350.0, "{:?}", g.blob);
    assert!(!g.boulders[0].is_awake(), "it dozes off again");
}

#[test]
fn the_hint_reaches_the_first_critter() {
    let mut g = Game::new(*FIRST);
    rub(&mut g, &[FIRST.hint]);
    wait(&mut g, 240);
    assert!(g.eaten[0]);
    assert!(g.blob.r > HUNGRY_R && g.blob.r < FULL_R);
}

#[test]
fn a_critter_can_be_dug_down_to_a_blob_below_it() {
    let mut g = Game::new(*FIRST);
    let bottom = Vec2::new(170.0, 60.0);
    rub(&mut g, &[(FIRST.start, bottom)]);
    wait(&mut g, 300);
    assert!(g.blob.pos.y < 100.0 && !g.stuck(), "{:?}", g.blob);
    // Down the slope from the critter to the blob.
    rub(&mut g, &[(FIRST.critters[0], bottom)]);
    wait(&mut g, 300);
    assert!(g.eaten[0], "{:?}", g.critters[0].body);
}

#[test]
fn critters_fall_and_land_when_dug_out() {
    let mut g = Game::new(*FIRST);
    let c = FIRST.critters[1];
    rub(&mut g, &[(c, c - Vec2::Y * 150.0)]);
    wait(&mut g, 200);
    let p = g.critters[1].body.pos;
    // Lying on the tunnel's floor.
    let floor = c.y - 150.0 - HUNGRY_R - SPARE + CRITTER_R;
    assert!((p.y - floor).abs() < 4.0, "{p}");
    assert!(!g.eaten[1]);
}

/// The cave, with its critter in a balloon.
static FLOATY: Level = Level {
    critters: &[Vec2::new(450.0, 325.0)],
    balloons: &[0],
    ..CAVE
};

#[test]
fn a_balloon_floats_up_a_tunnel_dug_above_it() {
    let mut g = Game::new(&FLOATY);
    wait(&mut g, 240);
    let roof = g.critters[0].body.pos;
    assert!((roof.y - (420.0 - CRITTER_R)).abs() < 4.0, "{roof}");
    rub(&mut g, &[(roof, roof + Vec2::Y * 100.0)]);
    wait(&mut g, 240);
    let up = g.critters[0].body.pos;
    assert!(up.y > roof.y + 90.0, "{up}");
}

#[test]
fn a_tap_pops_a_balloon_but_a_drag_does_not() {
    let mut g = Game::new(&FLOATY);
    wait(&mut g, 240);
    let at = g.critters[0].body.pos;
    rub(&mut g, &[(at, at + Vec2::X * 30.0)]);
    assert!(g.critters[0].body.floating);
    let events = g.tick(&[Stroke::tap(at)]);
    assert!(matches!(events[..], [Event::Pop(_)]), "{events:?}");
    wait(&mut g, 120);
    assert!(g.critters[0].body.pos.y < 340.0);
    assert_eq!(g.tick(&[Stroke::tap(at)]), []);
}

#[test]
fn eating_a_balloon_lifts_the_blob_for_a_while() {
    static NEAR_IT: Level = Level {
        critters: &[Vec2::new(900.0, 200.0), Vec2::new(300.0, 350.0)],
        balloons: &[1],
        ..CAVE
    };
    let mut g = Game::new(&NEAR_IT);
    assert!(g.tick(&[]).iter().any(|e| matches!(e, Event::Eat(..))));
    rub(
        &mut g,
        &[(Vec2::new(300.0, 350.0), Vec2::new(300.0, 480.0))],
    );
    wait(&mut g, FLOAT - 10);
    assert!(g.blob.pos.y > 470.0, "{:?}", g.blob);
    let events = watch(&mut g, 120);
    assert!(events.iter().any(|e| matches!(e, Event::Pop(_))));
    assert!(!g.blob.floating && g.blob.pos.y < 340.0, "{:?}", g.blob);
}

#[test]
fn a_balloon_let_out_of_the_ground_pops_and_falls_back() {
    let mut g = Game::new(&FLOATY);
    rub(
        &mut g,
        &[(Vec2::new(450.0, 325.0), Vec2::new(450.0, 640.0))],
    );
    let events = watch(&mut g, 600);
    let pops = events.iter().filter(|e| matches!(e, Event::Pop(_)));
    assert_eq!(pops.count(), 1);
    let c = g.critters[0].body;
    assert!(!c.floating && c.pos.y < 335.0, "{c:?}");
}

#[test]
fn starting_again_puts_everything_back() {
    let mut g = Game::new(*FIRST);
    rub(&mut g, &[(FIRST.start, Vec2::new(170.0, 60.0))]);
    wait(&mut g, 300);
    g = Game::new(g.level);
    assert!(!g.stuck() && !g.dug);
    assert_eq!(g.blob.pos, FIRST.start);
    assert_eq!(g.blob.r, HUNGRY_R);
    assert!(g.ground.solid(Vec2::new(170.0, 200.0)) > 0.9);
}

#[test]
fn a_pause_part_way_calls_out_only_after_a_while() {
    let mut g = Game::new(*FIRST);
    // A rub that goes nowhere.
    rub(
        &mut g,
        &[(Vec2::new(700.0, 450.0), Vec2::new(720.0, 450.0))],
    );
    wait(&mut g, 300);
    assert!(!g.stuck());
    wait(&mut g, 300);
    assert!(g.stuck());
}

#[test]
fn a_straight_swipe_is_stopped_by_the_rock_and_can_be_put_right() {
    let mut g = Game::new(*FIRST);
    let c = FIRST.critters;
    rub(&mut g, &[(FIRST.start, c[0]), (c[0], c[1]), (c[1], c[2])]);
    wait(&mut g, 300);
    assert_eq!(g.count_eaten(), 1, "{:?}", g.blob);
    // It's wedged on top of the rock. Rub on from there.
    let at = g.blob.pos;
    rub(&mut g, &[(at, c[1])]);
    wait(&mut g, 600);
    assert_eq!(g.phase, Phase::Complete, "{:?}", g.blob);
    assert_eq!(g.blob.r, FULL_R);
}

#[test]
fn a_wedged_blob_counts_as_stuck() {
    let mut g = Game::new(*FIRST);
    let c = FIRST.critters;
    rub(&mut g, &[(FIRST.start, c[0]), (c[0], c[1])]);
    wait(&mut g, 300 + IDLE);
    assert!(g.stuck(), "{:?}", g.blob);
}

#[test]
fn touching_the_outer_rock_leaves_the_hint_up() {
    let mut g = Game::new(*FIRST);
    let p = Vec2::new(-43.0, 370.0);
    assert_eq!(rub(&mut g, &[(p, p)]), [Event::Knock(p)]);
    assert!(!g.dug);
}

#[test]
fn rubbing_rock_knocks() {
    let mut g = Game::new(*FIRST);
    let rock = Vec2::new(455.0, 343.0);
    let events = rub(&mut g, &[(rock, rock)]);
    assert!(events.contains(&Event::Knock(rock)));
}

/// A wide cave with a flat floor at y = 300.
static CAVE: Level = Level {
    name: "",
    start: Vec2::new(300.0, 321.0),
    critters: &[Vec2::new(900.0, 600.0)],
    caves: &[(Vec2::new(200.0, 360.0), Vec2::new(700.0, 360.0), 60.0)],
    hint: (Vec2::ZERO, Vec2::ZERO),
    ..Level::EMPTY
};

/// How far below the cave's floor the ground starts at `x`.
fn pit(g: &Game, x: f32) -> f32 {
    (0..200)
        .map(|d| d as f32)
        .find(|d| g.ground.solid(Vec2::new(x, 300.0 - d)) > 0.5)
        .unwrap()
}

#[test]
fn touching_an_edge_takes_a_sliver_not_a_pit() {
    for deep in [-5.0, 0.0, 5.0, 10.0] {
        let mut g = Game::new(&CAVE);
        let at = Vec2::new(450.0, 300.0 - deep);
        rub(&mut g, &[(at, at)]);
        assert!(g.dug, "{deep}");
        let pit = pit(&g, 450.0);
        assert!((pit - deep - NIBBLE).abs() < 5.0, "{deep}: {pit}");
    }
}

#[test]
fn scribbling_on_an_edge_stays_shallow() {
    let mut g = Game::new(&CAVE);
    let mut s = Stroke::start(Vec2::new(450.0, 298.0));
    for i in 0..200 {
        g.tick(&[s]);
        let a = i as f32;
        s = s.on_to(
            Vec2::new(450.0, 298.0) + Vec2::new((a * 0.5).sin() * 14.0, (a * 0.7).sin() * 4.0),
        );
    }
    assert!(pit(&g, 450.0) < 26.0, "{}", pit(&g, 450.0));
}

#[test]
fn dragging_along_a_floor_lowers_it_evenly() {
    // However long the drag, and with no sudden jump on the way.
    let mut g = Game::new(&CAVE);
    let start = Vec2::new(400.0, 310.0);
    let mut s = Stroke::start(start);
    let mut before = 0.0;
    for i in 1..=100 {
        g.tick(&[s]);
        s = s.on_to(start + Vec2::X * 2.0 * i as f32);
        let now = pit(&g, 400.0);
        assert!(now - before < 7.0, "{i}: {before} to {now}");
        before = now;
    }
    for x in [400.0, 450.0, 500.0, 550.0] {
        assert!(pit(&g, x) < 18.0, "{x}: {}", pit(&g, x));
    }
}

/// One drag down plain sand by a shaky finger, and how often out of 20
/// the blob rolls all the way.
fn shaky_drags(slope: f32, shake: f32) -> u32 {
    static PLAIN: Level = Level {
        start: Vec2::new(150.0, 500.0),
        critters: &[Vec2::new(900.0, 80.0)],
        caves: &[],
        ..CAVE
    };
    let roll = |seed: u64| {
        let mut rng = kit::rng::XorShift::new(100 + seed as u32);
        let (p1, p2) = (rng.signed() * 3.1, rng.signed() * 3.1);
        let wave = 110.0 + rng.signed() * 40.0;
        let at = |t: f32| {
            let x = t * 500.0;
            let a = x / wave * std::f32::consts::TAU;
            let y = 0.7 * (a + p1).sin() + 0.3 * (a * 2.2 + p2).sin();
            PLAIN.start + Vec2::new(x, (t * 8.0).min(1.0) * shake * y - x * slope)
        };
        let mut g = Game::new(&PLAIN);
        let mut s = Stroke::start(at(0.0));
        for i in 1..=90 {
            g.tick(&[s]);
            s = s.on_to(at(i as f32 / 90.0));
        }
        g.tick(&[s]);
        wait(&mut g, 500);
        g.blob.pos.x > 600.0
    };
    (0..20).filter(|&seed| roll(seed)).count() as u32
}

#[test]
fn shaky_tunnels_still_roll() {
    let gentle = shaky_drags(0.1, 10.0);
    let steep = shaky_drags(0.35, 20.0);
    assert!(gentle >= 9 && steep >= 17, "{gentle} {steep}");
}

#[test]
fn dragging_into_a_wall_digs_a_whole_tunnel() {
    let mut g = Game::new(&CAVE);
    rub(
        &mut g,
        &[(Vec2::new(450.0, 330.0), Vec2::new(450.0, 150.0))],
    );
    assert!(pit(&g, 450.0) > 150.0 + HUNGRY_R);
    for y in [280.0, 220.0, 160.0] {
        for x in [-1.0, 1.0] {
            let p = Vec2::new(450.0 + x * FULL_R, y);
            assert!(g.ground.solid(p) < 0.5, "{p}");
        }
    }
}

/// A pool with the blob asleep beside it, a critter in it and a boulder.
static POOL: Level = Level {
    start: Vec2::new(300.0, 321.0),
    critters: &[Vec2::new(500.0, 330.0), Vec2::new(900.0, 600.0)],
    boulders: &[Vec2::new(650.0, 335.0)],
    caves: &[(Vec2::new(200.0, 400.0), Vec2::new(700.0, 400.0), 100.0)],
    water: &[(Vec2::ZERO, Vec2::new(960.0, 410.0))],
    ..Level::EMPTY
};

#[test]
fn the_blob_and_critters_float_but_boulders_sink() {
    let mut g = Game::new(&POOL);
    let water = g.water.as_ref().unwrap().total();
    wait(&mut g, 300);
    assert!((g.blob.pos.y - 410.0).abs() < 15.0, "{:?}", g.blob);
    let c = g.critters[0].body;
    assert!((c.pos.y - 410.0).abs() < 15.0, "{c:?}");
    let b = g.boulders[0].body;
    assert!(b.pos.y < 335.0, "{b:?}");
    // And they come to rest.
    let before = g.blob.pos;
    wait(&mut g, 60);
    assert!(g.blob.pos.distance(before) < 1.0);
    assert_eq!(g.water.as_ref().unwrap().total(), water);
}

#[test]
fn rising_water_lifts_the_blob() {
    static WELL: Level = Level {
        start: Vec2::new(700.0, 100.0),
        critters: &[Vec2::new(900.0, 600.0)],
        caves: &[
            (Vec2::new(250.0, 420.0), Vec2::new(450.0, 420.0), 110.0),
            (Vec2::new(700.0, 110.0), Vec2::new(700.0, 420.0), 45.0),
        ],
        water: &[(Vec2::ZERO, Vec2::new(520.0, 510.0))],
        ..Level::EMPTY
    };
    let mut g = Game::new(&WELL);
    rub(
        &mut g,
        &[(Vec2::new(430.0, 350.0), Vec2::new(700.0, 200.0))],
    );
    wait(&mut g, 900);
    assert!(g.blob.pos.y > 300.0, "{:?}", g.blob);
}

/// The blob in a cave with a wall of clay in it.
static MUDDY: Level = Level {
    clay: &[(Vec2::new(450.0, 310.0), Vec2::new(450.0, 410.0), 24.0)],
    ..CAVE
};

#[test]
fn clay_stops_fingers_the_blob_and_boulders() {
    let mut g = Game::new(&MUDDY);
    g.boulders.push(Boulder::at(Vec2::new(600.0, 332.0)));
    g.boulders[0].body.vel.x = -400.0;
    g.blob.vel.x = 400.0;
    let at = Vec2::new(450.0, 350.0);
    let events = rub(&mut g, &[(at, at)]);
    assert!(events.contains(&Event::Squelch(at)), "{events:?}");
    wait(&mut g, 200);
    assert_eq!(g.ground.clay[0].left, 1.0);
    assert!(g.ground.solid(at) > 0.9 && g.blob.pos.x < 430.0);
}

#[test]
fn water_melts_clay() {
    static WET: Level = Level {
        clay: MUDDY.clay,
        water: &[(Vec2::new(480.0, 0.0), Vec2::new(960.0, 340.0))],
        ..CAVE
    };
    let mut g = Game::new(&WET);
    let events = watch(&mut g, 300);
    assert!(events.contains(&Event::Melt(0)));
    assert!(g.ground.solid(Vec2::new(450.0, 350.0)) < 0.1);
}

#[test]
fn a_worm_eats_through_sand_and_clay_and_the_blob_fits_behind_it() {
    static WORMY: Level = Level {
        start: Vec2::new(300.0, 450.0),
        critters: &[Vec2::new(900.0, 600.0)],
        worms: &[&[
            Vec2::new(300.0, 420.0),
            Vec2::new(500.0, 350.0),
            Vec2::new(700.0, 200.0),
        ]],
        clay: &[(Vec2::new(600.0, 266.0), Vec2::new(600.0, 380.0), 24.0)],
        ..Level::EMPTY
    };
    let mut g = Game::new(&WORMY);
    wait(&mut g, 60);
    assert!(!g.worms[0].awake);
    let head = g.worms[0].trip.here();
    let events = g.tick(&[Stroke::start(head)]);
    assert!(events.contains(&Event::Wiggle(0)), "{events:?}");
    let events = watch(&mut g, 400);
    assert!(events.contains(&Event::Melt(0)));
    assert!(g.worms[0].trip.is_over());
    // As big as it gets, from just behind the worm's first bite.
    g.blob = Body::at(Vec2::new(400.0, 385.0));
    g.blob.grow_to = FULL_R;
    wait(&mut g, 400);
    assert!(
        g.blob.pos.distance(Vec2::new(700.0, 196.0)) < 20.0,
        "{:?}",
        g.blob
    );
}

const SLEEPER: Dino = Dino {
    at: Vec2::new(500.0, 300.0),
    right: false,
    trick: Trick::Stomp,
};

/// Rub all the sand off a dinosaur.
fn dig_out(g: &mut Game, d: &Dino) {
    let (at, half) = (d.at, d.half());
    for row in 0..4 {
        let y = at.y - half.y + 20.0 + row as f32 * 30.0;
        rub(
            g,
            &[(Vec2::new(at.x - half.x, y), Vec2::new(at.x + half.x, y))],
        );
    }
}

#[test]
fn a_stomp_breaks_all_cracked_rock_and_shakes_boulders_loose() {
    static REX: Level = Level {
        start: Vec2::new(100.0, 400.0),
        critters: &[Vec2::new(900.0, 500.0)],
        dinos: &[SLEEPER],
        boulders: &[Vec2::new(250.0, 500.0)],
        cracked: &[
            (Vec2::new(100.0, 200.0), Vec2::new(200.0, 200.0), 12.0),
            (Vec2::new(700.0, 200.0), Vec2::new(800.0, 200.0), 12.0),
        ],
        ..Level::EMPTY
    };
    let mut g = Game::new(&REX);
    // One rub isn't enough to wake it.
    let p = Vec2::new(480.0, 300.0);
    let events = rub(&mut g, &[(p, p + Vec2::X * 60.0)]);
    wait(&mut g, 200);
    assert!(events.iter().any(|e| matches!(e, Event::Rattle(0))) || g.dinos[0].clear > 0.0);
    assert!(g.dinos[0].awake.is_none(), "{}", g.dinos[0].clear);
    dig_out(&mut g, &SLEEPER);
    let events = watch(&mut g, 200);
    assert!(g.dinos[0].awake.is_some(), "{}", g.dinos[0].clear);
    for e in [Event::Smash(0), Event::Smash(1), Event::Wake(0)] {
        assert!(events.contains(&e), "{e:?}");
    }
    let stomps = events.iter().filter(|e| matches!(e, Event::Stomp(..)));
    assert_eq!(stomps.count(), 3);
    assert!(g.boulders[0].body.pos.y < 460.0);
}

#[test]
fn a_long_neck_tosses_only_when_awake_and_always_the_same_way() {
    const LAUNCH: Vec2 = Vec2::new(200.0, 600.0);
    static NECK: Level = Level {
        start: Vec2::new(100.0, 400.0),
        critters: &[Vec2::new(900.0, 500.0)],
        dinos: &[Dino {
            trick: Trick::Toss(LAUNCH),
            ..SLEEPER
        }],
        ..Level::EMPTY
    };
    let d = NECK.dinos[0];
    let head = d.world(Dino::HEAD.0);
    for x in [-12.0, 0.0, 12.0] {
        let mut g = Game::new(&NECK);
        g.ground.dig(head, head, 50.0);
        g.blob = Body::at(head + Vec2::new(x, 20.0));
        assert!(!watch(&mut g, 60).contains(&Event::Toss(0)));
        dig_out(&mut g, &d);
        g.blob = Body::at(Vec2::new(100.0, 400.0));
        wait(&mut g, 80);
        g.blob = Body::at(head + Vec2::new(x, 30.0));
        let events = g.tick(&[]);
        assert!(events.contains(&Event::Toss(0)), "{x}");
        assert!((g.blob.vel.x - LAUNCH.x).abs() < 40.0, "{:?}", g.blob);
    }
}

#[test]
fn a_charge_goes_through_sand_clay_and_cracked_rock() {
    static HORNS: Level = Level {
        start: Vec2::new(100.0, 500.0),
        critters: &[Vec2::new(900.0, 500.0)],
        dinos: &[Dino {
            at: Vec2::new(200.0, 300.0),
            right: true,
            trick: Trick::Charge(&[Vec2::new(200.0, 300.0), Vec2::new(800.0, 250.0)]),
        }],
        // Down to the tunnel's floor: any lower would leave a pit.
        clay: &[(Vec2::new(450.0, 256.0), Vec2::new(450.0, 340.0), 24.0)],
        cracked: &[(Vec2::new(600.0, 248.0), Vec2::new(600.0, 340.0), 12.0)],
        ..Level::EMPTY
    };
    let mut g = Game::new(&HORNS);
    dig_out(&mut g, &HORNS.dinos[0]);
    let events = watch(&mut g, 300);
    assert!(events.contains(&Event::Melt(0)) && events.contains(&Event::Smash(0)));
    assert_eq!(g.dinos[0].pos(), Vec2::new(800.0, 250.0));
    g.blob = Body::at(Vec2::new(300.0, 280.0));
    g.blob.grow_to = FULL_R;
    wait(&mut g, 500);
    assert!(g.blob.pos.x > 740.0, "{:?}", g.blob);
}
