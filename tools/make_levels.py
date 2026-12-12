#!/usr/bin/env python3
"""Generate the starter LDtk project (assets/levels/world.ldtk).

The levels are built from rectangle commands in y-up tile coordinates, which
are easier to get right than hand-drawn maps. After the first run, edit the
levels in LDtk itself and stop using this script. Running it again
OVERWRITES world.ldtk.

    python3 tools/make_levels.py          # write assets/levels/world.ldtk
    python3 tools/make_levels.py --print  # also print each level as ASCII

Project schema the game reads (keep these names if you edit in LDtk):
  IntGrid layer "Terrain": 1 Solid, 2 Lava, 3 Spikes, 4 Platform (one-way)
  Entities layer "Entities":
    Start      Value:Int (starting number)
    Block      Value:Int (pickup worth this many blocks); Op:String ("Double": a x2
               pickup that doubles whoever takes it; Value is ignored); Bundle:Int,
               Of:Int (one of a row of Of blocks with the same Bundle id, taken
               one after another to skip count: "3, 6, 9", then "3 x 3 = 9")
    Checkpoint
    Exit       (2 tiles tall); Number:Int (finish only as exactly this number; 0 = any)
    FireBar    Length:Int (fireballs), Speed:Float (degrees/second, - = anticlockwise)
    CopyPad    (2 wide, on the ground); Times:Int. Stand on it and copies of you
               stamp out beside you: 4 on an x3 pad becomes 3 x 4 = 12. Once only.
    Plate      resizable width; Weight:Int, Target:String (gate id), Group:String
               (balance pans: plates sharing a Group press together when they all
               hold the same weight, and Weight is ignored)
    Gate       resizable; Id:String
    Ray        resizable track; K:Int (number of rays), Dir:String (Up/Down/Left/Right)
               A k-ray is k strands, one block apart: a vertical k-ray carries pieces
               with k columns (make it k wide), a horizontal one k rows (k tall).
    LaunchPad  stand on it as 10 and jump to count down and blast off
    Planet     resizable (a circle); Number:Int, visit by arriving as exactly that number
    Asteroid   resizable (a circle); DX, DY:Float (tiles to drift), Speed:Float (tiles/s)
    NumberDoor resizable; Number:Int, Rule:String, Cols:Int (Equal: only exactly
               Number gets through; Club: any multiple of Number, "the 2s club";
               Array: only Number shaped Cols wide, so Number 12 Cols 3 is 3 x 4;
               Square: any number shaped as a square). Solid to the rest, so make
               it reach the ceiling.
    Stairs     resizable; where a staircase level's steps go. Step 1 is at its
               bottom-left and they climb to the right; its width is the number of
               steps. Walk into the next step as exactly its number to become it.
    Scenery    resizable; Round:Int, Tile:String (Solid, Platform, Lava, Spikes,
               Empty): tiles that are only there in that round of a staircase
               level (round k is for building step k). Blocks with a Round field
               likewise only appear in that round, and come back if you lose.
    Race       resizable; the track of a race level. Its bottom is the low lane's
               floor, its top the high lane's floor, its right edge the finish line.
               Mode:String ("High": finish as big as you can; "Exact": an endless
               track that ends the moment you are exactly the goal, a random number
               from GoalMin to GoalMax; at double the goal you start again from 1),
               Speed:Float (tiles/s), Star:Int (High: finish as this or more for a
               gold star), Seed:Int (the gates are random from this; 0 = new gates
               every play). The racer starts at Start; keep the lanes at least 3
               apart (a racer is at most gap - 1 rows tall). Make an Exact level
               about 100 wide: the track loops back near its end.
    Octonaughty 2x4; Range:Float (tiles: how near you come before he splits),
               Interval:Float (seconds between Terrible Twos)
  Level fields: "Hint" (String) shown at the top of the screen;
                "Kind" (String) Land, Rays, Rocket or Race;
                "World" (Int) which world tab it's on (0 = Training Ground);
                "Goal" (Int) the number shown in the HUD's goal panel (0 = none);
                "Camera" (String) "Fixed" shows the whole level without scrolling.
                A land level with a LaunchPad finishes when you blast off, and
                needs a Goal of 10 or more.
"""
import json
import sys
import uuid
from pathlib import Path

GRID = 32
OUT = Path(__file__).resolve().parent.parent / "assets" / "levels" / "world.ldtk"

TERRAIN = {"#": 1, "L": 2, "^": 3, "=": 4}


class Level:
    def __init__(self, name, w, h, hint, kind="Land", world=0, goal=0, camera=""):
        self.name, self.w, self.h, self.hint, self.kind = name, w, h, hint, kind
        self.world, self.goal, self.camera = world, goal, camera
        self.cells = [["." for _ in range(w)] for _ in range(h)]  # [y][x], y-up
        self.ents = []  # (kind, x, y, w, h, fields) in y-up tiles, (x, y) = bottom-left

    def fill(self, x0, y0, x1, y1, ch="#"):
        for y in range(min(y0, y1), max(y0, y1) + 1):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                if 0 <= x < self.w and 0 <= y < self.h:
                    self.cells[y][x] = ch

    def clear(self, x0, y0, x1, y1):
        self.fill(x0, y0, x1, y1, ".")

    def ent(self, kind, x, y, w=1, h=1, **fields):
        self.ents.append((kind, x, y, w, h, fields))

    def scenery(self, rnd, x0, y0, x1, y1, ch="#"):
        """Tiles only there in round `rnd` of a staircase level (inclusive corners)."""
        tile = {"#": "Solid", "=": "Platform", "L": "Lava", "^": "Spikes", ".": "Empty"}[ch]
        self.ent("Scenery", min(x0, x1), min(y0, y1), abs(x1 - x0) + 1, abs(y1 - y0) + 1,
                 Round=rnd, Tile=tile)

    def ascii(self, rnd=0):
        grid = [row[:] for row in self.cells]
        chars = {"Solid": "#", "Platform": "=", "Lava": "L", "Spikes": "^", "Empty": "."}
        for kind, x, y, w, h, f in self.ents:
            if kind == "Scenery" and f["Round"] == rnd:
                for yy in range(y, y + h):
                    for xx in range(x, x + w):
                        grid[yy][xx] = chars[f["Tile"]]
        marks = {"Start": "S", "Block": None, "Checkpoint": "C", "Exit": "E",
                 "FireBar": "F", "Plate": "p", "Gate": "g", "Ray": "|",
                 "LaunchPad": "_", "Planet": "O", "Asteroid": "@",
                 "NumberDoor": "D", "CopyPad": "X", "Octonaughty": "8", "Stairs": "s", "Scenery": None,
                 "Race": None}
        for kind, x, y, w, h, f in self.ents:
            if kind in ("Scenery", "Race") or f.get("Round", rnd) != rnd:
                continue
            m = marks[kind] or ("x" if f.get("Op") == "Double" else str(f.get("Value", 1))[-1])
            if kind == "Ray":
                m = str(f.get("K", 2))[-1]
            for yy in range(y, y + h):
                for xx in range(x, x + w):
                    if kind != "Ray" or grid[yy][xx] == ".":
                        grid[yy][xx] = m
        return "\n".join("".join(r) for r in reversed(grid))


