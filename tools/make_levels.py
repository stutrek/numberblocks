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
    Block      Value:Int (pickup worth this many blocks)
    Checkpoint
    Exit       (2 tiles tall)
    FireBar    Length:Int (fireballs), Speed:Float (degrees/second, - = anticlockwise)
    Plate      resizable width; Weight:Int, Target:String (gate id)
    Gate       resizable; Id:String
  Level field "Hint": String shown at the top of the screen.
"""
import json
import sys
import uuid
from pathlib import Path

GRID = 32
OUT = Path(__file__).resolve().parent.parent / "assets" / "levels" / "world.ldtk"

TERRAIN = {"#": 1, "L": 2, "^": 3, "=": 4}


class Level:
    def __init__(self, name, w, h, hint):
        self.name, self.w, self.h, self.hint = name, w, h, hint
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

    def ascii(self):
        grid = [row[:] for row in self.cells]
        marks = {"Start": "S", "Block": None, "Checkpoint": "C", "Exit": "E",
                 "FireBar": "F", "Plate": "p", "Gate": "g"}
        for kind, x, y, w, h, f in self.ents:
            m = marks[kind] or str(f.get("Value", 1))[-1]
            for yy in range(y, y + h):
                for xx in range(x, x + w):
                    grid[yy][xx] = m
        return "\n".join("".join(r) for r in reversed(grid))


def levels():
    out = []

    # 1: move, jump, collect.
    l = Level("Hello_One", 46, 12, "Move with the arrows, jump with Space. Collect blocks to grow!")
    l.fill(0, 0, 45, 0)
    l.ent("Start", 2, 1, Value=1)
    l.ent("Block", 6, 1, Value=1)
    l.fill(12, 1, 16, 2)
    l.ent("Block", 14, 3, Value=1)
    l.fill(24, 1, 28, 4)
    l.ent("Block", 26, 5, Value=1)
    l.ent("Block", 33, 1, Value=1)
    l.fill(37, 1, 45, 2)
    l.fill(40, 3, 45, 3)
    l.ent("Exit", 43, 4, 1, 2)
    out.append(l)

    # 2: reshape. Flat to cross a spiky pit under a low ceiling, thin to drop down a tube.
    l = Level("Shape_Shifter", 60, 14,
              "Press R to change shape. Go flat under low roofs, go thin down tubes!")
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
    out.append(l)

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
    out.append(l)

    # 4: split, wait, plates.
    l = Level("Split_Up", 40, 14,
              "Press S to split. Press W to make a piece wait. Plates open gates!")
    l.fill(0, 0, 39, 1)
    l.ent("Start", 2, 2, Value=4)
    l.ent("Plate", 11, 2, 2, 1, Weight=2, Target="A")
    l.ent("Gate", 22, 2, 1, 4, Id="A")
    l.fill(22, 6, 22, 13)
    l.ent("Exit", 35, 2, 1, 2)
    out.append(l)

    # 5: teamwork. Stand on a parked piece to reach a ledge, weigh down the plate.
    l = Level("Teamwork", 44, 14,
              "Park a piece by the wall and jump on its head! Tab switches pieces.")
    l.fill(0, 0, 43, 1)
    l.ent("Start", 2, 2, Value=2)
    l.ent("Block", 8, 2, Value=4)
    l.fill(18, 2, 24, 6)           # big block, top at y=7
    l.clear(18, 2, 24, 4)          # passage through it...
    l.ent("Gate", 18, 2, 1, 3, Id="A")   # ...blocked by a gate
    l.ent("Plate", 20, 7, 2, 1, Weight=3, Target="A")
    l.ent("Exit", 40, 2, 1, 2)
    out.append(l)

    return out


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
        entity_def("Block", "#FFD21F", fields=[("Value", "Int", 1)]),
        entity_def("Checkpoint", "#3DB54A"),
        entity_def("Exit", "#FFFFFF", h=2),
        entity_def("FireBar", "#FF8C00", fields=[("Length", "Int", 4), ("Speed", "Float", 90.0)]),
        entity_def("Plate", "#2EB7E8", resizable=True,
                   fields=[("Weight", "Int", 2), ("Target", "String", "A")]),
        entity_def("Gate", "#6A4BA3", resizable=True, fields=[("Id", "String", "A")]),
    ]}
    hint_def = field_def("Hint", "String", "")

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
            "__bgColor": "#9FD8F5", "bgColor": None, "useAutoIdentifier": False,
            "bgRelPath": None, "bgPos": None, "bgPivotX": 0.5, "bgPivotY": 0.5,
            "__smartColor": "#ADADB5", "__bgPos": None, "externalRelPath": None,
            "fieldInstances": [field_inst(hint_def, lv.hint)],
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
            "tilesets": [], "enums": [], "externalEnums": [], "levelFields": [hint_def],
        },
        "levels": lvls, "worlds": [], "dummyWorldIid": iid(),
    }


if __name__ == "__main__":
    if "--print" in sys.argv:
        for lv in levels():
            print(f"== {lv.name}\n{lv.ascii()}\n")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(build(), indent=1))
    print(f"wrote {OUT}")
