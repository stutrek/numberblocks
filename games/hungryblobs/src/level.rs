//! What a level is made of, and every level, in order.

use bevy::math::{Vec2, vec2};

use crate::physics::{HUNGRY_R, Trampoline};
use crate::sand::{Capsule, Grid, Ground, WORLD, capsule};

#[derive(Clone, Copy)]
pub struct Level {
    /// Never shown. Progress is saved under it, so it can't change.
    pub name: &'static str,
    /// Where the blob starts, in a hollow.
    pub start: Vec2,
    pub critters: &'static [Vec2],
    /// Which critters are in helium balloons, by their place in `critters`.
    pub balloons: &'static [usize],
    pub rocks: &'static [Capsule],
    /// Rock that a big blob or a falling boulder can smash.
    pub cracked: &'static [Capsule],
    pub trampolines: &'static [Trampoline],
    /// Where sleepy boulders start.
    pub boulders: &'static [Vec2],
    /// Caves that are there from the start.
    pub caves: &'static [Capsule],
    /// The rub the hint hand shows.
    pub hint: (Vec2, Vec2),
}

pub const BOULDER_R: f32 = 30.0;

pub static LEVELS: [Level; 16] = [
    // A gentle zigzag of critters down to the right. A rock sits on the
    // straight line between the first two, so the player learns to go around:
    // over the top, or underneath once the blob is up against it.
    Level {
        name: "First Roll",
        start: vec2(170.0, 520.0),
        critters: &[vec2(350.0, 420.0), vec2(590.0, 290.0), vec2(800.0, 140.0)],
        balloons: &[],
        rocks: &[(vec2(430.0, 352.0), vec2(480.0, 334.0), 20.0)],
        cracked: &[],
        trampolines: &[],
        boulders: &[],
        caves: &[],
        hint: (vec2(190.0, 510.0), vec2(350.0, 420.0)),
    },
    // Pebbles on every straight line between critters: weave between them.
    Level {
        name: "Pebbles",
        start: vec2(110.0, 540.0),
        critters: &[vec2(360.0, 380.0), vec2(580.0, 250.0), vec2(810.0, 125.0)],
        balloons: &[],
        rocks: &[
            (vec2(235.0, 455.0), vec2(235.0, 455.0), 16.0),
            (vec2(460.0, 340.0), vec2(460.0, 340.0), 16.0),
            (vec2(690.0, 215.0), vec2(690.0, 215.0), 16.0),
            (vec2(300.0, 250.0), vec2(300.0, 250.0), 18.0),
            (vec2(490.0, 490.0), vec2(490.0, 490.0), 20.0),
            (vec2(650.0, 420.0), vec2(650.0, 420.0), 16.0),
            (vec2(850.0, 330.0), vec2(850.0, 330.0), 22.0),
            (vec2(130.0, 310.0), vec2(130.0, 310.0), 20.0),
            (vec2(430.0, 130.0), vec2(430.0, 130.0), 18.0),
            (vec2(790.0, 520.0), vec2(790.0, 520.0), 18.0),
        ],
        cracked: &[],
        trampolines: &[],
        boulders: &[],
        caves: &[],
        hint: (vec2(120.0, 520.0), vec2(260.0, 500.0)),
    },
    // Three sloping shelves, back and forth all the way down.
    Level {
        name: "Zigzag",
        start: vec2(110.0, 545.0),
        critters: &[vec2(720.0, 340.0), vec2(230.0, 200.0), vec2(800.0, 85.0)],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 460.0), vec2(620.0, 390.0), 14.0),
            (vec2(960.0, 310.0), vec2(390.0, 241.0), 14.0),
            (vec2(0.0, 195.0), vec2(600.0, 100.0), 14.0),
        ],
        cracked: &[],
        trampolines: &[],
        boulders: &[],
        caves: &[],
        hint: (vec2(120.0, 535.0), vec2(300.0, 475.0)),
    },
    // Dig straight down onto a trampoline, which throws the blob through a
    // cave to a critter higher than it started. Falling short rolls it back
    // onto the trampoline for another go.
    Level {
        name: "Boing",
        start: vec2(120.0, 400.0),
        critters: &[vec2(105.0, 280.0), vec2(385.0, 455.0), vec2(840.0, 150.0)],
        balloons: &[1],
        rocks: &[],
        cracked: &[],
        trampolines: &[Trampoline {
            at: vec2(140.0, 90.0),
            launch: vec2(300.0, 745.0),
        }],
        boulders: &[],
        caves: &[
            (vec2(145.0, 115.0), vec2(225.0, 290.0), 52.0),
            (vec2(225.0, 290.0), vec2(310.0, 400.0), 52.0),
            (vec2(310.0, 400.0), vec2(365.0, 428.0), 52.0),
            (vec2(365.0, 428.0), vec2(490.0, 398.0), 52.0),
            // Room for a throw from the trampoline's left end.
            (vec2(150.0, 215.0), vec2(235.0, 350.0), 38.0),
            (vec2(235.0, 350.0), vec2(305.0, 420.0), 38.0),
            // The roof is highest where the floor already slopes down to the
            // ledge, so a blob that floated up here rolls on when it's let down.
            (vec2(388.0, 428.0), vec2(388.0, 428.0), 54.0),
            (vec2(490.0, 398.0), vec2(560.0, 352.0), 52.0),
            // A flat place to land.
            (vec2(560.0, 352.0), vec2(720.0, 335.0), 52.0),
        ],
        hint: (vec2(120.0, 380.0), vec2(135.0, 220.0)),
    },
    // Two trampolines throw the blob to and fro, low one way and high the
    // other. One rub starts it, then it's a show.
    Level {
        name: "Ping Pong",
        start: vec2(150.0, 420.0),
        critters: &[vec2(175.0, 350.0), vec2(459.0, 385.0), vec2(453.0, 525.0)],
        balloons: &[1, 2],
        rocks: &[],
        cracked: &[],
        trampolines: &[
            Trampoline {
                at: vec2(200.0, 150.0),
                launch: vec2(360.0, 600.0),
            },
            Trampoline {
                at: vec2(705.0, 150.0),
                launch: vec2(-284.0, 760.0),
            },
        ],
        boulders: &[],
        caves: &[
            (vec2(218.0, 181.0), vec2(290.0, 283.0), 58.0),
            (vec2(290.0, 283.0), vec2(362.0, 349.0), 58.0),
            (vec2(362.0, 349.0), vec2(459.0, 381.0), 58.0),
            (vec2(459.0, 381.0), vec2(553.0, 350.0), 58.0),
            (vec2(553.0, 350.0), vec2(625.0, 284.0), 58.0),
            (vec2(625.0, 284.0), vec2(697.0, 184.0), 58.0),
            (vec2(692.0, 184.0), vec2(635.0, 318.0), 62.0),
            (vec2(635.0, 318.0), vec2(578.0, 416.0), 62.0),
            (vec2(578.0, 416.0), vec2(522.0, 478.0), 62.0),
            (vec2(522.0, 478.0), vec2(453.0, 505.0), 62.0),
            (vec2(453.0, 505.0), vec2(380.0, 475.0), 62.0),
            (vec2(380.0, 475.0), vec2(323.0, 411.0), 62.0),
            (vec2(323.0, 411.0), vec2(266.0, 311.0), 62.0),
            (vec2(266.0, 311.0), vec2(212.0, 183.0), 62.0),
        ],
        hint: (vec2(155.0, 405.0), vec2(205.0, 290.0)),
    },
    // The blob bounces on the spot, and the player digs its way up.
    Level {
        name: "Bounce Up",
        start: vec2(480.0, 250.0),
        critters: &[vec2(480.0, 340.0), vec2(480.0, 420.0), vec2(480.0, 495.0)],
        balloons: &[0, 1, 2],
        rocks: &[],
        cracked: &[],
        trampolines: &[Trampoline {
            at: vec2(480.0, 90.0),
            launch: vec2(0.0, 780.0),
        }],
        boulders: &[],
        caves: &[(vec2(480.0, 110.0), vec2(480.0, 150.0), 40.0)],
        hint: (vec2(480.0, 235.0), vec2(480.0, 150.0)),
    },
    // Two rock floors, each with one gap to find.
    Level {
        name: "Keyhole",
        start: vec2(120.0, 550.0),
        critters: &[vec2(400.0, 460.0), vec2(470.0, 290.0), vec2(300.0, 100.0)],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 440.0), vec2(560.0, 385.0), 14.0),
            (vec2(700.0, 385.0), vec2(960.0, 420.0), 14.0),
            (vec2(0.0, 250.0), vec2(230.0, 215.0), 14.0),
            (vec2(370.0, 215.0), vec2(960.0, 290.0), 14.0),
        ],
        cracked: &[],
        trampolines: &[],
        boulders: &[],
        caves: &[],
        hint: (vec2(135.0, 545.0), vec2(390.0, 465.0)),
    },
    // Rock right across, with a cracked piece in the middle that only a blob
    // that has eaten both critters above can smash.
    Level {
        name: "Smash",
        start: vec2(480.0, 540.0),
        critters: &[vec2(250.0, 460.0), vec2(660.0, 370.0), vec2(480.0, 100.0)],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 320.0), vec2(400.0, 240.0), 18.0),
            (vec2(560.0, 240.0), vec2(960.0, 320.0), 18.0),
        ],
        cracked: &[(vec2(410.0, 238.0), vec2(550.0, 238.0), 18.0)],
        trampolines: &[],
        boulders: &[],
        caves: &[],
        hint: (vec2(460.0, 530.0), vec2(260.0, 460.0)),
    },
    // Three critters make the blob big enough to crash through three cracked
    // floors in one fall.
    Level {
        name: "Crash",
        start: vec2(480.0, 560.0),
        critters: &[
            vec2(260.0, 495.0),
            vec2(480.0, 452.0),
            vec2(700.0, 405.0),
            vec2(480.0, 70.0),
        ],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 370.0), vec2(400.0, 310.0), 14.0),
            (vec2(560.0, 310.0), vec2(960.0, 370.0), 14.0),
            (vec2(0.0, 215.0), vec2(400.0, 215.0), 14.0),
            (vec2(560.0, 215.0), vec2(960.0, 215.0), 14.0),
            (vec2(0.0, 122.0), vec2(400.0, 122.0), 14.0),
            (vec2(560.0, 122.0), vec2(960.0, 122.0), 14.0),
        ],
        cracked: &[
            (vec2(410.0, 308.0), vec2(550.0, 308.0), 14.0),
            (vec2(410.0, 215.0), vec2(550.0, 215.0), 14.0),
            (vec2(410.0, 122.0), vec2(550.0, 122.0), 14.0),
        ],
        trampolines: &[],
        boulders: &[],
        caves: &[
            (vec2(440.0, 262.0), vec2(520.0, 262.0), 34.0),
            (vec2(440.0, 168.0), vec2(520.0, 168.0), 34.0),
            (vec2(425.0, 73.0), vec2(535.0, 73.0), 32.0),
        ],
        hint: (vec2(465.0, 555.0), vec2(275.0, 498.0)),
    },
    // Every critter is under a rock floor, so the blob is too small to smash
    // the cracked piece. The boulder is heavy enough, once it's dug out. It
    // rolls away down the cave below, out of the blob's way.
    Level {
        name: "Sleepy",
        start: vec2(190.0, 540.0),
        critters: &[vec2(470.0, 218.0), vec2(600.0, 180.0), vec2(820.0, 90.0)],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 440.0), vec2(400.0, 400.0), 18.0),
            (vec2(560.0, 400.0), vec2(960.0, 440.0), 18.0),
        ],
        cracked: &[(vec2(410.0, 398.0), vec2(550.0, 398.0), 18.0)],
        trampolines: &[],
        boulders: &[vec2(620.0, 535.0)],
        caves: &[(vec2(480.0, 335.0), vec2(290.0, 270.0), 48.0)],
        hint: (vec2(605.0, 515.0), vec2(490.0, 455.0)),
    },
    // A wall from the floor up. The trampoline throws the blob over it.
    Level {
        name: "Up And Over",
        start: vec2(190.0, 400.0),
        critters: &[vec2(180.0, 285.0), vec2(508.0, 500.0), vec2(860.0, 150.0)],
        balloons: &[1],
        rocks: &[(vec2(480.0, 40.0), vec2(480.0, 400.0), 18.0)],
        cracked: &[],
        trampolines: &[Trampoline {
            at: vec2(200.0, 90.0),
            launch: vec2(330.0, 800.0),
        }],
        boulders: &[],
        caves: &[
            (vec2(205.0, 115.0), vec2(281.0, 267.0), 52.0),
            (vec2(281.0, 267.0), vec2(347.0, 373.0), 52.0),
            (vec2(347.0, 373.0), vec2(413.0, 443.0), 52.0),
            (vec2(413.0, 443.0), vec2(508.0, 480.0), 52.0),
            (vec2(508.0, 480.0), vec2(611.0, 437.0), 52.0),
            (vec2(611.0, 437.0), vec2(680.0, 385.0), 52.0),
            (vec2(680.0, 385.0), vec2(800.0, 370.0), 52.0),
        ],
        hint: (vec2(190.0, 380.0), vec2(195.0, 220.0)),
    },
    // One trampoline throws the blob to the next.
    Level {
        name: "Hop Hop",
        start: vec2(120.0, 300.0),
        critters: &[vec2(343.0, 352.0), vec2(643.0, 505.0), vec2(820.0, 130.0)],
        balloons: &[0, 1],
        rocks: &[],
        cracked: &[],
        trampolines: &[
            Trampoline {
                at: vec2(130.0, 90.0),
                launch: vec2(300.0, 597.0),
            },
            Trampoline {
                at: vec2(430.0, 250.0),
                launch: vec2(300.0, 600.0),
            },
        ],
        boulders: &[],
        caves: &[
            (vec2(140.0, 115.0), vec2(205.0, 226.0), 48.0),
            (vec2(205.0, 226.0), vec2(265.0, 292.0), 48.0),
            (vec2(265.0, 292.0), vec2(343.0, 323.0), 48.0),
            (vec2(343.0, 323.0), vec2(385.0, 315.0), 48.0),
            (vec2(385.0, 315.0), vec2(430.0, 290.0), 48.0),
            (vec2(440.0, 285.0), vec2(503.0, 385.0), 52.0),
            (vec2(503.0, 385.0), vec2(563.0, 451.0), 52.0),
            (vec2(563.0, 451.0), vec2(643.0, 483.0), 52.0),
            (vec2(643.0, 483.0), vec2(713.0, 458.0), 52.0),
            (vec2(713.0, 458.0), vec2(790.0, 392.0), 52.0),
            (vec2(790.0, 392.0), vec2(890.0, 380.0), 52.0),
        ],
        hint: (vec2(120.0, 285.0), vec2(130.0, 170.0)),
    },
    // Eat both critters on the way to the trampoline, and it throws a blob big
    // enough to smash the ceiling.
    Level {
        name: "Snack First",
        start: vec2(110.0, 270.0),
        critters: &[vec2(240.0, 215.0), vec2(360.0, 165.0), vec2(480.0, 470.0)],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 330.0), vec2(400.0, 330.0), 16.0),
            (vec2(560.0, 330.0), vec2(960.0, 330.0), 16.0),
        ],
        cracked: &[(vec2(410.0, 330.0), vec2(550.0, 330.0), 16.0)],
        trampolines: &[Trampoline {
            at: vec2(480.0, 90.0),
            launch: vec2(0.0, 800.0),
        }],
        boulders: &[],
        caves: &[
            (vec2(480.0, 110.0), vec2(480.0, 280.0), 48.0),
            (vec2(480.0, 385.0), vec2(480.0, 470.0), 44.0),
        ],
        hint: (vec2(125.0, 262.0), vec2(235.0, 215.0)),
    },
    // Two cracked floors, and a boulder for each.
    Level {
        name: "Double Trouble",
        start: vec2(110.0, 550.0),
        critters: &[vec2(290.0, 350.0), vec2(420.0, 255.0), vec2(690.0, 110.0)],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 455.0), vec2(220.0, 425.0), 16.0),
            (vec2(360.0, 425.0), vec2(960.0, 500.0), 16.0),
            (vec2(0.0, 240.0), vec2(610.0, 180.0), 16.0),
            (vec2(750.0, 180.0), vec2(960.0, 215.0), 16.0),
        ],
        cracked: &[
            (vec2(230.0, 423.0), vec2(350.0, 423.0), 16.0),
            (vec2(620.0, 180.0), vec2(740.0, 180.0), 16.0),
        ],
        trampolines: &[],
        boulders: &[vec2(480.0, 550.0), vec2(770.0, 335.0)],
        caves: &[
            (vec2(315.0, 370.0), vec2(110.0, 312.0), 46.0),
            (vec2(690.0, 120.0), vec2(860.0, 88.0), 44.0),
        ],
        hint: (vec2(465.0, 535.0), vec2(310.0, 475.0)),
    },
    // The trampoline throws the boulder through the cracked wall, then the blob
    // follows it.
    Level {
        name: "Cannonball",
        start: vec2(270.0, 490.0),
        critters: &[vec2(270.0, 390.0), vec2(650.0, 300.0), vec2(640.0, 82.0)],
        balloons: &[],
        rocks: &[
            (vec2(520.0, 410.0), vec2(520.0, 620.0), 16.0),
            (vec2(520.0, 40.0), vec2(520.0, 232.0), 16.0),
        ],
        cracked: &[(vec2(520.0, 244.0), vec2(520.0, 400.0), 16.0)],
        trampolines: &[Trampoline {
            at: vec2(170.0, 90.0),
            launch: vec2(420.0, 620.0),
        }],
        boulders: &[vec2(110.0, 440.0)],
        caves: &[
            (vec2(180.0, 115.0), vec2(274.0, 228.0), 52.0),
            (vec2(274.0, 228.0), vec2(358.0, 298.0), 52.0),
            (vec2(358.0, 298.0), vec2(442.0, 332.0), 52.0),
            (vec2(442.0, 332.0), vec2(480.0, 336.0), 52.0),
            (vec2(480.0, 336.0), vec2(560.0, 320.0), 52.0),
            (vec2(560.0, 320.0), vec2(640.0, 285.0), 52.0),
            (vec2(640.0, 285.0), vec2(830.0, 165.0), 52.0),
        ],
        hint: (vec2(110.0, 425.0), vec2(150.0, 200.0)),
    },
    // Everything at once: the boulder opens the floor, three critters make the
    // blob big, and the trampoline throws it through the wall.
    Level {
        name: "Grand Finale",
        start: vec2(110.0, 555.0),
        critters: &[
            vec2(205.0, 245.0),
            vec2(285.0, 220.0),
            vec2(350.0, 165.0),
            vec2(825.0, 325.0),
        ],
        balloons: &[],
        rocks: &[
            (vec2(0.0, 455.0), vec2(200.0, 427.0), 14.0),
            (vec2(340.0, 427.0), vec2(600.0, 480.0), 14.0),
            (vec2(600.0, 465.0), vec2(600.0, 620.0), 14.0),
            (vec2(600.0, 40.0), vec2(600.0, 278.0), 14.0),
        ],
        cracked: &[
            (vec2(210.0, 425.0), vec2(330.0, 425.0), 14.0),
            (vec2(600.0, 290.0), vec2(600.0, 453.0), 14.0),
        ],
        trampolines: &[Trampoline {
            at: vec2(420.0, 90.0),
            launch: vec2(300.0, 740.0),
        }],
        boulders: &[vec2(340.0, 545.0)],
        caves: &[
            (vec2(305.0, 372.0), vec2(95.0, 300.0), 46.0),
            (vec2(430.0, 115.0), vec2(500.0, 263.0), 56.0),
            (vec2(500.0, 263.0), vec2(560.0, 354.0), 56.0),
            (vec2(560.0, 354.0), vec2(600.0, 394.0), 56.0),
            (vec2(600.0, 394.0), vec2(679.0, 426.0), 56.0),
            // Downhill from the wall, for a blob that only just gets through.
            (vec2(600.0, 385.0), vec2(760.0, 372.0), 52.0),
            (vec2(679.0, 426.0), vec2(760.0, 400.0), 56.0),
            (vec2(760.0, 400.0), vec2(830.0, 330.0), 56.0),
        ],
        hint: (vec2(325.0, 530.0), vec2(275.0, 475.0)),
    },
];