def levels():
    out = {}

    # 1: move, jump, collect.
    l = Level("Hello_One", 46, 12, "Move with < > and JUMP (arrows and Space). Collect blocks to grow!")
    l.fill(0, 0, 45, 0)
    l.ent("Start", 2, 1, Value=1)
    l.ent("Block", 6, 1, Value=1)
    l.fill(12, 1, 16, 2)
    l.ent("Block", 14, 3, Value=1)
    l.fill(24, 1, 28, 3)
    l.ent("Block", 26, 4, Value=1)
    l.ent("Block", 33, 1, Value=1)
    l.fill(37, 1, 45, 2)
    l.fill(40, 3, 45, 3)
    l.ent("Exit", 43, 4, 1, 2)
    out[l.name] = l

    # 2: reshape. Flat to cross a spiky pit under a low ceiling, thin to drop down a tube.
    l = Level("Shape_Shifter", 60, 14,
              "SHAPE (R) changes your shape. Go flat under low roofs, go thin down tubes!")
    l.fill(0, 0, 59, 1)
    l.ent("Start", 2, 2, Value=1)
    l.ent("Block", 7, 2, Value=3)
    l.fill(14, 3, 28, 13)          # low roof: a 1-tall tunnel at y=2
    l.fill(19, 1, 21, 1, "^")      # spikes in the tunnel floor
    l.fill(34, 2, 59, 3)           # room to stand up, then stairs up...
    l.fill(37, 4, 59, 5)
    l.fill(40, 6, 59, 7)           # ...to a plateau with its top at y=8
    l.clear(45, 2, 45, 7)          # the 1-wide tube
    l.clear(46, 2, 56, 5)          # cave at the bottom, 4 tall
    l.ent("Exit", 55, 2, 1, 2)
    out[l.name] = l

    # 3: hazards and checkpoints.
    l = Level("Hot_Stuff", 70, 14, "Watch out for lava, spikes and fire! Flags save your progress.")
    l.fill(0, 0, 69, 1)
    l.ent("Start", 2, 2, Value=3)
    l.fill(10, 1, 12, 1, "L")
    l.fill(20, 2, 21, 2, "^")
    l.ent("Block", 25, 2, Value=2)
    l.fill(31, 6, 31, 6)
    l.ent("FireBar", 31, 6, Length=4, Speed=100.0)
    l.ent("Checkpoint", 38, 2)
    l.fill(41, 1, 56, 1, "L")
    l.fill(44, 3, 45, 3)
    l.fill(48, 4, 49, 4)
    l.ent("Block", 48, 6, Value=1)
    l.fill(52, 3, 53, 3)
    l.fill(60, 2, 62, 2, "^")
    l.fill(60, 5, 63, 5, "=")
    l.ent("Exit", 66, 2, 1, 2)
    out[l.name] = l

    # 4: split, sleep, plates.
    l = Level("Split_Up", 40, 14,
              "SPLIT (S) splits you up. A piece left on a plate falls asleep and holds the gate open!")
    l.fill(0, 0, 39, 1)
    l.ent("Start", 2, 2, Value=4)
    l.ent("Plate", 11, 2, 2, 1, Weight=2, Target="A")
    l.ent("Gate", 22, 2, 1, 4, Id="A")
    l.fill(22, 6, 22, 13)
    l.ent("Exit", 35, 2, 1, 2)
    out[l.name] = l

    # 5: teamwork. Stand on a parked piece to reach a ledge, weigh down the plate.
    l = Level("Teamwork", 44, 14,
              "Make a piece SLEEP (Z) by the wall, then jump on its head! SWAP (Tab) switches pieces.")
    l.fill(0, 0, 43, 1)
    l.ent("Start", 2, 2, Value=2)
    l.ent("Block", 8, 2, Value=4)
    l.fill(18, 2, 24, 6)           # big block, top at y=7
    l.clear(18, 2, 24, 4)          # passage through it...
    l.ent("Gate", 18, 2, 1, 3, Id="A")   # ...blocked by a gate
    l.ent("Plate", 20, 7, 2, 1, Weight=3, Target="A")
    l.ent("Exit", 40, 2, 1, 2)
    out[l.name] = l

    # Rays levels.
    l = Level("Ride_The_Rays", 50, 24,
              "A 2-ray carries 2 columns, a 3-ray 3 columns. Hold RAYS (F) to fly on your own rays!", "Rays")
    l.fill(0, 0, 49, 1)
    l.ent("Start", 2, 2, Value=2)
    l.ent("Ray", 5, 2, 2, 12, K=2, Dir="Up")
    l.fill(7, 12, 14, 13)              # first ledge, top at y=14
    l.fill(15, 1, 22, 1, "L")          # lava under the gap: float across on your rays
    l.fill(23, 6, 33, 7)               # second ledge, top at y=8
    l.ent("Block", 25, 8, Value=2)
    l.ent("Block", 28, 8, Value=2)
    l.ent("Ray", 31, 8, 3, 12, K=3, Dir="Up")
    l.fill(34, 18, 49, 19)             # top ledge, top at y=20
    l.ent("Exit", 46, 20, 1, 2)
    out[l.name] = l

    l = Level("Ray_Track", 66, 24,
              "Ride the 3-ray over the lava and JUMP the fire! A 5-ray needs 5 columns: SPLIT off 1, then SWAP.", "Rays")
    l.fill(0, 0, 65, 0)
    l.fill(0, 1, 65, 1, "L")
    l.fill(0, 1, 9, 3)                 # start ledge, top at y=4
    l.ent("Start", 2, 4, Value=6)
    l.ent("Ray", 8, 4, 45, 3, K=3, Dir="Right")
    l.fill(30, 9, 30, 9)
    l.ent("FireBar", 30, 9, Length=3, Speed=70.0)
    l.fill(53, 1, 65, 3)               # far ledge, top at y=4
    l.ent("Plate", 53, 4, 2, 1, Weight=1, Target="A")
    l.ent("Ray", 60, 4, 5, 15, K=5, Dir="Up")
    l.fill(48, 16, 59, 17)             # high ledge, top at y=18
    l.ent("Gate", 55, 18, 1, 5, Id="A")
    l.ent("Exit", 50, 18, 1, 2)
    out[l.name] = l

    # Rocket levels.
    l = Level("Blast_Off", 40, 60,
              "Make 10, then JUMP on the launch pad! Hold JUMP to fly. Visit each planet as exactly its number.",
              "Rocket")
    l.fill(0, 0, 39, 1)
    l.ent("Start", 3, 2, Value=8)
    l.ent("Block", 8, 2, Value=1)
    l.ent("Block", 12, 2, Value=1)
    l.ent("LaunchPad", 18, 2, 2, 1)
    l.ent("Block", 18, 12, Value=1)
    l.ent("Planet", 6, 19, 4, 4, Number=11)
    l.ent("Block", 26, 24, Value=1)
    l.ent("Asteroid", 16, 28, 2, 2, DX=8.0, DY=0.0, Speed=2.0)
    l.ent("Planet", 29, 31, 4, 4, Number=12)
    l.ent("Block", 18, 38, Value=1)
    l.ent("Asteroid", 4, 36, 2, 2, DX=9.0, DY=2.0, Speed=2.5)
    l.ent("Planet", 10, 46, 4, 4, Number=13)
    out[l.name] = l

    l = Level("Planets", 60, 70,
              "Visit planets 14, 17 and 20. Too many blocks? SPLIT (S) drops one!", "Rocket")
    l.fill(0, 0, 59, 1)
    l.ent("Start", 5, 2, Value=10)
    l.ent("LaunchPad", 5, 2, 2, 1)
    l.ent("Block", 12, 12, Value=3)
    l.ent("Block", 22, 16, Value=1)
    l.ent("Asteroid", 32, 12, 2, 2, DX=0.0, DY=6.0, Speed=1.5)
    l.ent("Planet", 40, 18, 5, 5, Number=14)
    l.ent("Block", 37, 13, Value=1)        # spares, in case an asteroid
    l.ent("Block", 46, 15, Value=1)        # knocks a block off
    l.ent("Block", 46, 30, Value=3)
    l.fill(30, 34, 30, 34)
    l.ent("FireBar", 30, 34, Length=5, Speed=60.0)
    l.ent("Asteroid", 36, 40, 3, 3, DX=-10.0, DY=0.0, Speed=3.0)
    l.ent("Planet", 12, 36, 5, 5, Number=17)
    l.ent("Block", 19, 36, Value=1)
    l.ent("Block", 9, 33, Value=1)
    l.ent("Block", 8, 50, Value=2)
    l.ent("Block", 20, 54, Value=2)
    l.ent("Asteroid", 30, 52, 2, 2, DX=6.0, DY=6.0, Speed=3.0)
    l.ent("Planet", 46, 58, 5, 5, Number=20)
    l.ent("Block", 42, 55, Value=1)
    l.ent("Block", 53, 54, Value=1)
    out[l.name] = l

    l = Level("Tall_Order", 64, 16,
              "6 can be 1x6, 2x3, 3x2 or 6x1. Pick the right SHAPE (R) for each gap!")
    l.fill(0, 0, 63, 7)                # high ground, top at y=8
    l.ent("Start", 2, 8, Value=6)
    l.fill(10, 9, 24, 15)              # low roof: 1-tall tunnel at y=8
    l.fill(15, 7, 18, 7, "^")          # spikes in the tunnel floor
    l.fill(30, 10, 31, 15)             # wall with a 2-tall door at y=8..9
    l.clear(48, 2, 48, 7)              # 1-wide tube down...
    l.clear(49, 2, 60, 7)              # ...into a 6-tall cave
    l.ent("Exit", 58, 2, 1, 2)
    out[l.name] = l

    l = Level("Twelves_Canyon", 60, 34,
              "12 = 6x2 = 3x4 = 4x3, so Twelve can ride 6-rays, 4-rays and 3-rays!", "Rays")
    l.fill(0, 0, 59, 1)
    l.fill(21, 1, 44, 1, "L")
    l.ent("Start", 1, 2, Value=12)
    l.ent("Ray", 4, 2, 6, 12, K=6, Dir="Up")
    l.fill(10, 12, 20, 13)             # first ledge, top at y=14
    l.ent("Ray", 20, 14, 25, 4, K=4, Dir="Right")
    l.fill(32, 20, 32, 20)
    l.ent("FireBar", 32, 20, Length=3, Speed=60.0)
    l.fill(45, 12, 59, 13)             # far ledge, top at y=14
    l.ent("Ray", 52, 14, 3, 12, K=3, Dir="Up")
    l.fill(43, 24, 50, 25)             # top ledge, top at y=26
    l.ent("Exit", 46, 26, 1, 2)
    out[l.name] = l

    l = Level("Seven_Bridge", 70, 24,
              "Seven can only be 1x7 or 7x1. Go long to bridge the holes, go flat under the fire!")
    l.fill(0, 0, 69, 9)                # thick ground, top at y=10
    l.ent("Start", 2, 10, Value=4)
    l.ent("Block", 8, 10, Value=3)
    l.clear(18, 7, 22, 9)              # 5-wide spiky hole
    l.fill(18, 7, 22, 7, "^")
    l.clear(28, 7, 33, 9)              # 6-wide lava hole
    l.fill(28, 7, 33, 7, "L")
    l.ent("Checkpoint", 36, 10)
    l.fill(41, 16, 41, 16)
    l.ent("FireBar", 41, 16, Length=3, Speed=80.0)
    l.clear(46, 7, 51, 9)              # 6-wide spiky hole
    l.fill(46, 7, 51, 7, "^")
    l.clear(61, 1, 61, 9)              # 1-wide tube down...
    l.clear(62, 1, 68, 8)              # ...into a cave
    l.ent("Exit", 66, 1, 1, 2)
    out[l.name] = l

    l = Level("Eight_Express", 64, 34,
              "Eight is 2x4, 4x2 or 8x1. Each ray reshapes you to fit. An 8-ray is super fast!", "Rays")
    l.fill(0, 0, 63, 1)
    l.fill(14, 1, 63, 1, "L")
    l.ent("Start", 2, 2, Value=8)
    l.ent("Ray", 7, 2, 4, 14, K=4, Dir="Up")
    l.fill(11, 14, 18, 15)             # first ledge, top at y=16
    l.ent("Ray", 18, 16, 26, 8, K=8, Dir="Right")
    l.fill(44, 14, 51, 15)             # landing ledge, top at y=16
    l.ent("Ray", 50, 16, 2, 11, K=2, Dir="Up")
    l.fill(52, 24, 63, 25)             # top ledge, top at y=26
    l.ent("Exit", 60, 26, 1, 2)
    out[l.name] = l

    l = Level("Round_Trip", 52, 28,
              "Rays go every way! Six is 2x3 for a 3-ray or a 2-ray, and 1x6 for a 6-ray.", "Rays")
    l.fill(0, 0, 51, 0)
    l.fill(10, 1, 39, 1, "L")
    l.fill(0, 18, 9, 19)               # start ledge, top at y=20
    l.ent("Start", 2, 20, Value=6)
    l.ent("Ray", 10, 20, 30, 3, K=3, Dir="Right")
    l.fill(25, 15, 25, 15)
    l.ent("FireBar", 25, 15, Length=3, Speed=70.0)
    l.fill(40, 0, 51, 3)               # landing ledge, top at y=4
    l.ent("Ray", 40, 4, 2, 16, K=2, Dir="Down")
    l.ent("Ray", 10, 4, 30, 6, K=6, Dir="Left")
    l.ent("Block", 24, 4, Value=6)     # riders can only take blocks that keep 6 rows
    l.fill(0, 0, 9, 3)                 # home ledge, top at y=4
    l.ent("Exit", 3, 4, 1, 2)
    out[l.name] = l

    l = Level("Twos_Club", 54, 14,
              "Club doors let in a times table: the 2s club is 2, 4, 6, 8... Is 7 in the 2s club?")
    l.fill(0, 0, 53, 1)                # ground, top at y=2
    l.ent("Start", 2, 2, Value=1)
    l.ent("Block", 6, 2, Value=1)
    l.ent("NumberDoor", 10, 2, 1, 12, Number=2, Rule="Club")
    l.ent("Block", 14, 2, Value=1)
    l.ent("Block", 17, 2, Value=1)
    l.ent("NumberDoor", 21, 2, 1, 12, Number=2, Rule="Club")
    l.ent("Block", 25, 2, Value=1)
    l.ent("NumberDoor", 29, 2, 1, 12, Number=5, Rule="Club")
    l.ent("Block", 33, 2, Value=1)
    l.ent("NumberDoor", 37, 2, 1, 12, Number=3, Rule="Club")
    l.ent("Block", 40, 2, Value=1)     # makes 7: jump over it, or SPLIT 1 off after
    l.ent("NumberDoor", 44, 2, 1, 12, Number=2, Rule="Club")
    l.ent("Exit", 49, 2, 1, 2)
    out[l.name] = l

    l = Level("Magic_Doors", 60, 14,
              "A = door only lets that number in. Too big? SPLIT (S) off the right amount!")
    l.fill(0, 0, 59, 1)                # ground, top at y=2
    l.ent("Start", 2, 2, Value=8)      # 8 = 5 + 3
    l.ent("NumberDoor", 12, 2, 1, 12, Number=5)
    l.ent("Block", 18, 2, Value=4)     # 5 + 4 = 9 = 6 + 3
    l.ent("NumberDoor", 26, 2, 1, 12, Number=6)
    l.ent("Block", 32, 2, Value=4)     # 6 + 4 = 10
    l.ent("NumberDoor", 40, 2, 1, 12, Number=10)
    l.ent("Exit", 50, 2, 1, 2)
    out[l.name] = l

    l = Level("Octonaughty", 64, 14,
              "Uh oh, Octonaughty! 8 = 2 + 2 + 2 + 2. JUMP over the Terrible Twos!")
    l.fill(0, 0, 63, 1)                # ground, top at y=2
    l.ent("Start", 2, 2, Value=4)      # 4 + 1 + 1 = 6, not 8 like him
    l.ent("Checkpoint", 10, 2)
    l.ent("Block", 16, 2, Value=1)
    l.ent("Block", 20, 2, Value=1)
    l.ent("Octonaughty", 40, 2, 2, 4, Range=14.0, Interval=3.0)
    l.ent("Block", 48, 2, Value=1)     # spares, in case a Two took some
    l.ent("Block", 52, 2, Value=1)
    l.ent("Exit", 58, 2, 1, 2)
    out[l.name] = l

    # ------------------------------------------------ Races
    # Two lanes: the low one's floor at y=1, the high one's at y=7 (a road
    # deck at y=6), so a racer can be up to 5 rows tall. The game puts out
    # random gates in pairs, one per lane; JUMP hops between lanes.
    def race_track(l, length, mode, **fields):
        l.fill(0, 0, l.w - 1, 0)
        l.fill(0, 6, l.w - 1, 6)
        l.ent("Race", 0, 1, length, 6, Mode=mode, **fields)
        l.ent("Start", 3, 1, Value=1)

    l = Level("Number_Race", 104, 14,
              "Race! JUMP switches lanes. Pick the gates that make you as big as you can!",
              "Race")
    race_track(l, 96, "High", Speed=5.0, Star=40)
    out[l.name] = l

    # Endless, with a random goal. Below it both gates grow you; one never
    # past the goal. At double the goal you start again.
    l = Level("Exact_Finish", 100, 14,
              "Grow to the number on the sign! JUMP switches lanes. Too big and you start again.",
              "Race")
    race_track(l, 100, "Exact", Speed=4.0, GoalMin=5, GoalMax=20)
    out[l.name] = l

    # ------------------------------------------------ World 1: Number Meadow
    # Make the Number: count up, take away, and make 10. Each level is four
    # beats (teach, twist, combine, payoff) with a checkpoint between them,
    # and a goal number shown in the HUD.

    l = Level("Count_To_Five", 100, 14,
              "Count up to 5! Each block adds 1. Doors and flags want EXACTLY their number.",
              world=1, goal=5)
    l.fill(0, 0, 99, 1)                # ground, top at y=2
    l.ent("Start", 2, 2, Value=1)
    # Teach: 1 + 1 + 1 = 3 for the = 3 door.
    l.ent("Block", 7, 2, Value=1)
    l.fill(10, 2, 12, 2)               # a little hill
    l.ent("Block", 14, 2, Value=1)
    l.ent("NumberDoor", 17, 2, 1, 12, Number=3)
    l.ent("Checkpoint", 20, 2)
    # Twist: two blocks before an = 4 door. JUMP over one, or SPLIT it off.
    l.ent("Block", 24, 2, Value=1)
    l.ent("Block", 29, 2, Value=1)
    l.ent("NumberDoor", 34, 2, 1, 12, Number=4)
    l.ent("Checkpoint", 37, 2)
    # Combine: jump the spikes, climb for a block, mind the fire.
    l.fill(42, 1, 44, 1, "^")
    l.clear(42, 2, 44, 2)
    l.fill(49, 2, 51, 3)               # steps, top at y=4...
    l.fill(52, 2, 55, 5)               # ...and y=6
    l.ent("Block", 53, 6, Value=1)
    l.fill(56, 2, 57, 3)
    l.fill(64, 8, 64, 8)
    l.ent("FireBar", 64, 8, Length=3, Speed=60.0)
    l.ent("Checkpoint", 72, 2)
    # Payoff: the = 5 flag. A spare block waits past it, for anyone short.
    l.fill(78, 2, 80, 2)
    l.fill(81, 2, 83, 3)
    l.ent("Exit", 90, 2, 1, 2, Number=5)
    l.ent("Block", 95, 2, Value=1)
    out[l.name] = l

    l = Level("Stair_Builder", 34, 18,
              "Build a staircase to 10! Walk into the next step as its number. Then find blocks for the next one.",
              world=1, goal=1, camera="Fixed")
    l.fill(0, 0, 33, 1)                # ground, top at y=2
    l.fill(0, 2, 0, 17)                # walls
    l.fill(33, 2, 33, 17)
    l.ent("Stairs", 1, 2, 10, 10)      # steps 1-10 at x=1..10, climbing right
    l.ent("Start", 13, 2, Value=1)
    # Round 1: you are 1 already. Walk left into the first step.
    # Round 2: over a hill for a +1.
    l.scenery(2, 18, 2, 19, 2)
    l.ent("Block", 23, 2, Value=1, Round=2)
    # Round 3: one +1 up on a ledge, one on the ground.
    l.scenery(3, 17, 3, 21, 3, "=")
    l.ent("Block", 19, 4, Value=1, Round=3)
    l.ent("Block", 26, 2, Value=1, Round=3)
    # Round 4: a hill of steps, up and down, a +1 on the way up, at the
    # top and on the way down. (Every step is 2 tall, so there's no pit.)
    l.scenery(4, 16, 2, 17, 3)
    l.scenery(4, 18, 2, 19, 5)
    l.scenery(4, 20, 2, 21, 7)
    l.scenery(4, 22, 2, 23, 5)
    l.scenery(4, 24, 2, 25, 3)
    l.ent("Block", 16, 4, Value=1, Round=4)
    l.ent("Block", 20, 8, Value=1, Round=4)
    l.ent("Block", 25, 4, Value=1, Round=4)
    # Round 5: +2s now. A lava pit with a ledge over it.
    l.scenery(5, 18, 1, 23, 1, "L")
    l.scenery(5, 19, 3, 22, 3, "=")
    l.ent("Block", 20, 4, Value=2, Round=5)
    l.ent("Block", 27, 2, Value=2, Round=5)
    # Round 6: 1 + 2 + 2 + 1. Spiky dips, a hill and a high ledge.
    l.scenery(6, 16, 1, 17, 1, "^")
    l.scenery(6, 24, 1, 25, 1, "^")
    l.scenery(6, 19, 2, 20, 3)
    l.scenery(6, 21, 5, 24, 5, "=")
    l.ent("Block", 14, 2, Value=1, Round=6)
    l.ent("Block", 23, 6, Value=2, Round=6)
    l.ent("Block", 28, 2, Value=2, Round=6)
    # Round 7: 1 + 2 + 2 + 2. Ledges climbing up to the right.
    l.scenery(7, 16, 3, 19, 3, "=")
    l.scenery(7, 22, 5, 25, 5, "=")
    l.scenery(7, 28, 7, 31, 7, "=")
    l.ent("Block", 19, 4, Value=2, Round=7)
    l.ent("Block", 25, 6, Value=2, Round=7)
    l.ent("Block", 31, 8, Value=2, Round=7)
    # Round 8: +3s now: 1 + 3 + 1 + 3. Stepping stones over a spiky floor.
    l.scenery(8, 17, 1, 30, 1, "^")
    l.scenery(8, 18, 2, 20, 2)
    l.scenery(8, 23, 2, 25, 2)
    l.scenery(8, 28, 2, 30, 2)
    l.ent("Block", 20, 3, Value=3, Round=8)
    l.ent("Block", 25, 3, Value=1, Round=8)
    l.ent("Block", 30, 3, Value=3, Round=8)
    # Round 9: 1 + 3 + 3 + 2. A slab: one block on top, one in the crawl
    # tunnel under it (go flat with SHAPE), one beyond.
    l.scenery(9, 18, 4, 27, 6)
    l.scenery(9, 13, 3, 14, 3, "=")
    l.scenery(9, 15, 5, 16, 5, "=")
    l.ent("Block", 22, 7, Value=3, Round=9)
    l.ent("Block", 22, 2, Value=3, Round=9)
    l.ent("Block", 30, 2, Value=2, Round=9)
    # Round 10: 1 + 3 + 3 + 3. Across a lava lake on ledges.
    l.scenery(10, 17, 1, 30, 1, "L")
    l.scenery(10, 17, 3, 19, 3, "=")
    l.scenery(10, 21, 5, 23, 5, "=")
    l.scenery(10, 25, 3, 27, 3, "=")
    l.ent("Block", 18, 4, Value=3, Round=10)
    l.ent("Block", 22, 6, Value=3, Round=10)
    l.ent("Block", 26, 4, Value=3, Round=10)
    out[l.name] = l

    l = Level("Take_Away_Tunnel", 112, 16,
              "You are 10, but the flag wants 6. SPLIT to leave blocks behind: 10 - 4 = 6.",
              world=1, goal=6)
    l.fill(0, 0, 111, 1)               # ground, top at y=2
    l.ent("Start", 2, 2, Value=10)
    # Teach: 10 = 8 + 2. Leave the 2 at the = 8 door.
    l.ent("NumberDoor", 14, 2, 1, 14, Number=8)
    l.ent("Checkpoint", 18, 2)
    # Twist: a wall too high to jump. SPLIT off 2 by the wall: it falls
    # asleep on the "2" pad and makes a step. 8 - 2 = 6.
    l.ent("Plate", 27, 2, 2, 1, Weight=2, Target="Step")
    l.fill(30, 2, 34, 6)               # wall, top at y=7
    l.ent("Checkpoint", 40, 2)
    # Combine: hop the lava. It takes a block if you fall in.
    l.fill(46, 1, 48, 1, "L")
    l.fill(52, 1, 54, 1, "L")
    l.fill(58, 1, 60, 1, "L")
    l.fill(56, 9, 56, 9)
    l.ent("FireBar", 56, 9, Length=3, Speed=55.0)
    l.ent("Checkpoint", 72, 2)
    # Payoff: Octonaughty's Twos grab blocks. JUMP them, then the = 6 flag.
    l.ent("Octonaughty", 88, 2, 2, 4, Range=12.0, Interval=3.0)
    l.ent("Exit", 104, 2, 1, 2, Number=6)
    l.ent("Block", 108, 2, Value=1)
    l.ent("Block", 109, 2, Value=1)
    out[l.name] = l

    l = Level("Step_And_Crawl", 60, 16,
              "9 = 6 + 3. One of you is a STEP, then crawls under the = 3 door. Pads are places to wait!",
              world=1, goal=9)
    l.fill(0, 0, 59, 1)                # ground, top at y=2
    l.ent("Start", 2, 2, Value=6)
    l.ent("Block", 8, 2, Value=3)      # 6 + 3 = 9
    # A wall too high to jump, with a 1-tall crawl tunnel under it that only
    # 3 may use. Split 9 = 6 + 3: the 3 waits on the pad as a step, the 6
    # climbs over and rests on the pad on top, then the 3 crawls under.
    # (Make the 6 the step instead, and it can't get through the = 3 door.)
    l.ent("Plate", 21, 2, 2, 1, Weight=3, Target="Pad")
    l.fill(24, 3, 32, 7)               # wall, top at y=8, over a tunnel at y=2
    l.ent("NumberDoor", 28, 2, 1, 1, Number=3)
    l.ent("Plate", 29, 8, 2, 1, Weight=1, Target="Rest")
    l.ent("Checkpoint", 40, 2)
    l.ent("Exit", 52, 2, 1, 2, Number=9)
    out[l.name] = l

    l = Level("Over_And_Under", 64, 16,
              "Under needs 4 or more to cross the spikes. Over needs 3 for its plate. 7 = 4 + 3!",
              world=1, goal=7)
    l.fill(0, 0, 63, 1)                # ground, top at y=2
    l.ent("Start", 2, 2, Value=4)
    l.ent("Block", 6, 2, Value=3)      # 4 + 3 = 7
    l.fill(6, 3, 9, 3, "=")            # ledges up to the top: y=4...
    l.fill(11, 5, 14, 5, "=")          # ...and y=6
    l.fill(16, 3, 44, 7)               # the barrier, top at y=8...
    l.fill(20, 1, 22, 1, "^")          # ...over a 1-tall tunnel with a spiky dip
    # Each route's plate opens the other route's gate. The 4 (flat, 4x1)
    # crosses the dip and holds plate A, opening the top gate. The 3 goes
    # over and holds plate B, opening the tunnel gate for the 4.
    l.ent("Plate", 26, 2, 4, 1, Weight=4, Target="Top")
    l.ent("Gate", 34, 2, 1, 1, Id="Low")
    l.ent("Gate", 24, 8, 1, 6, Id="Top")
    l.ent("Plate", 38, 8, 2, 1, Weight=3, Target="Low")
    l.ent("Exit", 58, 2, 1, 2, Number=7)
    out[l.name] = l

    l = Level("Ten_Friends", 116, 22,
              "Make 10 to fly! 3 + 7 = 10 and 4 + 6 = 10. Then JUMP on the launch pad!",
              world=1, goal=10)
    l.fill(0, 0, 115, 1)               # ground, top at y=2
    l.ent("Start", 2, 2, Value=3)
    # Teach: 3 + 7 = 10 for the = 10 door.
    l.ent("Block", 8, 2, Value=7)
    l.ent("NumberDoor", 16, 2, 1, 20, Number=10)
    l.ent("Checkpoint", 19, 2)
    # Twist: an = 4 door, so 10 = 4 + 6. Then find 6 again for the next = 10.
    l.ent("NumberDoor", 26, 2, 1, 20, Number=4)
    l.ent("Block", 31, 2, Value=2)
    l.fill(35, 2, 38, 4)               # a shelf, top at y=5
    l.ent("Block", 36, 5, Value=4)
    l.ent("Block", 42, 2, Value=1)
    l.ent("NumberDoor", 47, 2, 1, 20, Number=10)
    l.ent("Checkpoint", 50, 2)
    # Combine: a low tunnel. 10 = 5 x 2, so go flat with SHAPE.
    l.fill(58, 4, 78, 21)              # roof: a 2-tall tunnel at y=2..3
    l.ent("Checkpoint", 84, 2)
    # Payoff: blast off as 10.
    l.ent("LaunchPad", 100, 2, 2, 1)
    out[l.name] = l

    # Training Ground is just the basics the Number Trail builds on. The
    # other levels above are shelved (not in the game) but kept, so they can
    # come back: Ride_The_Rays, Blast_Off, Tall_Order, Seven_Bridge,
    # Ray_Track, Teamwork, Eight_Express, Round_Trip, Twelves_Canyon,
    # Planets, Octonaughty, Number_Race, Exact_Finish.
    order = ["Hello_One", "Shape_Shifter", "Hot_Stuff", "Split_Up", "Twos_Club", "Magic_Doors",
             "Count_To_Five", "Stair_Builder", "Take_Away_Tunnel", "Step_And_Crawl", "Over_And_Under",
             "Ten_Friends"]
    return [out[n] for n in order]


