//! Every level, in order. The menu shows sixteen to a page.

use bevy::math::vec2;

use crate::dino::{Dino, Trick};
use crate::level::Level;
use crate::physics::Trampoline;

pub static LEVELS: [Level; 84] = [
    // A gentle zigzag of critters down to the right. A rock sits on the
    // straight line between the first two, so the player learns to go around:
    // over the top, or underneath once the blob is up against it.
    Level {
        name: "First Roll",
        start: vec2(170.0, 520.0),
        critters: &[vec2(350.0, 420.0), vec2(590.0, 290.0), vec2(800.0, 140.0)],
        rocks: &[(vec2(430.0, 352.0), vec2(480.0, 334.0), 20.0)],
        hint: (vec2(190.0, 510.0), vec2(350.0, 420.0)),
        ..Level::EMPTY
    },
    // Pebbles on every straight line between critters: weave between them.
    Level {
        name: "Pebbles",
        start: vec2(110.0, 540.0),
        critters: &[vec2(360.0, 380.0), vec2(580.0, 250.0), vec2(810.0, 125.0)],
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
        hint: (vec2(120.0, 520.0), vec2(260.0, 500.0)),
        ..Level::EMPTY
    },
    // Three sloping shelves, back and forth all the way down.
    Level {
        name: "Zigzag",
        start: vec2(110.0, 545.0),
        critters: &[vec2(720.0, 340.0), vec2(230.0, 200.0), vec2(800.0, 85.0)],
        rocks: &[
            (vec2(0.0, 460.0), vec2(620.0, 390.0), 14.0),
            (vec2(960.0, 310.0), vec2(390.0, 241.0), 14.0),
            (vec2(0.0, 195.0), vec2(600.0, 100.0), 14.0),
        ],
        hint: (vec2(120.0, 535.0), vec2(300.0, 475.0)),
        ..Level::EMPTY
    },
    // Dig straight down onto a trampoline, which throws the blob through a
    // cave to a critter higher than it started. Falling short rolls it back
    // onto the trampoline for another go.
    Level {
        name: "Boing",
        start: vec2(120.0, 400.0),
        critters: &[vec2(105.0, 280.0), vec2(385.0, 455.0), vec2(840.0, 150.0)],
        balloons: &[1],
        trampolines: &[Trampoline {
            at: vec2(140.0, 90.0),
            launch: vec2(300.0, 745.0),
        }],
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
        ..Level::EMPTY
    },
    // Two trampolines throw the blob to and fro, low one way and high the
    // other. One rub starts it, then it's a show.
    Level {
        name: "Ping Pong",
        start: vec2(150.0, 420.0),
        critters: &[vec2(175.0, 350.0), vec2(459.0, 385.0), vec2(453.0, 525.0)],
        balloons: &[1, 2],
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
        ..Level::EMPTY
    },
    // The blob bounces on the spot, and the player digs its way up.
    Level {
        name: "Bounce Up",
        start: vec2(480.0, 250.0),
        critters: &[vec2(480.0, 340.0), vec2(480.0, 420.0), vec2(480.0, 495.0)],
        balloons: &[0, 1, 2],
        trampolines: &[Trampoline {
            at: vec2(480.0, 90.0),
            launch: vec2(0.0, 780.0),
        }],
        caves: &[(vec2(480.0, 110.0), vec2(480.0, 150.0), 40.0)],
        hint: (vec2(480.0, 235.0), vec2(480.0, 150.0)),
        ..Level::EMPTY
    },
    // Two rock floors, each with one gap to find.
    Level {
        name: "Keyhole",
        start: vec2(120.0, 550.0),
        critters: &[vec2(400.0, 460.0), vec2(470.0, 290.0), vec2(300.0, 100.0)],
        rocks: &[
            (vec2(0.0, 440.0), vec2(560.0, 385.0), 14.0),
            (vec2(700.0, 385.0), vec2(960.0, 420.0), 14.0),
            (vec2(0.0, 250.0), vec2(230.0, 215.0), 14.0),
            (vec2(370.0, 215.0), vec2(960.0, 290.0), 14.0),
        ],
        hint: (vec2(135.0, 545.0), vec2(390.0, 465.0)),
        ..Level::EMPTY
    },
    // Rock right across, with a cracked piece in the middle that only a blob
    // that has eaten both critters above can smash.
    Level {
        name: "Smash",
        start: vec2(480.0, 540.0),
        critters: &[vec2(250.0, 460.0), vec2(660.0, 370.0), vec2(480.0, 100.0)],
        rocks: &[
            (vec2(0.0, 320.0), vec2(400.0, 240.0), 18.0),
            (vec2(560.0, 240.0), vec2(960.0, 320.0), 18.0),
        ],
        cracked: &[(vec2(410.0, 238.0), vec2(550.0, 238.0), 18.0)],
        hint: (vec2(460.0, 530.0), vec2(260.0, 460.0)),
        ..Level::EMPTY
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
        caves: &[
            (vec2(440.0, 262.0), vec2(520.0, 262.0), 34.0),
            (vec2(440.0, 168.0), vec2(520.0, 168.0), 34.0),
            (vec2(425.0, 73.0), vec2(535.0, 73.0), 32.0),
        ],
        hint: (vec2(465.0, 555.0), vec2(275.0, 498.0)),
        ..Level::EMPTY
    },
    // Every critter is under a rock floor, so the blob is too small to smash
    // the cracked piece. The boulder is heavy enough, once it's dug out. It
    // rolls away down the cave below, out of the blob's way.
    Level {
        name: "Sleepy",
        start: vec2(190.0, 540.0),
        critters: &[vec2(470.0, 218.0), vec2(600.0, 180.0), vec2(820.0, 90.0)],
        rocks: &[
            (vec2(0.0, 440.0), vec2(400.0, 400.0), 18.0),
            (vec2(560.0, 400.0), vec2(960.0, 440.0), 18.0),
        ],
        cracked: &[(vec2(410.0, 398.0), vec2(550.0, 398.0), 18.0)],
        boulders: &[vec2(620.0, 535.0)],
        caves: &[(vec2(480.0, 335.0), vec2(290.0, 270.0), 48.0)],
        hint: (vec2(605.0, 515.0), vec2(490.0, 455.0)),
        ..Level::EMPTY
    },
    // A wall from the floor up. The trampoline throws the blob over it.
    Level {
        name: "Up And Over",
        start: vec2(190.0, 400.0),
        critters: &[vec2(180.0, 285.0), vec2(508.0, 500.0), vec2(860.0, 150.0)],
        balloons: &[1],
        rocks: &[(vec2(480.0, 40.0), vec2(480.0, 400.0), 18.0)],
        trampolines: &[Trampoline {
            at: vec2(200.0, 90.0),
            launch: vec2(330.0, 800.0),
        }],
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
        ..Level::EMPTY
    },
    // One trampoline throws the blob to the next.
    Level {
        name: "Hop Hop",
        start: vec2(120.0, 300.0),
        critters: &[vec2(343.0, 352.0), vec2(643.0, 505.0), vec2(820.0, 130.0)],
        balloons: &[0, 1],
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
        ..Level::EMPTY
    },
    // Eat both critters on the way to the trampoline, and it throws a blob big
    // enough to smash the ceiling.
    Level {
        name: "Snack First",
        start: vec2(110.0, 270.0),
        critters: &[vec2(240.0, 215.0), vec2(360.0, 165.0), vec2(480.0, 470.0)],
        rocks: &[
            (vec2(0.0, 330.0), vec2(400.0, 330.0), 16.0),
            (vec2(560.0, 330.0), vec2(960.0, 330.0), 16.0),
        ],
        cracked: &[(vec2(410.0, 330.0), vec2(550.0, 330.0), 16.0)],
        trampolines: &[Trampoline {
            at: vec2(480.0, 90.0),
            launch: vec2(0.0, 800.0),
        }],
        caves: &[
            (vec2(480.0, 110.0), vec2(480.0, 280.0), 48.0),
            (vec2(480.0, 385.0), vec2(480.0, 470.0), 44.0),
        ],
        hint: (vec2(125.0, 262.0), vec2(235.0, 215.0)),
        ..Level::EMPTY
    },
    // Two cracked floors, and a boulder for each.
    Level {
        name: "Double Trouble",
        start: vec2(110.0, 550.0),
        critters: &[vec2(290.0, 350.0), vec2(420.0, 255.0), vec2(690.0, 110.0)],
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
        boulders: &[vec2(480.0, 550.0), vec2(770.0, 335.0)],
        caves: &[
            (vec2(315.0, 370.0), vec2(110.0, 312.0), 46.0),
            (vec2(690.0, 120.0), vec2(860.0, 88.0), 44.0),
        ],
        hint: (vec2(465.0, 535.0), vec2(310.0, 475.0)),
        ..Level::EMPTY
    },
    // The trampoline throws the boulder through the cracked wall, then the blob
    // follows it.
    Level {
        name: "Cannonball",
        start: vec2(270.0, 490.0),
        critters: &[vec2(270.0, 390.0), vec2(650.0, 300.0), vec2(640.0, 82.0)],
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
        ..Level::EMPTY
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
        ..Level::EMPTY
    },
    // The blob is at the bottom, so bring the critters to it: dig under one and
    // it falls.
    Level {
        name: "Rain",
        start: vec2(480.0, 110.0),
        critters: &[vec2(480.0, 450.0), vec2(270.0, 400.0), vec2(690.0, 400.0)],
        hint: (vec2(480.0, 450.0), vec2(480.0, 120.0)),
        ..Level::EMPTY
    },
    // Two rock walls guide whatever falls between them to the blob.
    Level {
        name: "Funnel",
        start: vec2(480.0, 100.0),
        critters: &[vec2(480.0, 430.0), vec2(200.0, 510.0), vec2(760.0, 510.0)],
        rocks: &[
            (vec2(290.0, 330.0), vec2(425.0, 70.0), 14.0),
            (vec2(670.0, 330.0), vec2(535.0, 70.0), 14.0),
        ],
        hint: (vec2(480.0, 430.0), vec2(480.0, 110.0)),
        ..Level::EMPTY
    },
    // One little rub, and a long ride to a heap of critters.
    Level {
        name: "Big Slide",
        start: vec2(110.0, 540.0),
        critters: &[vec2(330.0, 390.0), vec2(560.0, 270.0), vec2(780.0, 130.0)],
        caves: &[
            (vec2(200.0, 470.0), vec2(330.0, 400.0), 44.0),
            (vec2(330.0, 400.0), vec2(560.0, 290.0), 44.0),
            (vec2(560.0, 290.0), vec2(700.0, 190.0), 44.0),
            (vec2(700.0, 190.0), vec2(860.0, 110.0), 44.0),
        ],
        hint: (vec2(110.0, 540.0), vec2(190.0, 490.0)),
        ..Level::EMPTY
    },
    // The blob is down a well. Let the pool out, and the water lifts it to the
    // critters.
    Level {
        name: "High Tide",
        start: vec2(640.0, 105.0),
        critters: &[vec2(790.0, 345.0), vec2(880.0, 330.0)],
        rocks: &[
            (vec2(590.0, 60.0), vec2(590.0, 330.0), 12.0),
            (vec2(700.0, 60.0), vec2(700.0, 285.0), 12.0),
            (vec2(700.0, 285.0), vec2(960.0, 275.0), 12.0),
        ],
        water: &[(vec2(0.0, 0.0), vec2(520.0, 560.0))],
        caves: &[
            (vec2(160.0, 470.0), vec2(400.0, 470.0), 92.0),
            (vec2(645.0, 130.0), vec2(645.0, 400.0), 42.0),
            (vec2(645.0, 400.0), vec2(860.0, 350.0), 50.0),
        ],
        hint: (vec2(430.0, 440.0), vec2(620.0, 390.0)),
        ..Level::EMPTY
    },
    // A slide with sand stuck in it in two places.
    Level {
        name: "Plugs",
        start: vec2(110.0, 540.0),
        critters: &[vec2(290.0, 420.0), vec2(570.0, 285.0), vec2(800.0, 130.0)],
        caves: &[
            (vec2(200.0, 470.0), vec2(300.0, 430.0), 42.0),
            (vec2(400.0, 380.0), vec2(585.0, 300.0), 42.0),
            (vec2(700.0, 235.0), vec2(850.0, 110.0), 42.0),
        ],
        hint: (vec2(110.0, 540.0), vec2(200.0, 490.0)),
        ..Level::EMPTY
    },
    // A rock umbrella keeps critters off the blob: bring them in from the sides.
    Level {
        name: "Umbrella",
        start: vec2(480.0, 190.0),
        critters: &[vec2(480.0, 480.0), vec2(250.0, 500.0), vec2(710.0, 500.0)],
        rocks: &[
            (vec2(290.0, 310.0), vec2(370.0, 370.0), 14.0),
            (vec2(370.0, 370.0), vec2(480.0, 395.0), 14.0),
            (vec2(480.0, 395.0), vec2(590.0, 370.0), 14.0),
            (vec2(590.0, 370.0), vec2(670.0, 310.0), 14.0),
        ],
        hint: (vec2(250.0, 500.0), vec2(225.0, 290.0)),
        ..Level::EMPTY
    },
    // The blob's shelf and the critter's pit share a pointed roof. Flood them from
    // below, and both float up to its tip.
    Level {
        name: "Bubble Up",
        start: vec2(385.0, 235.0),
        critters: &[vec2(600.0, 165.0)],
        rocks: &[
            (vec2(345.0, 290.0), vec2(480.0, 420.0), 12.0),
            (vec2(480.0, 420.0), vec2(655.0, 290.0), 12.0),
            (vec2(655.0, 290.0), vec2(655.0, 215.0), 12.0),
        ],
        caves: &[
            (vec2(385.0, 250.0), vec2(480.0, 360.0), 42.0),
            (vec2(480.0, 360.0), vec2(600.0, 250.0), 42.0),
            (vec2(600.0, 250.0), vec2(600.0, 170.0), 42.0),
            (vec2(570.0, 500.0), vec2(880.0, 500.0), 78.0),
        ],
        water: &[(vec2(480.0, 400.0), vec2(960.0, 572.0))],
        hint: (vec2(880.0, 460.0), vec2(880.0, 200.0)),
        ..Level::EMPTY
    },
    // A face: two eyes, and a smile that catches everything.
    Level {
        name: "Smiley",
        start: vec2(480.0, 545.0),
        critters: &[vec2(480.0, 240.0), vec2(230.0, 440.0), vec2(730.0, 440.0)],
        rocks: &[
            (vec2(360.0, 420.0), vec2(360.0, 420.0), 26.0),
            (vec2(600.0, 420.0), vec2(600.0, 420.0), 26.0),
            (vec2(330.0, 260.0), vec2(390.0, 200.0), 14.0),
            (vec2(390.0, 200.0), vec2(480.0, 178.0), 14.0),
            (vec2(480.0, 178.0), vec2(570.0, 200.0), 14.0),
            (vec2(570.0, 200.0), vec2(630.0, 260.0), 14.0),
        ],
        hint: (vec2(480.0, 545.0), vec2(480.0, 250.0)),
        ..Level::EMPTY
    },
    // Rock icicles hang from the top, each lower than the last. Go under them.
    Level {
        name: "Icicles",
        start: vec2(130.0, 545.0),
        critters: &[vec2(350.0, 350.0), vec2(560.0, 235.0), vec2(810.0, 110.0)],
        rocks: &[
            (vec2(260.0, 620.0), vec2(260.0, 440.0), 14.0),
            (vec2(460.0, 620.0), vec2(460.0, 345.0), 14.0),
            (vec2(660.0, 620.0), vec2(660.0, 245.0), 14.0),
        ],
        hint: (vec2(130.0, 545.0), vec2(215.0, 380.0)),
        ..Level::EMPTY
    },
    // Fingers can't dig clay, but water can.
    Level {
        name: "Mud Pie",
        start: vec2(508.0, 352.0),
        critters: &[vec2(710.0, 240.0), vec2(860.0, 130.0)],
        rocks: &[
            (vec2(0.0, 395.0), vec2(580.0, 293.0), 14.0),
            (vec2(0.0, 520.0), vec2(560.0, 420.0), 14.0),
        ],
        clay: &[(vec2(570.0, 340.0), vec2(570.0, 408.0), 24.0)],
        caves: &[
            (vec2(110.0, 435.0), vec2(575.0, 353.0), 40.0),
            (vec2(700.0, 500.0), vec2(790.0, 500.0), 52.0),
        ],
        water: &[(vec2(650.0, 0.0), vec2(960.0, 535.0))],
        hint: (vec2(700.0, 490.0), vec2(620.0, 380.0)),
        ..Level::EMPTY
    },
    // Rock fences stand in a row, each lower than the last. Go over them.
    Level {
        name: "Fences",
        start: vec2(110.0, 545.0),
        critters: &[vec2(330.0, 410.0), vec2(560.0, 300.0), vec2(800.0, 120.0)],
        rocks: &[
            (vec2(230.0, 40.0), vec2(230.0, 400.0), 14.0),
            (vec2(450.0, 40.0), vec2(450.0, 290.0), 14.0),
            (vec2(670.0, 40.0), vec2(670.0, 175.0), 14.0),
        ],
        hint: (vec2(110.0, 545.0), vec2(330.0, 440.0)),
        ..Level::EMPTY
    },
    // Down the stairs, one step at a time.
    Level {
        name: "Stairs",
        start: vec2(110.0, 545.0),
        critters: &[vec2(330.0, 420.0), vec2(530.0, 320.0), vec2(820.0, 110.0)],
        rocks: &[
            (vec2(60.0, 460.0), vec2(200.0, 435.0), 14.0),
            (vec2(200.0, 435.0), vec2(200.0, 350.0), 14.0),
            (vec2(200.0, 350.0), vec2(400.0, 320.0), 14.0),
            (vec2(400.0, 320.0), vec2(400.0, 245.0), 14.0),
            (vec2(400.0, 245.0), vec2(600.0, 215.0), 14.0),
            (vec2(600.0, 215.0), vec2(600.0, 145.0), 14.0),
            (vec2(600.0, 145.0), vec2(740.0, 125.0), 14.0),
            (vec2(740.0, 125.0), vec2(740.0, 60.0), 14.0),
        ],
        hint: (vec2(110.0, 545.0), vec2(330.0, 430.0)),
        ..Level::EMPTY
    },
    // Everything floats but the stone. It sinks, breaks the plug, and the blob goes
    // down the drain.
    Level {
        name: "Plop",
        start: vec2(380.0, 330.0),
        critters: &[vec2(640.0, 160.0), vec2(845.0, 142.0)],
        rocks: &[
            (vec2(290.0, 430.0), vec2(290.0, 280.0), 14.0),
            (vec2(290.0, 280.0), vec2(430.0, 250.0), 14.0),
            (vec2(530.0, 250.0), vec2(670.0, 280.0), 14.0),
            (vec2(670.0, 280.0), vec2(670.0, 430.0), 14.0),
        ],
        cracked: &[(vec2(436.0, 250.0), vec2(524.0, 250.0), 14.0)],
        boulders: &[vec2(480.0, 505.0)],
        caves: &[
            (vec2(355.0, 350.0), vec2(480.0, 325.0), 52.0),
            (vec2(480.0, 325.0), vec2(605.0, 350.0), 52.0),
            (vec2(480.0, 200.0), vec2(480.0, 92.0), 48.0),
            (vec2(480.0, 205.0), vec2(860.0, 172.0), 60.0),
        ],
        water: &[
            (vec2(300.0, 268.0), vec2(660.0, 335.0)),
            (vec2(400.0, 0.0), vec2(960.0, 185.0)),
        ],
        hint: (vec2(480.0, 500.0), vec2(480.0, 400.0)),
        ..Level::EMPTY
    },
    // One rub, and the blob bounces down between the pins.
    Level {
        name: "Pinball",
        start: vec2(480.0, 545.0),
        critters: &[vec2(300.0, 230.0), vec2(480.0, 230.0), vec2(660.0, 230.0)],
        rocks: &[
            (vec2(455.0, 380.0), vec2(455.0, 380.0), 14.0),
            (vec2(360.0, 330.0), vec2(360.0, 330.0), 14.0),
            (vec2(600.0, 330.0), vec2(600.0, 330.0), 14.0),
            (vec2(420.0, 260.0), vec2(420.0, 260.0), 14.0),
            (vec2(540.0, 260.0), vec2(540.0, 260.0), 14.0),
            (vec2(250.0, 210.0), vec2(480.0, 80.0), 14.0),
            (vec2(480.0, 80.0), vec2(710.0, 210.0), 14.0),
        ],
        caves: &[
            (vec2(400.0, 420.0), vec2(560.0, 420.0), 60.0),
            (vec2(330.0, 340.0), vec2(630.0, 340.0), 70.0),
            (vec2(320.0, 270.0), vec2(640.0, 270.0), 70.0),
            (vec2(360.0, 220.0), vec2(600.0, 220.0), 60.0),
            (vec2(430.0, 160.0), vec2(530.0, 160.0), 50.0),
        ],
        hint: (vec2(480.0, 545.0), vec2(470.0, 440.0)),
        ..Level::EMPTY
    },
    // Everything runs down through the narrow middle.
    Level {
        name: "Hourglass",
        start: vec2(480.0, 540.0),
        critters: &[vec2(480.0, 110.0), vec2(270.0, 520.0), vec2(690.0, 520.0)],
        rocks: &[
            (vec2(170.0, 470.0), vec2(425.0, 300.0), 14.0),
            (vec2(425.0, 300.0), vec2(250.0, 120.0), 14.0),
            (vec2(790.0, 470.0), vec2(535.0, 300.0), 14.0),
            (vec2(535.0, 300.0), vec2(710.0, 120.0), 14.0),
        ],
        hint: (vec2(480.0, 540.0), vec2(480.0, 110.0)),
        ..Level::EMPTY
    },
    // The blob sits on a plug of clay. Wash it away.
    Level {
        name: "Mud Bath",
        start: vec2(480.0, 380.0),
        critters: &[vec2(480.0, 200.0), vec2(760.0, 95.0)],
        rocks: &[
            (vec2(230.0, 470.0), vec2(405.0, 335.0), 14.0),
            (vec2(730.0, 470.0), vec2(555.0, 335.0), 14.0),
        ],
        clay: &[(vec2(425.0, 332.0), vec2(535.0, 332.0), 22.0)],
        caves: &[
            (vec2(480.0, 275.0), vec2(480.0, 200.0), 46.0),
            (vec2(480.0, 200.0), vec2(770.0, 90.0), 46.0),
            (vec2(190.0, 535.0), vec2(300.0, 535.0), 44.0),
        ],
        water: &[(vec2(100.0, 400.0), vec2(400.0, 560.0))],
        hint: (vec2(310.0, 520.0), vec2(440.0, 400.0)),
        ..Level::EMPTY
    },
    // The blob sits in a boat. The last critter has to come over the mast.
    Level {
        name: "Boat",
        start: vec2(400.0, 225.0),
        critters: &[vec2(300.0, 440.0), vec2(150.0, 520.0), vec2(640.0, 530.0)],
        rocks: &[
            (vec2(200.0, 280.0), vec2(310.0, 160.0), 16.0),
            (vec2(310.0, 160.0), vec2(650.0, 160.0), 16.0),
            (vec2(650.0, 160.0), vec2(760.0, 280.0), 16.0),
            (vec2(490.0, 170.0), vec2(490.0, 400.0), 10.0),
        ],
        hint: (vec2(300.0, 440.0), vec2(395.0, 235.0)),
        ..Level::EMPTY
    },
    // Into a heart of rock, through the dip in the top.
    Level {
        name: "Heart",
        start: vec2(480.0, 240.0),
        critters: &[vec2(480.0, 545.0), vec2(230.0, 555.0), vec2(730.0, 555.0)],
        rocks: &[
            (vec2(480.0, 170.0), vec2(300.0, 340.0), 14.0),
            (vec2(300.0, 340.0), vec2(285.0, 400.0), 14.0),
            (vec2(285.0, 400.0), vec2(330.0, 435.0), 14.0),
            (vec2(330.0, 435.0), vec2(400.0, 415.0), 14.0),
            (vec2(480.0, 170.0), vec2(660.0, 340.0), 14.0),
            (vec2(660.0, 340.0), vec2(675.0, 400.0), 14.0),
            (vec2(675.0, 400.0), vec2(630.0, 435.0), 14.0),
            (vec2(630.0, 435.0), vec2(560.0, 415.0), 14.0),
        ],
        hint: (vec2(480.0, 545.0), vec2(480.0, 250.0)),
        ..Level::EMPTY
    },
    // A door on the left, a door on the right, and a critter under it all.
    Level {
        name: "Three Doors",
        start: vec2(480.0, 550.0),
        critters: &[vec2(250.0, 440.0), vec2(720.0, 330.0), vec2(480.0, 80.0)],
        rocks: &[
            (vec2(230.0, 395.0), vec2(960.0, 470.0), 14.0),
            (vec2(0.0, 275.0), vec2(730.0, 200.0), 14.0),
        ],
        hint: (vec2(480.0, 550.0), vec2(250.0, 470.0)),
        ..Level::EMPTY
    },
    // Tap the worm, and it digs through the clay to the blob.
    Level {
        name: "Wake Up",
        start: vec2(240.0, 392.0),
        critters: &[vec2(600.0, 235.0), vec2(870.0, 95.0)],
        rocks: &[
            (vec2(0.0, 385.0), vec2(285.0, 340.0), 12.0),
            (vec2(0.0, 500.0), vec2(320.0, 470.0), 12.0),
        ],
        clay: &[(vec2(325.0, 350.0), vec2(325.0, 455.0), 24.0)],
        caves: &[
            (vec2(110.0, 425.0), vec2(250.0, 408.0), 36.0),
            (vec2(820.0, 105.0), vec2(880.0, 92.0), 42.0),
        ],
        worms: &[&[
            vec2(860.0, 95.0),
            vec2(790.0, 125.0),
            vec2(600.0, 245.0),
            vec2(400.0, 345.0),
            vec2(250.0, 400.0),
        ]],
        hint: (vec2(800.0, 122.0), vec2(800.0, 122.0)),
        ..Level::EMPTY
    },
    // Out of bed, down the stairs and through the door.
    Level {
        name: "House",
        start: vec2(480.0, 345.0),
        critters: &[vec2(560.0, 265.0), vec2(400.0, 190.0), vec2(800.0, 95.0)],
        rocks: &[
            (vec2(290.0, 330.0), vec2(480.0, 470.0), 14.0),
            (vec2(480.0, 470.0), vec2(670.0, 330.0), 14.0),
            (vec2(330.0, 310.0), vec2(330.0, 120.0), 14.0),
            (vec2(630.0, 310.0), vec2(630.0, 220.0), 14.0),
            (vec2(330.0, 285.0), vec2(440.0, 270.0), 10.0),
        ],
        hint: (vec2(480.0, 345.0), vec2(560.0, 275.0)),
        ..Level::EMPTY
    },
    // Five critters in a row: the blob gets big in little bites.
    Level {
        name: "Mole Hills",
        start: vec2(110.0, 545.0),
        critters: &[
            vec2(250.0, 470.0),
            vec2(410.0, 390.0),
            vec2(570.0, 310.0),
            vec2(730.0, 230.0),
            vec2(870.0, 140.0),
        ],
        rocks: &[
            (vec2(330.0, 350.0), vec2(330.0, 350.0), 22.0),
            (vec2(490.0, 270.0), vec2(490.0, 270.0), 22.0),
            (vec2(650.0, 190.0), vec2(650.0, 190.0), 22.0),
            (vec2(330.0, 500.0), vec2(330.0, 500.0), 18.0),
            (vec2(490.0, 430.0), vec2(490.0, 430.0), 18.0),
            (vec2(650.0, 350.0), vec2(650.0, 350.0), 18.0),
            (vec2(800.0, 270.0), vec2(800.0, 270.0), 18.0),
        ],
        hint: (vec2(110.0, 545.0), vec2(250.0, 480.0)),
        ..Level::EMPTY
    },
    // Dig out the dinosaur. Three stomps, and the floor is gone.
    Level {
        name: "Big Foot",
        start: vec2(200.0, 372.0),
        critters: &[vec2(200.0, 215.0), vec2(560.0, 95.0)],
        rocks: &[
            (vec2(0.0, 325.0), vec2(125.0, 325.0), 14.0),
            (vec2(275.0, 325.0), vec2(960.0, 325.0), 14.0),
        ],
        cracked: &[(vec2(140.0, 325.0), vec2(260.0, 325.0), 14.0)],
        caves: &[
            (vec2(200.0, 270.0), vec2(200.0, 215.0), 46.0),
            (vec2(200.0, 215.0), vec2(570.0, 90.0), 46.0),
        ],
        dinos: &[Dino {
            at: vec2(620.0, 408.0),
            right: false,
            trick: Trick::Stomp,
        }],
        hint: (vec2(520.0, 380.0), vec2(720.0, 380.0)),
        ..Level::EMPTY
    },
    // Balloons go up: dig above one and it comes to the blob.
    Level {
        name: "Up Up",
        start: vec2(480.0, 480.0),
        critters: &[vec2(480.0, 180.0)],
        balloons: &[0],
        hint: (vec2(480.0, 190.0), vec2(480.0, 460.0)),
        ..Level::EMPTY
    },
    // One critter falls from above, the other floats up from below.
    Level {
        name: "In The Middle",
        start: vec2(480.0, 330.0),
        critters: &[vec2(480.0, 520.0), vec2(480.0, 150.0)],
        balloons: &[1],
        hint: (vec2(480.0, 520.0), vec2(480.0, 340.0)),
        ..Level::EMPTY
    },
    // The pool is on the far side: bring the water along the top and down.
    Level {
        name: "Long Way Round",
        start: vec2(222.0, 232.0),
        critters: &[vec2(620.0, 175.0), vec2(850.0, 110.0)],
        rocks: &[
            (vec2(330.0, 400.0), vec2(960.0, 330.0), 14.0),
            (vec2(0.0, 340.0), vec2(255.0, 330.0), 12.0),
            (vec2(0.0, 205.0), vec2(420.0, 165.0), 12.0),
        ],
        clay: &[(vec2(265.0, 224.0), vec2(265.0, 312.0), 22.0)],
        caves: &[
            (vec2(95.0, 262.0), vec2(300.0, 226.0), 32.0),
            (vec2(300.0, 232.0), vec2(860.0, 110.0), 44.0),
            (vec2(760.0, 500.0), vec2(860.0, 500.0), 52.0),
        ],
        water: &[(vec2(600.0, 400.0), vec2(960.0, 535.0))],
        hint: (vec2(760.0, 480.0), vec2(560.0, 450.0)),
        ..Level::EMPTY
    },
    // No digging: tap the balloon, and down comes the critter.
    Level {
        name: "Pop",
        start: vec2(480.0, 130.0),
        critters: &[vec2(480.0, 420.0)],
        balloons: &[0],
        rocks: &[
            (vec2(400.0, 520.0), vec2(560.0, 520.0), 14.0),
            (vec2(410.0, 70.0), vec2(410.0, 480.0), 14.0),
            (vec2(550.0, 70.0), vec2(550.0, 480.0), 14.0),
        ],
        caves: &[(vec2(480.0, 140.0), vec2(480.0, 430.0), 46.0)],
        hint: (vec2(480.0, 430.0), vec2(480.0, 430.0)),
        ..Level::EMPTY
    },
    // Three balloons to tap, and each critter rolls down to the blob.
    Level {
        name: "Pop Pop Pop",
        start: vec2(480.0, 110.0),
        critters: &[vec2(200.0, 440.0), vec2(480.0, 480.0), vec2(760.0, 440.0)],
        balloons: &[0, 1, 2],
        caves: &[
            (vec2(200.0, 440.0), vec2(300.0, 300.0), 42.0),
            (vec2(300.0, 300.0), vec2(480.0, 130.0), 42.0),
            (vec2(480.0, 480.0), vec2(480.0, 130.0), 42.0),
            (vec2(760.0, 440.0), vec2(660.0, 300.0), 42.0),
            (vec2(660.0, 300.0), vec2(480.0, 130.0), 42.0),
        ],
        hint: (vec2(200.0, 452.0), vec2(200.0, 452.0)),
        ..Level::EMPTY
    },
    // The worm knows the way down, through every door.
    Level {
        name: "Spaghetti",
        start: vec2(106.0, 545.0),
        critters: &[vec2(815.0, 340.0), vec2(190.0, 205.0), vec2(860.0, 85.0)],
        rocks: &[
            (vec2(0.0, 450.0), vec2(680.0, 350.0), 14.0),
            (vec2(960.0, 280.0), vec2(300.0, 185.0), 14.0),
        ],
        clay: &[
            (vec2(430.0, 466.0), vec2(430.0, 570.0), 24.0),
            (vec2(560.0, 266.0), vec2(560.0, 330.0), 24.0),
            (vec2(430.0, 113.0), vec2(430.0, 165.0), 24.0),
        ],
        worms: &[&[
            vec2(140.0, 533.0),
            vec2(300.0, 500.0),
            vec2(730.0, 420.0),
            vec2(815.0, 335.0),
            vec2(730.0, 300.0),
            vec2(240.0, 232.0),
            vec2(185.0, 175.0),
            vec2(250.0, 142.0),
            vec2(860.0, 78.0),
        ]],
        hint: (vec2(200.0, 520.0), vec2(200.0, 520.0)),
        ..Level::EMPTY
    },
    // Three balloons follow the same slope up, one behind the other.
    Level {
        name: "Escalator",
        start: vec2(810.0, 500.0),
        critters: &[vec2(200.0, 170.0), vec2(420.0, 230.0), vec2(620.0, 300.0)],
        balloons: &[0, 1, 2],
        hint: (vec2(200.0, 180.0), vec2(420.0, 245.0)),
        ..Level::EMPTY
    },
    // The roof holds the balloons. Dig a way down, then tap.
    Level {
        name: "Under The Roof",
        start: vec2(480.0, 110.0),
        critters: &[vec2(250.0, 330.0), vec2(480.0, 330.0), vec2(710.0, 330.0)],
        balloons: &[0, 1, 2],
        rocks: &[(vec2(150.0, 400.0), vec2(810.0, 400.0), 14.0)],
        hint: (vec2(250.0, 340.0), vec2(300.0, 200.0)),
        ..Level::EMPTY
    },
    // The blob sits on a rock shelf. Bring the balloons up round its ends.
    Level {
        name: "Parasol",
        start: vec2(480.0, 380.0),
        critters: &[vec2(280.0, 150.0), vec2(680.0, 150.0)],
        balloons: &[0, 1],
        rocks: &[
            (vec2(390.0, 345.0), vec2(420.0, 330.0), 12.0),
            (vec2(420.0, 330.0), vec2(540.0, 330.0), 12.0),
            (vec2(540.0, 330.0), vec2(570.0, 345.0), 12.0),
        ],
        hint: (vec2(280.0, 160.0), vec2(290.0, 350.0)),
        ..Level::EMPTY
    },
    // The long-neck tosses whatever comes to its head.
    Level {
        name: "Heads Up",
        start: vec2(130.0, 410.0),
        critters: &[vec2(320.0, 280.0), vec2(870.0, 400.0)],
        rocks: &[
            (vec2(330.0, 150.0), vec2(520.0, 112.0), 14.0),
            (vec2(520.0, 112.0), vec2(800.0, 112.0), 14.0),
        ],
        caves: &[
            (vec2(530.0, 230.0), vec2(571.0, 302.0), 50.0),
            (vec2(571.0, 302.0), vec2(626.0, 397.0), 50.0),
            (vec2(626.0, 397.0), vec2(681.0, 457.0), 50.0),
            (vec2(681.0, 457.0), vec2(744.0, 481.0), 50.0),
            (vec2(744.0, 481.0), vec2(791.0, 468.0), 50.0),
            (vec2(791.0, 468.0), vec2(880.0, 410.0), 50.0),
        ],
        dinos: &[Dino {
            at: vec2(625.0, 190.0),
            right: false,
            trick: Trick::Toss(vec2(275.0, 748.0)),
        }],
        hint: (vec2(510.0, 165.0), vec2(740.0, 165.0)),
        ..Level::EMPTY
    },
    // Two fall, and two float.
    Level {
        name: "Swap",
        start: vec2(480.0, 350.0),
        critters: &[
            vec2(250.0, 110.0),
            vec2(710.0, 110.0),
            vec2(250.0, 540.0),
            vec2(710.0, 540.0),
        ],
        balloons: &[0, 1],
        rocks: &[
            (vec2(385.0, 330.0), vec2(420.0, 300.0), 12.0),
            (vec2(420.0, 300.0), vec2(540.0, 300.0), 12.0),
            (vec2(540.0, 300.0), vec2(575.0, 330.0), 12.0),
        ],
        hint: (vec2(250.0, 120.0), vec2(290.0, 320.0)),
        ..Level::EMPTY
    },
    // A cave full of balloons. Roll in, then pop them all.
    Level {
        name: "Bubble Bath",
        start: vec2(150.0, 500.0),
        critters: &[
            vec2(480.0, 160.0),
            vec2(300.0, 400.0),
            vec2(480.0, 440.0),
            vec2(660.0, 400.0),
        ],
        balloons: &[1, 2, 3],
        caves: &[
            (vec2(300.0, 390.0), vec2(300.0, 260.0), 62.0),
            (vec2(300.0, 260.0), vec2(480.0, 170.0), 62.0),
            (vec2(480.0, 170.0), vec2(660.0, 260.0), 62.0),
            (vec2(660.0, 260.0), vec2(660.0, 390.0), 62.0),
            (vec2(480.0, 420.0), vec2(480.0, 170.0), 62.0),
        ],
        hint: (vec2(150.0, 500.0), vec2(240.0, 350.0)),
        ..Level::EMPTY
    },
    // Off the trampoline and into the pool. Then pull the plug.
    Level {
        name: "High Dive",
        start: vec2(140.0, 480.0),
        critters: &[vec2(670.0, 285.0), vec2(860.0, 90.0)],
        trampolines: &[Trampoline {
            at: vec2(150.0, 250.0),
            launch: vec2(315.0, 600.0),
        }],
        rocks: &[(vec2(470.0, 330.0), vec2(480.0, 110.0), 12.0)],
        caves: &[
            (vec2(150.0, 290.0), vec2(213.0, 387.0), 54.0),
            (vec2(213.0, 387.0), vec2(276.0, 453.0), 54.0),
            (vec2(276.0, 453.0), vec2(361.0, 485.0), 54.0),
            (vec2(361.0, 485.0), vec2(449.0, 449.0), 54.0),
            (vec2(449.0, 449.0), vec2(530.0, 350.0), 54.0),
            (vec2(545.0, 250.0), vec2(545.0, 170.0), 50.0),
            (vec2(545.0, 278.0), vec2(670.0, 250.0), 40.0),
            (vec2(670.0, 250.0), vec2(670.0, 170.0), 50.0),
            (vec2(760.0, 100.0), vec2(870.0, 90.0), 46.0),
        ],
        water: &[(vec2(480.0, 0.0), vec2(740.0, 285.0))],
        hint: (vec2(140.0, 470.0), vec2(145.0, 330.0)),
        ..Level::EMPTY
    },
    // The balloon carries the blob up over the edge of the bowl.
    Level {
        name: "Lift",
        start: vec2(300.0, 160.0),
        critters: &[vec2(430.0, 110.0), vec2(690.0, 350.0)],
        balloons: &[0],
        rocks: &[
            (vec2(620.0, 370.0), vec2(635.0, 310.0), 12.0),
            (vec2(635.0, 310.0), vec2(745.0, 310.0), 12.0),
            (vec2(745.0, 310.0), vec2(760.0, 370.0), 12.0),
        ],
        caves: &[
            (vec2(440.0, 240.0), vec2(440.0, 270.0), 46.0),
            (vec2(440.0, 270.0), vec2(690.0, 450.0), 46.0),
            (vec2(690.0, 450.0), vec2(690.0, 370.0), 46.0),
        ],
        hint: (vec2(300.0, 160.0), vec2(430.0, 115.0)),
        ..Level::EMPTY
    },
    // One balloon after another, all the way up.
    Level {
        name: "Chimney",
        start: vec2(330.0, 145.0),
        critters: &[
            vec2(450.0, 80.0),
            vec2(480.0, 240.0),
            vec2(480.0, 390.0),
            vec2(480.0, 530.0),
        ],
        balloons: &[0, 1, 2],
        hint: (vec2(330.0, 145.0), vec2(450.0, 85.0)),
        ..Level::EMPTY
    },
    // A long ride up, from balloon to balloon.
    Level {
        name: "Snake",
        start: vec2(130.0, 140.0),
        critters: &[
            vec2(250.0, 90.0),
            vec2(420.0, 230.0),
            vec2(600.0, 370.0),
            vec2(790.0, 520.0),
        ],
        balloons: &[0, 1, 2],
        hint: (vec2(130.0, 140.0), vec2(250.0, 95.0)),
        ..Level::EMPTY
    },
    // One worm for each side.
    Level {
        name: "Worm Races",
        start: vec2(480.0, 110.0),
        critters: &[vec2(220.0, 420.0), vec2(740.0, 420.0), vec2(480.0, 540.0)],
        rocks: &[
            (vec2(250.0, 270.0), vec2(420.0, 90.0), 12.0),
            (vec2(710.0, 270.0), vec2(540.0, 90.0), 12.0),
            (vec2(260.0, 470.0), vec2(420.0, 330.0), 12.0),
            (vec2(700.0, 470.0), vec2(540.0, 330.0), 12.0),
        ],
        clay: &[
            (vec2(330.0, 300.0), vec2(330.0, 380.0), 24.0),
            (vec2(630.0, 300.0), vec2(630.0, 380.0), 24.0),
        ],
        worms: &[
            &[
                vec2(90.0, 470.0),
                vec2(190.0, 410.0),
                vec2(330.0, 310.0),
                vec2(420.0, 200.0),
                vec2(480.0, 135.0),
            ],
            &[
                vec2(870.0, 470.0),
                vec2(770.0, 410.0),
                vec2(630.0, 310.0),
                vec2(540.0, 200.0),
                vec2(480.0, 135.0),
            ],
        ],
        hint: (vec2(130.0, 446.0), vec2(130.0, 446.0)),
        ..Level::EMPTY
    },
    // The wall reaches the ground, so go up and over it.
    Level {
        name: "Over The Wall",
        start: vec2(200.0, 160.0),
        critters: &[vec2(330.0, 110.0), vec2(760.0, 110.0)],
        balloons: &[0],
        rocks: &[(vec2(470.0, 40.0), vec2(470.0, 280.0), 16.0)],
        hint: (vec2(200.0, 160.0), vec2(330.0, 115.0)),
        ..Level::EMPTY
    },
    // Up to the top shelf, then along it and down.
    Level {
        name: "Top Shelf",
        start: vec2(150.0, 150.0),
        critters: &[vec2(280.0, 90.0), vec2(520.0, 400.0), vec2(820.0, 230.0)],
        balloons: &[0],
        rocks: &[(vec2(430.0, 315.0), vec2(680.0, 245.0), 14.0)],
        hint: (vec2(150.0, 150.0), vec2(280.0, 95.0)),
        ..Level::EMPTY
    },
    // Dig out the three-horns and stand back.
    Level {
        name: "Charge",
        start: vec2(80.0, 455.0),
        critters: &[vec2(520.0, 255.0), vec2(880.0, 130.0)],
        rocks: &[
            (vec2(0.0, 262.0), vec2(200.0, 228.0), 12.0),
            (vec2(200.0, 228.0), vec2(800.0, 125.0), 12.0),
            (vec2(330.0, 385.0), vec2(800.0, 310.0), 14.0),
        ],
        clay: &[(vec2(400.0, 246.0), vec2(400.0, 350.0), 26.0)],
        cracked: &[(vec2(620.0, 196.0), vec2(620.0, 312.0), 12.0)],
        dinos: &[Dino {
            at: vec2(200.0, 290.0),
            right: true,
            trick: Trick::Charge(&[vec2(200.0, 290.0), vec2(780.0, 190.0)]),
        }],
        caves: &[(vec2(830.0, 150.0), vec2(890.0, 125.0), 44.0)],
        hint: (vec2(110.0, 275.0), vec2(290.0, 275.0)),
        ..Level::EMPTY
    },
    // Ride up to the critter at the top, then roll down to the last.
    Level {
        name: "Kite",
        start: vec2(200.0, 140.0),
        critters: &[vec2(330.0, 80.0), vec2(560.0, 480.0), vec2(700.0, 250.0)],
        balloons: &[0],
        hint: (vec2(200.0, 140.0), vec2(330.0, 85.0)),
        ..Level::EMPTY
    },
    // The balloon slides up along the rock, and lets go over the bowl.
    Level {
        name: "Hot Air",
        start: vec2(200.0, 165.0),
        critters: &[vec2(330.0, 110.0), vec2(620.0, 270.0)],
        balloons: &[0],
        rocks: &[
            (vec2(280.0, 395.0), vec2(700.0, 550.0), 14.0),
            (vec2(550.0, 290.0), vec2(565.0, 230.0), 12.0),
            (vec2(565.0, 230.0), vec2(675.0, 230.0), 12.0),
            (vec2(675.0, 230.0), vec2(690.0, 290.0), 12.0),
        ],
        hint: (vec2(200.0, 165.0), vec2(330.0, 115.0)),
        ..Level::EMPTY
    },
    // The stone is stuck on a lump of clay, over a floor only it can break.
    Level {
        name: "Stone Soup",
        start: vec2(680.0, 440.0),
        critters: &[vec2(725.0, 135.0), vec2(865.0, 85.0)],
        rocks: &[
            (vec2(0.0, 250.0), vec2(420.0, 230.0), 14.0),
            (vec2(720.0, 230.0), vec2(960.0, 250.0), 14.0),
            (vec2(400.0, 520.0), vec2(400.0, 400.0), 12.0),
            (vec2(560.0, 520.0), vec2(560.0, 400.0), 12.0),
            (vec2(606.0, 130.0), vec2(606.0, 290.0), 12.0),
        ],
        cracked: &[(vec2(434.0, 230.0), vec2(706.0, 230.0), 14.0)],
        clay: &[(vec2(436.0, 392.0), vec2(524.0, 392.0), 22.0)],
        boulders: &[vec2(480.0, 450.0)],
        caves: &[
            (vec2(200.0, 530.0), vec2(290.0, 530.0), 46.0),
            (vec2(480.0, 380.0), vec2(480.0, 290.0), 40.0),
            (vec2(480.0, 170.0), vec2(480.0, 92.0), 46.0),
            (vec2(690.0, 170.0), vec2(690.0, 150.0), 44.0),
            (vec2(690.0, 150.0), vec2(865.0, 86.0), 44.0),
        ],
        water: &[(vec2(100.0, 400.0), vec2(380.0, 555.0))],
        hint: (vec2(290.0, 500.0), vec2(440.0, 340.0)),
        ..Level::EMPTY
    },
    // Snacks pop off the trampoline like popcorn, right into the blob's mouth.
    Level {
        name: "Popcorn",
        start: vec2(650.0, 114.0),
        critters: &[vec2(200.0, 470.0), vec2(90.0, 390.0), vec2(370.0, 500.0)],
        trampolines: &[Trampoline {
            at: vec2(200.0, 90.0),
            launch: vec2(360.0, 560.0),
        }],
        caves: &[
            (vec2(214.0, 112.0), vec2(237.0, 147.0), 50.0),
            (vec2(237.0, 147.0), vec2(297.0, 220.0), 50.0),
            (vec2(297.0, 220.0), vec2(356.0, 268.0), 50.0),
            (vec2(356.0, 268.0), vec2(415.0, 292.0), 50.0),
            (vec2(415.0, 292.0), vec2(474.0, 291.0), 50.0),
            (vec2(474.0, 291.0), vec2(533.0, 267.0), 50.0),
            (vec2(533.0, 267.0), vec2(592.0, 218.0), 50.0),
            (vec2(592.0, 218.0), vec2(651.0, 144.0), 50.0),
            (vec2(600.0, 136.0), vec2(650.0, 130.0), 44.0),
        ],
        hint: (vec2(200.0, 470.0), vec2(200.0, 160.0)),
        ..Level::EMPTY
    },
    // Three trampolines in a row, and the last one throws the highest.
    Level {
        name: "Triple Hop",
        start: vec2(130.0, 300.0),
        critters: &[vec2(285.0, 310.0), vec2(595.0, 310.0), vec2(660.0, 470.0)],
        balloons: &[0, 1, 2],
        trampolines: &[
            Trampoline {
                at: vec2(130.0, 90.0),
                launch: vec2(250.0, 540.0),
            },
            Trampoline {
                at: vec2(440.0, 90.0),
                launch: vec2(250.0, 540.0),
            },
            Trampoline {
                at: vec2(750.0, 90.0),
                launch: vec2(-110.0, 790.0),
            },
        ],
        caves: &[
            (vec2(141.0, 114.0), vec2(158.0, 149.0), 48.0),
            (vec2(158.0, 149.0), vec2(197.0, 215.0), 48.0),
            (vec2(197.0, 215.0), vec2(236.0, 260.0), 48.0),
            (vec2(236.0, 260.0), vec2(275.0, 282.0), 48.0),
            (vec2(275.0, 282.0), vec2(315.0, 282.0), 48.0),
            (vec2(315.0, 282.0), vec2(354.0, 260.0), 48.0),
            (vec2(354.0, 260.0), vec2(393.0, 215.0), 48.0),
            (vec2(393.0, 215.0), vec2(433.0, 149.0), 48.0),
            (vec2(451.0, 114.0), vec2(468.0, 149.0), 48.0),
            (vec2(468.0, 149.0), vec2(507.0, 215.0), 48.0),
            (vec2(507.0, 215.0), vec2(546.0, 260.0), 48.0),
            (vec2(546.0, 260.0), vec2(585.0, 282.0), 48.0),
            (vec2(585.0, 282.0), vec2(625.0, 282.0), 48.0),
            (vec2(625.0, 282.0), vec2(664.0, 260.0), 48.0),
            (vec2(664.0, 260.0), vec2(703.0, 215.0), 48.0),
            (vec2(703.0, 215.0), vec2(743.0, 149.0), 48.0),
            (vec2(746.0, 116.0), vec2(740.0, 164.0), 48.0),
            (vec2(740.0, 164.0), vec2(725.0, 252.0), 48.0),
            (vec2(725.0, 252.0), vec2(711.0, 326.0), 48.0),
            (vec2(711.0, 326.0), vec2(697.0, 384.0), 48.0),
            (vec2(697.0, 384.0), vec2(683.0, 428.0), 48.0),
            (vec2(683.0, 428.0), vec2(669.0, 457.0), 48.0),
            (vec2(669.0, 457.0), vec2(655.0, 471.0), 48.0),
            (vec2(655.0, 471.0), vec2(641.0, 470.0), 48.0),
        ],
        hint: (vec2(130.0, 300.0), vec2(130.0, 150.0)),
        ..Level::EMPTY
    },
    // The trampoline throws the blob into a basket.
    Level {
        name: "Basket",
        start: vec2(200.0, 360.0),
        critters: &[vec2(170.0, 275.0), vec2(660.0, 340.0)],
        rocks: &[
            (vec2(580.0, 365.0), vec2(595.0, 295.0), 12.0),
            (vec2(595.0, 295.0), vec2(725.0, 295.0), 12.0),
            (vec2(725.0, 295.0), vec2(740.0, 365.0), 12.0),
        ],
        trampolines: &[Trampoline {
            at: vec2(200.0, 90.0),
            launch: vec2(300.0, 800.0),
        }],
        caves: &[
            (vec2(209.0, 114.0), vec2(228.0, 163.0), 54.0),
            (vec2(228.0, 163.0), vec2(286.0, 293.0), 54.0),
            (vec2(286.0, 293.0), vec2(345.0, 389.0), 54.0),
            (vec2(345.0, 389.0), vec2(404.0, 451.0), 54.0),
            (vec2(404.0, 451.0), vec2(462.0, 478.0), 54.0),
            (vec2(462.0, 478.0), vec2(521.0, 470.0), 54.0),
            (vec2(521.0, 470.0), vec2(580.0, 429.0), 54.0),
            (vec2(580.0, 429.0), vec2(639.0, 352.0), 54.0),
            (vec2(640.0, 400.0), vec2(660.0, 350.0), 50.0),
        ],
        hint: (vec2(200.0, 360.0), vec2(200.0, 150.0)),
        ..Level::EMPTY
    },
    // The critters are on shelves, and the dinosaur can shake them down.
    Level {
        name: "Shake It",
        start: vec2(480.0, 115.0),
        critters: &[
            vec2(150.0, 440.0),
            vec2(290.0, 440.0),
            vec2(670.0, 440.0),
            vec2(810.0, 440.0),
        ],
        rocks: &[
            (vec2(390.0, 395.0), vec2(570.0, 395.0), 14.0),
            (vec2(0.0, 400.0), vec2(90.0, 400.0), 14.0),
            (vec2(870.0, 400.0), vec2(960.0, 400.0), 14.0),
        ],
        cracked: &[
            (vec2(110.0, 400.0), vec2(350.0, 400.0), 14.0),
            (vec2(610.0, 400.0), vec2(850.0, 400.0), 14.0),
        ],
        caves: &[
            (vec2(130.0, 285.0), vec2(130.0, 350.0), 46.0),
            (vec2(830.0, 285.0), vec2(830.0, 350.0), 46.0),
            (vec2(130.0, 285.0), vec2(300.0, 335.0), 46.0),
            (vec2(830.0, 285.0), vec2(660.0, 335.0), 46.0),
            (vec2(130.0, 285.0), vec2(210.0, 230.0), 46.0),
            (vec2(210.0, 230.0), vec2(480.0, 120.0), 50.0),
            (vec2(830.0, 285.0), vec2(750.0, 230.0), 46.0),
            (vec2(750.0, 230.0), vec2(480.0, 120.0), 50.0),
        ],
        dinos: &[Dino {
            at: vec2(480.0, 478.0),
            right: false,
            trick: Trick::Stomp,
        }],
        hint: (vec2(390.0, 445.0), vec2(570.0, 445.0)),
        ..Level::EMPTY
    },
    // One stone falls through three floors. Follow it down.
    Level {
        name: "Domino",
        start: vec2(230.0, 540.0),
        critters: &[vec2(345.0, 388.0), vec2(615.0, 267.0), vec2(720.0, 560.0)],
        rocks: &[
            (vec2(0.0, 430.0), vec2(420.0, 430.0), 14.0),
            (vec2(540.0, 430.0), vec2(960.0, 430.0), 14.0),
            (vec2(0.0, 310.0), vec2(420.0, 310.0), 14.0),
            (vec2(540.0, 310.0), vec2(960.0, 310.0), 14.0),
            (vec2(0.0, 190.0), vec2(420.0, 190.0), 14.0),
            (vec2(540.0, 190.0), vec2(960.0, 190.0), 14.0),
        ],
        cracked: &[
            (vec2(430.0, 430.0), vec2(530.0, 430.0), 14.0),
            (vec2(430.0, 310.0), vec2(530.0, 310.0), 14.0),
            (vec2(430.0, 190.0), vec2(530.0, 190.0), 14.0),
        ],
        boulders: &[vec2(480.0, 535.0)],
        caves: &[
            (vec2(480.0, 385.0), vec2(480.0, 355.0), 44.0),
            (vec2(480.0, 265.0), vec2(480.0, 235.0), 44.0),
            (vec2(480.0, 140.0), vec2(480.0, 125.0), 48.0),
            (vec2(480.0, 125.0), vec2(620.0, 90.0), 48.0),
        ],
        hint: (vec2(480.0, 525.0), vec2(480.0, 480.0)),
        ..Level::EMPTY
    },
    // Roll the stone down the alley: it opens both doors for the blob.
    Level {
        name: "Bowling",
        start: vec2(230.0, 545.0),
        critters: &[vec2(510.0, 430.0), vec2(770.0, 380.0)],
        rocks: &[
            (vec2(400.0, 620.0), vec2(400.0, 393.0), 14.0),
            (vec2(400.0, 247.0), vec2(400.0, 40.0), 14.0),
            (vec2(620.0, 620.0), vec2(620.0, 308.0), 14.0),
            (vec2(620.0, 157.0), vec2(620.0, 40.0), 14.0),
        ],
        cracked: &[
            (vec2(400.0, 275.0), vec2(400.0, 365.0), 14.0),
            (vec2(620.0, 185.0), vec2(620.0, 280.0), 14.0),
        ],
        boulders: &[vec2(100.0, 510.0)],
        caves: &[
            (vec2(190.0, 410.0), vec2(380.0, 325.0), 46.0),
            (vec2(430.0, 293.0), vec2(600.0, 240.0), 46.0),
            (vec2(645.0, 202.0), vec2(820.0, 125.0), 46.0),
        ],
        hint: (vec2(110.0, 500.0), vec2(180.0, 440.0)),
        ..Level::EMPTY
    },
    // Feed the blob until it's too big for the floor it's on.
    Level {
        name: "Crumbs",
        start: vec2(480.0, 346.0),
        critters: &[
            vec2(480.0, 520.0),
            vec2(260.0, 500.0),
            vec2(700.0, 500.0),
            vec2(480.0, 110.0),
        ],
        rocks: &[
            (vec2(0.0, 330.0), vec2(395.0, 300.0), 14.0),
            (vec2(565.0, 300.0), vec2(960.0, 330.0), 14.0),
        ],
        cracked: &[(vec2(405.0, 300.0), vec2(555.0, 300.0), 14.0)],
        caves: &[(vec2(480.0, 250.0), vec2(480.0, 120.0), 46.0)],
        hint: (vec2(480.0, 520.0), vec2(480.0, 345.0)),
        ..Level::EMPTY
    },
    // The worm pulls the plug, and the water lifts the blob.
    Level {
        name: "Plumber",
        start: vec2(400.0, 90.0),
        critters: &[vec2(235.0, 249.0), vec2(120.0, 234.0)],
        rocks: &[
            (vec2(345.0, 40.0), vec2(345.0, 197.0), 12.0),
            (vec2(345.0, 197.0), vec2(0.0, 170.0), 12.0),
            (vec2(455.0, 200.0), vec2(455.0, 420.0), 12.0),
            (vec2(560.0, 420.0), vec2(580.0, 410.0), 14.0),
            (vec2(700.0, 410.0), vec2(960.0, 410.0), 14.0),
            (vec2(560.0, 420.0), vec2(560.0, 600.0), 14.0),
        ],
        clay: &[(vec2(610.0, 405.0), vec2(670.0, 405.0), 22.0)],
        caves: &[
            (vec2(400.0, 100.0), vec2(400.0, 276.0), 40.0),
            (vec2(400.0, 276.0), vec2(120.0, 244.0), 44.0),
            (vec2(660.0, 510.0), vec2(870.0, 510.0), 72.0),
        ],
        water: &[(vec2(570.0, 380.0), vec2(960.0, 580.0))],
        worms: &[&[
            vec2(415.0, 110.0),
            vec2(530.0, 120.0),
            vec2(640.0, 230.0),
            vec2(640.0, 460.0),
        ]],
        hint: (vec2(450.0, 113.0), vec2(450.0, 113.0)),
        ..Level::EMPTY
    },
    // Eat up, and a balloon lifts a blob big enough to break the ceiling.
    Level {
        name: "Skylight",
        start: vec2(150.0, 265.0),
        critters: &[
            vec2(260.0, 200.0),
            vec2(370.0, 150.0),
            vec2(480.0, 85.0),
            vec2(480.0, 440.0),
        ],
        balloons: &[2],
        rocks: &[
            (vec2(0.0, 330.0), vec2(395.0, 330.0), 14.0),
            (vec2(565.0, 330.0), vec2(960.0, 330.0), 14.0),
        ],
        cracked: &[(vec2(405.0, 330.0), vec2(555.0, 330.0), 14.0)],
        caves: &[
            (vec2(480.0, 238.0), vec2(480.0, 275.0), 50.0),
            (vec2(480.0, 385.0), vec2(480.0, 440.0), 40.0),
        ],
        hint: (vec2(150.0, 265.0), vec2(260.0, 205.0)),
        ..Level::EMPTY
    },
    // Two snacks make the blob strong enough to knock down the door.
    Level {
        name: "Knock Knock",
        start: vec2(110.0, 545.0),
        critters: &[vec2(220.0, 480.0), vec2(330.0, 425.0), vec2(760.0, 180.0)],
        rocks: &[
            (vec2(470.0, 620.0), vec2(470.0, 458.0), 14.0),
            (vec2(390.0, 310.0), vec2(470.0, 278.0), 14.0),
            (vec2(470.0, 278.0), vec2(560.0, 236.0), 14.0),
        ],
        cracked: &[(vec2(470.0, 308.0), vec2(470.0, 430.0), 14.0)],
        hint: (vec2(110.0, 545.0), vec2(220.0, 490.0)),
        ..Level::EMPTY
    },
    // The stone bounces up and breaks the ceiling, and down come the critters.
    Level {
        name: "Bomb Bay",
        start: vec2(230.0, 330.0),
        critters: &[vec2(480.0, 470.0), vec2(380.0, 520.0), vec2(580.0, 520.0)],
        rocks: &[
            (vec2(0.0, 390.0), vec2(395.0, 390.0), 14.0),
            (vec2(565.0, 390.0), vec2(960.0, 390.0), 14.0),
        ],
        cracked: &[(vec2(405.0, 390.0), vec2(555.0, 390.0), 14.0)],
        trampolines: &[Trampoline {
            at: vec2(480.0, 90.0),
            launch: vec2(0.0, 760.0),
        }],
        boulders: &[vec2(715.0, 320.0)],
        caves: &[(vec2(480.0, 130.0), vec2(480.0, 310.0), 66.0)],
        hint: (vec2(700.0, 310.0), vec2(500.0, 200.0)),
        ..Level::EMPTY
    },
    // The three-horns lets the pool out, the water lifts the blob, and the
    // long-neck does the rest.
    Level {
        name: "Dino Express",
        start: vec2(560.0, 190.0),
        critters: &[vec2(480.0, 535.0), vec2(415.0, 505.0)],
        rocks: &[
            (vec2(0.0, 241.0), vec2(300.0, 241.0), 14.0),
            (vec2(300.0, 241.0), vec2(490.0, 218.0), 14.0),
            (vec2(505.0, 215.0), vec2(505.0, 140.0), 12.0),
            (vec2(615.0, 140.0), vec2(615.0, 225.0), 12.0),
            (vec2(615.0, 225.0), vec2(960.0, 215.0), 14.0),
        ],
        caves: &[
            (vec2(345.0, 350.0), vec2(405.0, 343.0), 88.0),
            (vec2(560.0, 200.0), vec2(560.0, 330.0), 42.0),
            (vec2(600.0, 290.0), vec2(690.0, 280.0), 46.0),
            (vec2(690.0, 300.0), vec2(650.0, 420.0), 50.0),
            (vec2(650.0, 420.0), vec2(590.0, 500.0), 50.0),
            (vec2(590.0, 500.0), vec2(540.0, 535.0), 46.0),
            (vec2(540.0, 535.0), vec2(420.0, 505.0), 46.0),
        ],
        water: &[(vec2(200.0, 0.0), vec2(500.0, 420.0))],
        dinos: &[
            Dino {
                at: vec2(150.0, 305.0),
                right: true,
                trick: Trick::Charge(&[vec2(150.0, 305.0), vec2(440.0, 290.0), vec2(530.0, 290.0)]),
            },
            Dino {
                at: vec2(800.0, 290.0),
                right: false,
                trick: Trick::Toss(vec2(-230.0, 720.0)),
            },
        ],
        hint: (vec2(60.0, 285.0), vec2(240.0, 285.0)),
        ..Level::EMPTY
    },
    // Thrown to the balloon, and the balloon does the rest.
    Level {
        name: "Up Again",
        start: vec2(200.0, 360.0),
        critters: &[vec2(170.0, 275.0), vec2(395.0, 440.0), vec2(660.0, 480.0)],
        balloons: &[1],
        rocks: &[
            (vec2(600.0, 480.0), vec2(615.0, 430.0), 12.0),
            (vec2(615.0, 430.0), vec2(705.0, 430.0), 12.0),
            (vec2(705.0, 430.0), vec2(720.0, 480.0), 12.0),
        ],
        trampolines: &[Trampoline {
            at: vec2(200.0, 90.0),
            launch: vec2(250.0, 760.0),
        }],
        caves: &[
            (vec2(208.0, 115.0), vec2(224.0, 161.0), 54.0),
            (vec2(224.0, 161.0), vec2(252.0, 237.0), 54.0),
            (vec2(252.0, 237.0), vec2(281.0, 301.0), 54.0),
            (vec2(281.0, 301.0), vec2(309.0, 353.0), 54.0),
            (vec2(309.0, 353.0), vec2(338.0, 394.0), 54.0),
            (vec2(338.0, 394.0), vec2(367.0, 423.0), 54.0),
            (vec2(367.0, 423.0), vec2(395.0, 440.0), 54.0),
            (vec2(395.0, 440.0), vec2(424.0, 445.0), 54.0),
            (vec2(395.0, 420.0), vec2(660.0, 540.0), 46.0),
            (vec2(660.0, 540.0), vec2(665.0, 490.0), 46.0),
        ],
        hint: (vec2(200.0, 360.0), vec2(200.0, 150.0)),
        ..Level::EMPTY
    },
    // The best one is locked in a box. Grow until you can break the lid.
    Level {
        name: "Vault",
        start: vec2(480.0, 550.0),
        critters: &[vec2(250.0, 460.0), vec2(660.0, 420.0), vec2(480.0, 140.0)],
        rocks: &[
            (vec2(400.0, 215.0), vec2(400.0, 80.0), 14.0),
            (vec2(400.0, 80.0), vec2(560.0, 80.0), 14.0),
            (vec2(560.0, 80.0), vec2(560.0, 215.0), 14.0),
        ],
        cracked: &[(vec2(410.0, 215.0), vec2(550.0, 215.0), 14.0)],
        caves: &[(vec2(450.0, 145.0), vec2(510.0, 145.0), 40.0)],
        hint: (vec2(480.0, 550.0), vec2(260.0, 470.0)),
        ..Level::EMPTY
    },
    // Four little bites before the big one behind the floor.
    Level {
        name: "Greedy",
        start: vec2(110.0, 560.0),
        critters: &[
            vec2(230.0, 500.0),
            vec2(350.0, 440.0),
            vec2(470.0, 380.0),
            vec2(590.0, 320.0),
            vec2(780.0, 110.0),
        ],
        rocks: &[
            (vec2(0.0, 230.0), vec2(690.0, 210.0), 14.0),
            (vec2(840.0, 210.0), vec2(960.0, 210.0), 14.0),
        ],
        cracked: &[(vec2(700.0, 210.0), vec2(830.0, 210.0), 14.0)],
        caves: &[(vec2(770.0, 160.0), vec2(780.0, 110.0), 44.0)],
        hint: (vec2(110.0, 560.0), vec2(230.0, 510.0)),
        ..Level::EMPTY
    },
    // A stone on each side opens the way for the critter behind it.
    Level {
        name: "Twin Stones",
        start: vec2(480.0, 110.0),
        critters: &[vec2(250.0, 530.0), vec2(710.0, 530.0)],
        rocks: &[
            (vec2(0.0, 310.0), vec2(165.0, 300.0), 14.0),
            (vec2(335.0, 300.0), vec2(625.0, 300.0), 14.0),
            (vec2(795.0, 300.0), vec2(960.0, 310.0), 14.0),
        ],
        cracked: &[
            (vec2(175.0, 300.0), vec2(325.0, 300.0), 14.0),
            (vec2(635.0, 300.0), vec2(785.0, 300.0), 14.0),
        ],
        boulders: &[vec2(250.0, 410.0), vec2(710.0, 410.0)],
        caves: &[
            (vec2(250.0, 235.0), vec2(430.0, 125.0), 46.0),
            (vec2(710.0, 235.0), vec2(530.0, 125.0), 46.0),
        ],
        hint: (vec2(250.0, 530.0), vec2(250.0, 345.0)),
        ..Level::EMPTY
    },
    // Two bites on the way down, then straight through the wall.
    Level {
        name: "Cannon Blob",
        start: vec2(200.0, 520.0),
        critters: &[vec2(200.0, 420.0), vec2(200.0, 320.0), vec2(820.0, 90.0)],
        rocks: &[
            (vec2(520.0, 620.0), vec2(520.0, 350.0), 14.0),
            (vec2(520.0, 120.0), vec2(520.0, 40.0), 14.0),
        ],
        cracked: &[(vec2(520.0, 148.0), vec2(520.0, 322.0), 14.0)],
        trampolines: &[Trampoline {
            at: vec2(180.0, 95.0),
            launch: vec2(560.0, 440.0),
        }],
        caves: &[
            (vec2(200.0, 111.0), vec2(236.0, 138.0), 60.0),
            (vec2(236.0, 138.0), vec2(276.0, 164.0), 60.0),
            (vec2(276.0, 164.0), vec2(316.0, 185.0), 60.0),
            (vec2(316.0, 185.0), vec2(356.0, 202.0), 60.0),
            (vec2(356.0, 202.0), vec2(396.0, 214.0), 60.0),
            (vec2(396.0, 214.0), vec2(436.0, 222.0), 60.0),
            (vec2(436.0, 222.0), vec2(476.0, 225.0), 60.0),
            (vec2(476.0, 225.0), vec2(516.0, 223.0), 60.0),
            (vec2(500.0, 240.0), vec2(640.0, 200.0), 60.0),
            (vec2(640.0, 200.0), vec2(820.0, 110.0), 60.0),
        ],
        hint: (vec2(200.0, 520.0), vec2(200.0, 330.0)),
        ..Level::EMPTY
    },
    // Through the hole in the wall, with a balloon in it.
    Level {
        name: "Hole In The Wall",
        start: vec2(200.0, 360.0),
        critters: &[vec2(170.0, 275.0), vec2(500.0, 470.0), vec2(820.0, 120.0)],
        balloons: &[1],
        rocks: &[
            (vec2(470.0, 40.0), vec2(470.0, 370.0), 14.0),
            (vec2(470.0, 620.0), vec2(470.0, 560.0), 14.0),
        ],
        trampolines: &[Trampoline {
            at: vec2(200.0, 90.0),
            launch: vec2(320.0, 800.0),
        }],
        caves: &[
            (vec2(210.0, 114.0), vec2(229.0, 162.0), 54.0),
            (vec2(229.0, 162.0), vec2(277.0, 265.0), 54.0),
            (vec2(277.0, 265.0), vec2(325.0, 348.0), 54.0),
            (vec2(325.0, 348.0), vec2(373.0, 411.0), 54.0),
            (vec2(373.0, 411.0), vec2(421.0, 453.0), 54.0),
            (vec2(421.0, 453.0), vec2(469.0, 475.0), 54.0),
            (vec2(469.0, 475.0), vec2(517.0, 477.0), 54.0),
            (vec2(517.0, 477.0), vec2(565.0, 459.0), 54.0),
            (vec2(560.0, 455.0), vec2(740.0, 350.0), 54.0),
            (vec2(520.0, 478.0), vec2(520.0, 478.0), 60.0),
        ],
        hint: (vec2(200.0, 360.0), vec2(200.0, 150.0)),
        ..Level::EMPTY
    },
    // A marble run with four gates of sand.
    Level {
        name: "Marble Run",
        start: vec2(110.0, 545.0),
        critters: &[
            vec2(480.0, 440.0),
            vec2(480.0, 290.0),
            vec2(480.0, 120.0),
            vec2(820.0, 80.0),
        ],
        caves: &[
            (vec2(200.0, 485.0), vec2(740.0, 405.0), 42.0),
            (vec2(800.0, 325.0), vec2(230.0, 255.0), 42.0),
            (vec2(150.0, 175.0), vec2(730.0, 105.0), 42.0),
        ],
        hint: (vec2(110.0, 545.0), vec2(190.0, 490.0)),
        ..Level::EMPTY
    },
    // Everyone's invited, from above and from below.
    Level {
        name: "Party",
        start: vec2(480.0, 350.0),
        critters: &[
            vec2(250.0, 110.0),
            vec2(710.0, 110.0),
            vec2(480.0, 545.0),
            vec2(330.0, 545.0),
            vec2(630.0, 545.0),
            vec2(150.0, 555.0),
            vec2(810.0, 555.0),
        ],
        balloons: &[0, 1],
        rocks: &[
            (vec2(385.0, 330.0), vec2(420.0, 300.0), 12.0),
            (vec2(420.0, 300.0), vec2(540.0, 300.0), 12.0),
            (vec2(540.0, 300.0), vec2(575.0, 330.0), 12.0),
        ],
        hint: (vec2(250.0, 120.0), vec2(290.0, 320.0)),
        ..Level::EMPTY
    },
    // Down the hill, through the floor, and off the trampoline.
    Level {
        name: "Grand Tour",
        start: vec2(110.0, 565.0),
        critters: &[
            vec2(230.0, 500.0),
            vec2(350.0, 440.0),
            vec2(470.0, 390.0),
            vec2(140.0, 95.0),
        ],
        rocks: &[
            (vec2(0.0, 320.0), vec2(510.0, 320.0), 14.0),
            (vec2(670.0, 320.0), vec2(960.0, 320.0), 14.0),
        ],
        cracked: &[(vec2(520.0, 320.0), vec2(660.0, 320.0), 14.0)],
        trampolines: &[Trampoline {
            at: vec2(590.0, 90.0),
            launch: vec2(-330.0, 480.0),
        }],
        caves: &[
            (vec2(545.0, 265.0), vec2(635.0, 265.0), 50.0),
            (vec2(590.0, 265.0), vec2(590.0, 140.0), 50.0),
            (vec2(575.0, 111.0), vec2(553.0, 143.0), 54.0),
            (vec2(553.0, 143.0), vec2(511.0, 191.0), 54.0),
            (vec2(511.0, 191.0), vec2(468.0, 225.0), 54.0),
            (vec2(468.0, 225.0), vec2(426.0, 243.0), 54.0),
            (vec2(426.0, 243.0), vec2(383.0, 247.0), 54.0),
            (vec2(383.0, 247.0), vec2(341.0, 236.0), 54.0),
            (vec2(341.0, 236.0), vec2(299.0, 210.0), 54.0),
            (vec2(299.0, 210.0), vec2(256.0, 170.0), 54.0),
            (vec2(270.0, 170.0), vec2(140.0, 95.0), 50.0),
        ],
        hint: (vec2(110.0, 565.0), vec2(230.0, 510.0)),
        ..Level::EMPTY
    },
    // Stomp, munch and toss.
    Level {
        name: "Dino Park",
        start: vec2(110.0, 407.0),
        critters: &[vec2(110.0, 250.0), vec2(430.0, 160.0), vec2(870.0, 420.0)],
        rocks: &[
            (vec2(0.0, 360.0), vec2(50.0, 360.0), 14.0),
            (vec2(175.0, 360.0), vec2(560.0, 360.0), 14.0),
            (vec2(0.0, 170.0), vec2(380.0, 106.0), 12.0),
            (vec2(380.0, 106.0), vec2(800.0, 165.0), 14.0),
            (vec2(230.0, 290.0), vec2(560.0, 260.0), 12.0),
        ],
        cracked: &[(vec2(62.0, 360.0), vec2(163.0, 360.0), 14.0)],
        clay: &[(vec2(330.0, 180.0), vec2(330.0, 255.0), 24.0)],
        worms: &[&[
            vec2(520.0, 173.0),
            vec2(430.0, 163.0),
            vec2(330.0, 190.0),
            vec2(210.0, 215.0),
        ]],
        caves: &[
            (vec2(110.0, 300.0), vec2(110.0, 250.0), 46.0),
            (vec2(110.0, 250.0), vec2(190.0, 215.0), 46.0),
            (vec2(560.0, 210.0), vec2(590.0, 290.0), 50.0),
            (vec2(590.0, 290.0), vec2(640.0, 390.0), 50.0),
            (vec2(640.0, 390.0), vec2(690.0, 450.0), 50.0),
            (vec2(690.0, 450.0), vec2(750.0, 475.0), 50.0),
            (vec2(750.0, 475.0), vec2(800.0, 460.0), 50.0),
            (vec2(800.0, 460.0), vec2(880.0, 420.0), 50.0),
            (vec2(585.0, 235.0), vec2(630.0, 310.0), 46.0),
            (vec2(630.0, 310.0), vec2(690.0, 400.0), 46.0),
            (vec2(690.0, 400.0), vec2(750.0, 460.0), 46.0),
        ],
        dinos: &[
            Dino {
                at: vec2(330.0, 442.0),
                right: true,
                trick: Trick::Stomp,
            },
            Dino {
                at: vec2(640.0, 218.0),
                right: false,
                trick: Trick::Toss(vec2(275.0, 748.0)),
            },
        ],
        hint: (vec2(230.0, 410.0), vec2(430.0, 410.0)),
        ..Level::EMPTY
    },
];