/// The hollows things start in fit snugly. Being smaller than a rub matters:
/// from a roomy one, a rub that's a little high leaves a lip that keeps the
/// blob in.
const BLOB_HOLLOW: f32 = HUNGRY_R + 2.0;
const CRITTER_HOLLOW: f32 = 31.0;

/// How thick the rock at each side is.
pub const WALL: f32 = 14.0;

/// How far above the sand's wavy top `p` is.
fn above_top(p: Vec2) -> f32 {
    p.y - (606.0 + 8.0 * (p.x / 80.0).sin())
}

/// The ground before anything was hollowed out, to draw behind the sand.
pub fn backdrop() -> Grid {
    Grid::new(above_top)
}

impl Level {
    pub fn ground(&self) -> Ground {
        let round = |c: &Vec2, r: f32| (*c, *c, r);
        let holes: Vec<Capsule> = self
            .critters
            .iter()
            .map(|c| round(c, CRITTER_HOLLOW))
            .chain([round(&self.start, BLOB_HOLLOW)])
            // A snug fit, so a boulder stays asleep until it's dug out.
            .chain(self.boulders.iter().map(|c| round(c, BOULDER_R)))
            .chain(self.caves.iter().copied())
            .collect();
        let sand = Grid::new(|p| {
            holes
                .iter()
                .map(|&(a, b, r)| -capsule(p, a, b, r))
                .fold(above_top(p), f32::max)
        });
        // Rock also walls in the sides and the bottom, so nothing gets out.
        let frame = [
            (Vec2::ZERO, vec2(0.0, WORLD.y), WALL),
            (vec2(WORLD.x, 0.0), WORLD, WALL),
            (Vec2::ZERO, vec2(WORLD.x, 0.0), 40.0),
        ];
        let rock = Grid::new(|p| {
            self.rocks
                .iter()
                .chain(&frame)
                .map(|&(a, b, r)| capsule(p, a, b, r))
                .fold(f32::MAX, f32::min)
        });
        let mut ground = Ground::new(sand, rock);
        ground.cracked = self.cracked.iter().map(|&c| (c, true)).collect();
        ground
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_differ() {
        for (i, l) in LEVELS.iter().enumerate() {
            assert!(LEVELS[..i].iter().all(|k| k.name != l.name), "{}", l.name);
        }
    }

    #[test]
    fn nothing_starts_in_rock_or_off_the_edge() {
        for l in &LEVELS {
            let ground = l.ground();
            let room = l
                .critters
                .iter()
                .map(|&c| (c, crate::game::CRITTER_R))
                .chain([(l.start, HUNGRY_R)])
                .chain(l.boulders.iter().map(|&b| (b, BOULDER_R)));
            for (c, r) in room {
                assert!(above_top(c) < -r, "{}: {c} pokes out of the top", l.name);
                for i in 0..16 {
                    let p = c + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8) * r;
                    assert!(!ground.is_rock(p), "{}: {c} is in rock", l.name);
                }
            }
        }
    }
}