# ---------------------------------------------------------------- LDtk JSON

def iid():
    return str(uuid.uuid4())


class Uids:
    def __init__(self):
        self.n = 1

    def __call__(self):
        self.n += 1
        return self.n


uid = Uids()


def field_def(ident, ftype, default):
    t = {"Int": ("F_Int", "V_Int"), "Float": ("F_Float", "V_Float"), "String": ("F_String", "V_String")}[ftype]
    return {
        "identifier": ident, "doc": None, "__type": ftype, "uid": uid(), "type": t[0],
        "isArray": False, "canBeNull": False, "arrayMinLength": None, "arrayMaxLength": None,
        "editorDisplayMode": "NameAndValue", "editorDisplayScale": 1, "editorDisplayPos": "Above",
        "editorLinkStyle": "StraightArrow", "editorDisplayColor": None, "editorAlwaysShow": False,
        "editorShowInWorld": True, "editorCutLongValues": True, "editorTextSuffix": None,
        "editorTextPrefix": None, "useForSmartColor": False, "exportToToc": False,
        "searchable": False, "min": None, "max": None, "regex": None, "acceptFileTypes": None,
        "defaultOverride": {"id": t[1], "params": [default]}, "textLanguageMode": None,
        "symmetricalRef": False, "autoChainRef": True, "allowOutOfLevelRef": True,
        "allowedRefs": "OnlySame", "allowedRefsEntityUid": None, "allowedRefTags": [],
        "tilesetUid": None,
    }


def entity_def(ident, color, w=1, h=1, resizable=False, fields=()):
    return {
        "identifier": ident, "uid": uid(), "tags": [], "exportToToc": False,
        "allowOutOfBounds": False, "doc": None, "width": w * GRID, "height": h * GRID,
        "resizableX": resizable, "resizableY": resizable, "minWidth": None, "maxWidth": None,
        "minHeight": None, "maxHeight": None, "keepAspectRatio": False, "tileOpacity": 1,
        "fillOpacity": 0.6, "lineOpacity": 1, "hollow": False, "color": color,
        "renderMode": "Rectangle", "showName": True, "tilesetId": None,
        "tileRenderMode": "FitInside", "tileRect": None, "uiTileRect": None,
        "nineSliceBorders": [], "maxCount": 0, "limitScope": "PerLevel",
        "limitBehavior": "MoveLastOne", "pivotX": 0, "pivotY": 0,
        "fieldDefs": [field_def(*f) for f in fields],
    }


def layer_def(ident, ltype, int_values=()):
    return {
        "__type": ltype, "identifier": ident, "type": ltype, "uid": uid(), "doc": None,
        "uiColor": None, "gridSize": GRID, "guideGridWid": 0, "guideGridHei": 0,
        "displayOpacity": 1, "inactiveOpacity": 0.6, "hideInList": False,
        "hideFieldsWhenInactive": False, "canSelectWhenInactive": True,
        "renderInWorldView": True, "pxOffsetX": 0, "pxOffsetY": 0, "parallaxFactorX": 0,
        "parallaxFactorY": 0, "parallaxScaling": True, "requiredTags": [], "excludedTags": [],
        "autoTilesKilledByOtherLayerUid": None, "uiFilterTags": [], "useAsyncRender": False,
        "intGridValues": [
            {"value": v, "identifier": n, "color": c, "tile": None, "groupUid": 0}
            for v, n, c in int_values
        ],
        "intGridValuesGroups": [], "autoRuleGroups": [], "autoSourceLayerDefUid": None,
        "tilesetDefUid": None, "tilePivotX": 0, "tilePivotY": 0, "biomeFieldUid": None,
    }


def field_inst(fdef, value):
    return {
        "__identifier": fdef["identifier"], "__type": fdef["__type"], "__value": value,
        "__tile": None, "defUid": fdef["uid"],
        "realEditorValues": [{"id": fdef["defaultOverride"]["id"], "params": [value]}],
    }


def build():
    terrain = layer_def("Terrain", "IntGrid", [
        (1, "Solid", "#7A5230"), (2, "Lava", "#FF5A1F"),
        (3, "Spikes", "#9AA0A6"), (4, "Platform", "#C8A36A"),
    ])
    entities_layer = layer_def("Entities", "Entities")
    edefs = {d["identifier"]: d for d in [
        entity_def("Start", "#E8262B", fields=[("Value", "Int", 1)]),
        entity_def("Block", "#FFD21F",
                   fields=[("Value", "Int", 1), ("Op", "String", ""), ("Round", "Int", 0),
                           ("Bundle", "Int", 0), ("Of", "Int", 0)]),
        entity_def("Stairs", "#E8262B", w=6, h=6, resizable=True),
        entity_def("Scenery", "#7A5230", resizable=True,
                   fields=[("Round", "Int", 1), ("Tile", "String", "Solid")]),
        entity_def("Checkpoint", "#3DB54A"),
        entity_def("Exit", "#FFFFFF", h=2, fields=[("Number", "Int", 0)]),
        entity_def("FireBar", "#FF8C00", fields=[("Length", "Int", 4), ("Speed", "Float", 90.0)]),
        entity_def("CopyPad", "#FFD633", w=2, resizable=True,
                   fields=[("Times", "Int", 2)]),
        entity_def("Plate", "#2EB7E8", resizable=True,
                   fields=[("Weight", "Int", 2), ("Target", "String", "A"),
                           ("Group", "String", "")]),
        entity_def("Gate", "#6A4BA3", resizable=True, fields=[("Id", "String", "A")]),
        entity_def("Ray", "#F7931E", w=2, h=6, resizable=True,
                   fields=[("K", "Int", 2), ("Dir", "String", "Up")]),
        entity_def("LaunchPad", "#9AA0A6", w=2),
        entity_def("Planet", "#2EB7E8", w=4, h=4, resizable=True, fields=[("Number", "Int", 11)]),
        entity_def("Asteroid", "#80766E", w=2, h=2, resizable=True,
                   fields=[("DX", "Float", 0.0), ("DY", "Float", 0.0), ("Speed", "Float", 2.0)]),
        entity_def("NumberDoor", "#F7931E", h=4, resizable=True,
                   fields=[("Number", "Int", 2), ("Rule", "String", "Equal"),
                           ("Cols", "Int", 0)]),
        entity_def("Race", "#D94C59", w=20, h=6, resizable=True,
                   fields=[("Mode", "String", "High"), ("Speed", "Float", 5.0),
                           ("Star", "Int", 0), ("Seed", "Int", 0),
                           ("GoalMin", "Int", 5), ("GoalMax", "Int", 20)]),
        entity_def("Octonaughty", "#E5007E", w=2, h=4,
                   fields=[("Range", "Float", 12.0), ("Interval", "Float", 1.8)]),
    ]}
    hint_def = field_def("Hint", "String", "")
    kind_def = field_def("Kind", "String", "Land")
    world_def = field_def("World", "Int", 0)
    goal_def = field_def("Goal", "Int", 0)
    camera_def = field_def("Camera", "String", "")

    lvls = []
    world_x = 0
    for lv in levels():
        lvl_uid = uid()
        px_w, px_h = lv.w * GRID, lv.h * GRID
        csv = []
        for row in range(lv.h):          # LDtk rows go top-down
            y = lv.h - 1 - row
            csv.extend(TERRAIN.get(lv.cells[y][x], 0) for x in range(lv.w))
        insts = []
        for kind, x, y, w, h, fields in lv.ents:
            d = edefs[kind]
            top_row = lv.h - (y + h)     # y-up bottom-left → LDtk top-left
            px = [x * GRID, top_row * GRID]
            fis = []
            for fd in d["fieldDefs"]:
                val = fields.get(fd["identifier"], fd["defaultOverride"]["params"][0])
                fis.append(field_inst(fd, val))
            insts.append({
                "__identifier": kind, "__grid": [x, top_row], "__pivot": [0, 0], "__tags": [],
                "__tile": None, "__smartColor": d["color"], "iid": iid(),
                "width": w * GRID, "height": h * GRID, "defUid": d["uid"], "px": px,
                "fieldInstances": fis, "__worldX": world_x + px[0], "__worldY": px[1],
            })

        def layer_inst(ldef, **extra):
            base = {
                "__identifier": ldef["identifier"], "__type": ldef["type"], "__cWid": lv.w,
                "__cHei": lv.h, "__gridSize": GRID, "__opacity": 1, "__pxTotalOffsetX": 0,
                "__pxTotalOffsetY": 0, "__tilesetDefUid": None, "__tilesetRelPath": None,
                "iid": iid(), "levelId": lvl_uid, "layerDefUid": ldef["uid"], "pxOffsetX": 0,
                "pxOffsetY": 0, "visible": True, "optionalRules": [], "intGridCsv": [],
                "autoLayerTiles": [], "seed": 1, "overrideTilesetUid": None, "gridTiles": [],
                "entityInstances": [],
            }
            base.update(extra)
            return base

        lvls.append({
            "identifier": lv.name, "iid": iid(), "uid": lvl_uid, "worldX": world_x,
            "worldY": 0, "worldDepth": 0, "pxWid": px_w, "pxHei": px_h,
            "__bgColor": {"Land": "#9FD8F5", "Rays": "#FFD6AA", "Rocket": "#0E1028", "Race": "#CEEEC4"}[lv.kind], "bgColor": None, "useAutoIdentifier": False,
            "bgRelPath": None, "bgPos": None, "bgPivotX": 0.5, "bgPivotY": 0.5,
            "__smartColor": "#ADADB5", "__bgPos": None, "externalRelPath": None,
            "fieldInstances": [field_inst(hint_def, lv.hint), field_inst(kind_def, lv.kind),
                               field_inst(world_def, lv.world), field_inst(goal_def, lv.goal),
                               field_inst(camera_def, lv.camera)],
            "layerInstances": [
                layer_inst(entities_layer, entityInstances=insts),
                layer_inst(terrain, intGridCsv=csv),
            ],
            "__neighbours": [],
        })
        world_x += px_w + 4 * GRID

    return {
        "__header__": {
            "fileType": "LDtk Project JSON", "app": "LDtk", "doc": "https://ldtk.io/json",
            "schema": "https://ldtk.io/files/JSON_SCHEMA.json",
            "appAuthor": "Sebastien 'deepnight' Benard", "appVersion": "1.5.3",
            "url": "https://ldtk.io",
        },
        "iid": iid(), "jsonVersion": "1.5.3", "appBuildId": 473703, "nextUid": uid() + 1,
        "identifierStyle": "Capitalize", "toc": [], "worldLayout": "LinearHorizontal",
        "worldGridWidth": 256, "worldGridHeight": 256, "defaultLevelWidth": 40 * GRID,
        "defaultLevelHeight": 14 * GRID, "defaultPivotX": 0, "defaultPivotY": 0,
        "defaultGridSize": GRID, "defaultEntityWidth": GRID, "defaultEntityHeight": GRID,
        "bgColor": "#40465B", "defaultLevelBgColor": "#9FD8F5", "minifyJson": False,
        "externalLevels": False, "exportTiled": False, "simplifiedExport": False,
        "imageExportMode": "None", "exportLevelBg": True, "pngFilePattern": None,
        "backupOnSave": False, "backupLimit": 10, "backupRelPath": None,
        "levelNamePattern": "Level_%idx", "tutorialDesc": None, "customCommands": [],
        "flags": [],
        "defs": {
            "layers": [entities_layer, terrain], "entities": list(edefs.values()),
            "tilesets": [], "enums": [], "externalEnums": [], "levelFields": [hint_def, kind_def, world_def, goal_def, camera_def],
        },
        "levels": lvls, "worlds": [], "dummyWorldIid": iid(),
    }


if __name__ == "__main__":
    if "--print" in sys.argv:
        for lv in levels():
            print(f"== {lv.name}\n{lv.ascii()}\n")
            for r in sorted({f["Round"] for k, *_, f in lv.ents if f.get("Round", 0) > 0}):
                print(f"-- {lv.name}, round {r}\n{lv.ascii(r)}\n")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(build(), indent=1))
    print(f"wrote {OUT}")
