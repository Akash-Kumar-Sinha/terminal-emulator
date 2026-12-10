#!/usr/bin/env python3
"""
Akssora UI Typeface Engineering & TrueType (.ttf) Compiler.

Generates editable JSON glyph sources and compiles valid, standards-compliant
TrueType (.ttf) fonts for four weights:
  - Regular (400)
  - Medium (500)
  - SemiBold (600)
  - Bold (700)
"""

import json
import math
import os
import struct
from pathlib import Path

UPEM = 1000
ASCENDER = 920
DESCENDER = -230
LINE_GAP = 0
CAP_HEIGHT = 720
X_HEIGHT = 530

WEIGHTS = [
    ("Regular", 400, 78, 72, "AkssoraUI-Regular.ttf"),
    ("Medium", 500, 96, 88, "AkssoraUI-Medium.ttf"),
    ("SemiBold", 600, 114, 104, "AkssoraUI-SemiBold.ttf"),
    ("Bold", 700, 134, 122, "AkssoraUI-Bold.ttf"),
]


def signed_area(pts):
    area = 0.0
    n = len(pts)
    for i in range(n):
        x1, y1 = pts[i][0], pts[i][1]
        x2, y2 = pts[(i + 1) % n][0], pts[(i + 1) % n][1]
        area += x1 * y2 - x2 * y1
    return area * 0.5


def ensure_cw(pts):
    # TrueType outer contours must be clockwise (negative signed area in Y-up).
    if signed_area(pts) > 0:
        return list(reversed(pts))
    return pts


def ensure_ccw(pts):
    # TrueType inner holes must be counter-clockwise (positive signed area in Y-up).
    if signed_area(pts) < 0:
        return list(reversed(pts))
    return pts


def rect(x0, y0, x1, y1, hole=False):
    pts = [
        (round(x0), round(y0), True),
        (round(x0), round(y1), True),
        (round(x1), round(y1), True),
        (round(x1), round(y0), True),
    ]
    return ensure_ccw(pts) if hole else ensure_cw(pts)


def poly(points, hole=False):
    pts = [(round(x), round(y), True) for (x, y) in points]
    return ensure_ccw(pts) if hole else ensure_cw(pts)


def diag_bar(x0, y0, x1, y1, thickness, hole=False):
    dx = x1 - x0
    dy = y1 - y0
    length = math.hypot(dx, dy)
    if length < 1e-6:
        return rect(x0, y0, x0 + thickness, y0 + thickness, hole=hole)
    nx = -dy / length * (thickness * 0.5)
    ny = dx / length * (thickness * 0.5)
    return poly(
        [
            (x0 + nx, y0 + ny),
            (x1 + nx, y1 + ny),
            (x1 - nx, y1 - ny),
            (x0 - nx, y0 - ny),
        ],
        hole=hole,
    )


def oval(cx, cy, rx, ry, hole=False, n=16):
    # Smooth quadratic TrueType spline approximating an ellipse/superellipse.
    pts = []
    for i in range(n):
        a0 = 2.0 * math.pi * i / n
        a1 = 2.0 * math.pi * ((i + 0.5) % n) / n
        # On-curve point at a0, off-curve control at a1 scaled by sec(pi/n)
        sec = 1.0 / math.cos(math.pi / n)
        pts.append((round(cx + rx * math.cos(a0)), round(cy + ry * math.sin(a0)), True))
        pts.append((round(cx + rx * sec * math.cos(a1)), round(cy + ry * sec * math.sin(a1)), False))
    return ensure_ccw(pts) if hole else ensure_cw(pts)


def ring(cx, cy, rx_out, ry_out, rx_in, ry_in):
    return [oval(cx, cy, rx_out, ry_out, hole=False), oval(cx, cy, rx_in, ry_in, hole=True)]


def arc_c_shape(cx, cy, rx_out, ry_out, rx_in, ry_in, gap_deg=64):
    # Open C-shaped ring with gap on the right (around 0 degrees).
    start = math.radians(gap_deg * 0.5)
    end = math.radians(360.0 - gap_deg * 0.5)
    steps = 14
    pts = []
    for i in range(steps + 1):
        a = start + (end - start) * (i / steps)
        pts.append((round(cx + rx_out * math.cos(a)), round(cy + ry_out * math.sin(a)), True))
    for i in range(steps, -1, -1):
        a = start + (end - start) * (i / steps)
        pts.append((round(cx + rx_in * math.cos(a)), round(cy + ry_in * math.sin(a)), True))
    return ensure_cw(pts)


def arc_u_shape(x0, x1, y_top, y_bot, sw, hw):
    cx = (x0 + x1) * 0.5
    rx_out = (x1 - x0) * 0.5
    ry_out = rx_out * 0.9
    cy = y_bot + ry_out
    rx_in = max(20, rx_out - sw)
    ry_in = max(20, ry_out - hw)
    steps = 10
    pts = [(round(x0), round(y_top), True)]
    for i in range(steps + 1):
        a = math.pi + math.pi * (i / steps)
        pts.append((round(cx + rx_out * math.cos(a)), round(cy + ry_out * math.sin(a)), True))
    pts.append((round(x1), round(y_top), True))
    pts.append((round(x1 - sw), round(y_top), True))
    for i in range(steps, -1, -1):
        a = math.pi + math.pi * (i / steps)
        pts.append((round(cx + rx_in * math.cos(a)), round(cy + ry_in * math.sin(a)), True))
    pts.append((round(x0 + sw), round(y_top), True))
    return ensure_cw(pts)


def arc_n_arch(x0, x1, y_bot, y_top, sw, hw):
    cx = (x0 + x1) * 0.5
    rx_out = (x1 - x0) * 0.5
    ry_out = min(rx_out * 0.9, (y_top - y_bot) * 0.55)
    cy = y_top - ry_out
    rx_in = max(20, rx_out - sw)
    ry_in = max(20, ry_out - hw)
    steps = 10
    pts = [(round(x0), round(y_bot), True)]
    pts.append((round(x0), round(cy), True))
    for i in range(steps + 1):
        a = math.pi - math.pi * (i / steps)
        pts.append((round(cx + rx_out * math.cos(a)), round(cy + ry_out * math.sin(a)), True))
    pts.append((round(x1), round(y_bot), True))
    pts.append((round(x1 - sw), round(y_bot), True))
    for i in range(steps, -1, -1):
        a = math.pi - math.pi * (i / steps)
        pts.append((round(cx + rx_in * math.cos(a)), round(cy + ry_in * math.sin(a)), True))
    pts.append((round(x0 + sw), round(y_bot), True))
    return ensure_cw(pts)


def build_glyphs(sw, hw):
    """Build complete glyph dictionary: codepoint -> (name, advance, contours)."""
    g = {}
    cap = CAP_HEIGHT
    xh = X_HEIGHT
    desc = -195
    sb = 56  # standard side bearing

    def add(cp, name, adv, contours):
        g[cp] = (name, round(adv), contours)

    # .notdef (stored separately as glyph 0)
    notdef = (
        ".notdef",
        600,
        [rect(60, 0, 540, cap), rect(60 + sw, hw, 540 - sw, cap - hw, hole=True)],
    )

    # Space
    add(0x0020, "space", 270, [])

    # ── Uppercase A-Z ────────────────────────────────────────────────────────
    # A
    add(
        ord("A"),
        "A",
        650,
        [
            diag_bar(52, 0, 325 - sw * 0.3, cap, sw),
            diag_bar(325 + sw * 0.3, cap, 598, 0, sw),
            rect(165, 220, 485, 220 + hw),
        ],
    )
    # B
    add(
        ord("B"),
        "B",
        610,
        [
            rect(sb, 0, sb + sw, cap),
            rect(sb, cap - hw, 420, cap),
            rect(sb, cap * 0.52 - hw * 0.5, 430, cap * 0.52 + hw * 0.5),
            rect(sb, 0, 440, hw),
            oval(420, (cap + cap * 0.52) * 0.5, 130, (cap - cap * 0.52) * 0.5, n=12),
            oval(415, (cap + cap * 0.52) * 0.5, 130 - sw, (cap - cap * 0.52) * 0.5 - hw, hole=True, n=12),
            oval(435, cap * 0.26, 135, cap * 0.26, n=12),
            oval(430, cap * 0.26, 135 - sw, cap * 0.26 - hw, hole=True, n=12),
        ],
    )
    # C
    add(
        ord("C"),
        "C",
        630,
        [arc_c_shape(340, cap * 0.5, 285, cap * 0.5, 285 - sw, cap * 0.5 - hw, gap_deg=72)],
    )
    # D
    add(
        ord("D"),
        "D",
        650,
        [
            poly(
                [
                    (sb, 0),
                    (sb, cap),
                    (340, cap),
                    (520, cap - 95),
                    (588, cap * 0.5),
                    (520, 95),
                    (340, 0),
                ]
            ),
            poly(
                [
                    (sb + sw, hw),
                    (sb + sw, cap - hw),
                    (330, cap - hw),
                    (460, cap - 125),
                    (588 - sw, cap * 0.5),
                    (460, 125),
                    (330, hw),
                ],
                hole=True,
            ),
        ],
    )
    # E
    add(
        ord("E"),
        "E",
        560,
        [
            rect(sb, 0, sb + sw, cap),
            rect(sb, cap - hw, 504, cap),
            rect(sb, cap * 0.52 - hw * 0.5, 455, cap * 0.52 + hw * 0.5),
            rect(sb, 0, 510, hw),
        ],
    )
    # F
    add(
        ord("F"),
        "F",
        530,
        [
            rect(sb, 0, sb + sw, cap),
            rect(sb, cap - hw, 480, cap),
            rect(sb, cap * 0.50 - hw * 0.5, 435, cap * 0.50 + hw * 0.5),
        ],
    )
    # G
    add(
        ord("G"),
        "G",
        670,
        [
            arc_c_shape(350, cap * 0.5, 295, cap * 0.5, 295 - sw, cap * 0.5 - hw, gap_deg=68),
            rect(370, cap * 0.45 - hw, 635, cap * 0.45),
            rect(635 - sw, 0, 635, cap * 0.45),
        ],
    )
    # H
    add(
        ord("H"),
        "H",
        670,
        [
            rect(sb, 0, sb + sw, cap),
            rect(670 - sb - sw, 0, 670 - sb, cap),
            rect(sb, cap * 0.51 - hw * 0.5, 670 - sb, cap * 0.51 + hw * 0.5),
        ],
    )
    # I (distinct serifs so it never confuses with l or 1)
    add(
        ord("I"),
        "I",
        350,
        [
            rect(175 - sw * 0.5, 0, 175 + sw * 0.5, cap),
            rect(60, cap - hw, 290, cap),
            rect(60, 0, 290, hw),
        ],
    )
    # J
    add(
        ord("J"),
        "J",
        470,
        [
            rect(410 - sw, 150, 410, cap),
            arc_u_shape(60, 410, 220, 0, sw, hw),
        ],
    )
    # K
    add(
        ord("K"),
        "K",
        600,
        [
            rect(sb, 0, sb + sw, cap),
            diag_bar(sb + sw * 0.6, cap * 0.43, 540, cap, sw),
            diag_bar(235, cap * 0.56, 555, 0, sw),
        ],
    )
    # L
    add(ord("L"), "L", 510, [rect(sb, 0, sb + sw, cap), rect(sb, 0, 465, hw)])
    # M
    add(
        ord("M"),
        "M",
        810,
        [
            rect(sb, 0, sb + sw, cap),
            rect(810 - sb - sw, 0, 810 - sb, cap),
            diag_bar(sb + sw * 0.45, cap - 10, 405, 170, sw * 0.9),
            diag_bar(405, 170, 810 - sb - sw * 0.45, cap - 10, sw * 0.9),
        ],
    )
    # N
    add(
        ord("N"),
        "N",
        680,
        [
            rect(sb, 0, sb + sw, cap),
            rect(680 - sb - sw, 0, 680 - sb, cap),
            diag_bar(sb + sw * 0.5, cap - 15, 680 - sb - sw * 0.5, 15, sw * 0.92),
        ],
    )
    # O (pure geometric oval, no slash)
    add(ord("O"), "O", 700, ring(350, cap * 0.5, 298, cap * 0.5, 298 - sw, cap * 0.5 - hw))
    # P
    add(
        ord("P"),
        "P",
        590,
        [
            rect(sb, 0, sb + sw, cap),
            rect(sb, cap - hw, 390, cap),
            rect(sb, cap * 0.46, 390, cap * 0.46 + hw),
            oval(390, (cap + cap * 0.46) * 0.5, 145, (cap - cap * 0.46) * 0.5, n=12),
            oval(385, (cap + cap * 0.46) * 0.5, 145 - sw, (cap - cap * 0.46) * 0.5 - hw, hole=True, n=12),
        ],
    )
    # Q
    add(
        ord("Q"),
        "Q",
        700,
        ring(350, cap * 0.5, 298, cap * 0.5, 298 - sw, cap * 0.5 - hw)
        + [diag_bar(390, 160, 625, -45, sw * 0.9)],
    )
    # R
    add(
        ord("R"),
        "R",
        620,
        [
            rect(sb, 0, sb + sw, cap),
            rect(sb, cap - hw, 395, cap),
            rect(sb, cap * 0.47, 395, cap * 0.47 + hw),
            oval(395, (cap + cap * 0.47) * 0.5, 145, (cap - cap * 0.47) * 0.5, n=12),
            oval(390, (cap + cap * 0.47) * 0.5, 145 - sw, (cap - cap * 0.47) * 0.5 - hw, hole=True, n=12),
            diag_bar(365, cap * 0.49, 570, 0, sw),
        ],
    )
    # S
    add(
        ord("S"),
        "S",
        570,
        [
            poly(
                [
                    (505, cap - 110),
                    (435, cap),
                    (170, cap),
                    (65, cap - 125),
                    (65, cap * 0.58),
                    (175, cap * 0.48),
                    (405, cap * 0.42),
                    (465, cap * 0.34),
                    (465, 115),
                    (395, hw),
                    (150, hw),
                    (75, 110),
                    (45, 70),
                    (135, 0),
                    (425, 0),
                    (525, 115),
                    (525, cap * 0.37),
                    (425, cap * 0.49),
                    (185, cap * 0.56),
                    (128, cap * 0.62),
                    (128, cap - 115),
                    (195, cap - hw),
                    (415, cap - hw),
                    (475, cap - 140),
                ]
            )
        ],
    )
    # T
    add(
        ord("T"),
        "T",
        560,
        [rect(280 - sw * 0.5, 0, 280 + sw * 0.5, cap), rect(24, cap - hw, 536, cap)],
    )
    # U
    add(ord("U"), "U", 660, [arc_u_shape(sb, 660 - sb, cap, 0, sw, hw)])
    # V
    add(
        ord("V"),
        "V",
        630,
        [
            diag_bar(48, cap, 315 - sw * 0.3, 0, sw),
            diag_bar(315 + sw * 0.3, 0, 582, cap, sw),
        ],
    )
    # W
    add(
        ord("W"),
        "W",
        890,
        [
            diag_bar(44, cap, 230, 0, sw * 0.92),
            diag_bar(230, 0, 445, cap * 0.72, sw * 0.88),
            diag_bar(445, cap * 0.72, 660, 0, sw * 0.88),
            diag_bar(660, 0, 846, cap, sw * 0.92),
        ],
    )
    # X
    add(
        ord("X"),
        "X",
        610,
        [diag_bar(55, cap, 555, 0, sw), diag_bar(55, 0, 555, cap, sw)],
    )
    # Y
    add(
        ord("Y"),
        "Y",
        590,
        [
            rect(295 - sw * 0.5, 0, 295 + sw * 0.5, cap * 0.45),
            diag_bar(48, cap, 295, cap * 0.43, sw),
            diag_bar(542, cap, 295, cap * 0.43, sw),
        ],
    )
    # Z
    add(
        ord("Z"),
        "Z",
        580,
        [
            rect(52, cap - hw, 528, cap),
            rect(46, 0, 534, hw),
            diag_bar(515, cap - hw * 0.6, 65, hw * 0.6, sw),
        ],
    )

    # ── Lowercase a-z ────────────────────────────────────────────────────────
    # a (double-story for crisp legibility)
    add(
        ord("a"),
        "a",
        540,
        [
            arc_n_arch(80, 480, xh * 0.55, xh, sw * 0.9, hw),
            rect(480 - sw, 0, 480, xh * 0.68),
            oval(255, xh * 0.28, 200, xh * 0.28, n=12),
            oval(255, xh * 0.28, 200 - sw, xh * 0.28 - hw, hole=True, n=12),
        ],
    )
    # b
    add(
        ord("b"),
        "b",
        580,
        [rect(sb, 0, sb + sw, cap)]
        + ring(320, xh * 0.5, 205, xh * 0.5, 205 - sw, xh * 0.5 - hw),
    )
    # c
    add(
        ord("c"),
        "c",
        500,
        [arc_c_shape(275, xh * 0.5, 220, xh * 0.5, 220 - sw, xh * 0.5 - hw, gap_deg=76)],
    )
    # d
    add(
        ord("d"),
        "d",
        580,
        [rect(580 - sb - sw, 0, 580 - sb, cap)]
        + ring(260, xh * 0.5, 205, xh * 0.5, 205 - sw, xh * 0.5 - hw),
    )
    # e (generous open eye + horizontal crossbar)
    add(
        ord("e"),
        "e",
        530,
        [
            arc_c_shape(270, xh * 0.5, 218, xh * 0.5, 218 - sw, xh * 0.5 - hw, gap_deg=60),
            rect(65, xh * 0.52 - hw * 0.45, 482, xh * 0.52 + hw * 0.45),
        ],
    )
    # f
    add(
        ord("f"),
        "f",
        350,
        [
            rect(130, 0, 130 + sw, cap - 90),
            arc_n_arch(130, 330, cap - 180, cap, sw, hw),
            rect(45, xh - hw, 295, xh),
        ],
    )
    # g (single-story clean descender)
    add(
        ord("g"),
        "g",
        580,
        ring(265, xh * 0.5, 205, xh * 0.5, 205 - sw, xh * 0.5 - hw)
        + [
            rect(580 - sb - sw, desc + 80, 580 - sb, xh),
            arc_u_shape(80, 580 - sb, 30, desc, sw, hw),
        ],
    )
    # h
    add(
        ord("h"),
        "h",
        560,
        [rect(sb, 0, sb + sw, cap), arc_n_arch(sb, 560 - sb, 0, xh, sw, hw)],
    )
    # i
    add(
        ord("i"),
        "i",
        260,
        [
            rect(130 - sw * 0.5, 0, 130 + sw * 0.5, xh),
            oval(130, xh + 115, sw * 0.56, sw * 0.56, n=10),
        ],
    )
    # j
    add(
        ord("j"),
        "j",
        270,
        [
            rect(155 - sw * 0.5, desc + 75, 155 + sw * 0.5, xh),
            arc_u_shape(15, 155 + sw * 0.5, 0, desc, sw, hw),
            oval(155, xh + 115, sw * 0.56, sw * 0.56, n=10),
        ],
    )
    # k
    add(
        ord("k"),
        "k",
        510,
        [
            rect(sb, 0, sb + sw, cap),
            diag_bar(sb + sw * 0.6, xh * 0.42, 460, xh, sw * 0.92),
            diag_bar(205, xh * 0.55, 475, 0, sw * 0.92),
        ],
    )
    # l (distinct curved foot hook so it never looks like I or 1)
    add(
        ord("l"),
        "l",
        290,
        [
            rect(78, 55, 78 + sw, cap),
            arc_u_shape(78, 255, 120, 0, sw, hw),
        ],
    )
    # m
    add(
        ord("m"),
        "m",
        850,
        [
            rect(sb, 0, sb + sw, xh),
            arc_n_arch(sb, 435, 0, xh, sw * 0.92, hw),
            arc_n_arch(435 - sw * 0.92, 850 - sb, 0, xh, sw * 0.92, hw),
        ],
    )
    # n
    add(
        ord("n"),
        "n",
        560,
        [rect(sb, 0, sb + sw, xh), arc_n_arch(sb, 560 - sb, 0, xh, sw, hw)],
    )
    # o
    add(ord("o"), "o", 560, ring(280, xh * 0.5, 225, xh * 0.5, 225 - sw, xh * 0.5 - hw))
    # p
    add(
        ord("p"),
        "p",
        580,
        [rect(sb, desc, sb + sw, xh)]
        + ring(320, xh * 0.5, 205, xh * 0.5, 205 - sw, xh * 0.5 - hw),
    )
    # q
    add(
        ord("q"),
        "q",
        580,
        [rect(580 - sb - sw, desc, 580 - sb, xh)]
        + ring(260, xh * 0.5, 205, xh * 0.5, 205 - sw, xh * 0.5 - hw),
    )
    # r
    add(
        ord("r"),
        "r",
        380,
        [
            rect(sb, 0, sb + sw, xh),
            arc_n_arch(sb, 360, xh * 0.55, xh, sw, hw),
        ],
    )
    # s
    add(
        ord("s"),
        "s",
        460,
        [
            poly(
                [
                    (405, xh - 75),
                    (345, xh),
                    (130, xh),
                    (55, xh - 90),
                    (55, xh * 0.58),
                    (145, xh * 0.48),
                    (330, xh * 0.42),
                    (375, xh * 0.34),
                    (375, 85),
                    (315, hw),
                    (125, hw),
                    (65, 85),
                    (35, 55),
                    (105, 0),
                    (345, 0),
                    (425, 90),
                    (425, xh * 0.38),
                    (345, xh * 0.50),
                    (155, xh * 0.57),
                    (108, xh * 0.63),
                    (108, xh - 85),
                    (165, xh - hw),
                    (335, xh - hw),
                    (385, xh - 105),
                ]
            )
        ],
    )
    # t
    add(
        ord("t"),
        "t",
        350,
        [
            rect(115, 75, 115 + sw, cap - 70),
            arc_u_shape(115, 325, 120, 0, sw, hw),
            rect(35, xh - hw, 295, xh),
        ],
    )
    # u
    add(
        ord("u"),
        "u",
        560,
        [arc_u_shape(sb, 560 - sb, xh, 0, sw, hw), rect(560 - sb - sw, 0, 560 - sb, xh)],
    )
    # v
    add(
        ord("v"),
        "v",
        510,
        [diag_bar(42, xh, 255 - sw * 0.25, 0, sw), diag_bar(255 + sw * 0.25, 0, 468, xh, sw)],
    )
    # w
    add(
        ord("w"),
        "w",
        740,
        [
            diag_bar(40, xh, 190, 0, sw * 0.9),
            diag_bar(190, 0, 370, xh * 0.78, sw * 0.85),
            diag_bar(370, xh * 0.78, 550, 0, sw * 0.85),
            diag_bar(550, 0, 700, xh, sw * 0.9),
        ],
    )
    # x
    add(
        ord("x"),
        "x",
        500,
        [diag_bar(48, xh, 452, 0, sw), diag_bar(48, 0, 452, xh, sw)],
    )
    # y
    add(
        ord("y"),
        "y",
        510,
        [
            diag_bar(42, xh, 255, 0, sw),
            diag_bar(468, xh, 145, desc, sw),
        ],
    )
    # z
    add(
        ord("z"),
        "z",
        480,
        [
            rect(46, xh - hw, 434, xh),
            rect(42, 0, 438, hw),
            diag_bar(420, xh - hw * 0.5, 60, hw * 0.5, sw),
        ],
    )

    # ── Numerals 0-9 ─────────────────────────────────────────────────────────
    # 0 (slashed zero for clear O vs 0 differentiation)
    add(
        ord("0"),
        "zero",
        580,
        ring(290, cap * 0.5, 225, cap * 0.5, 225 - sw, cap * 0.5 - hw)
        + [diag_bar(135, 130, 445, cap - 130, sw * 0.72)],
    )
    # 1 (angled flag + flat base)
    add(
        ord("1"),
        "one",
        500,
        [
            rect(260 - sw * 0.5, 0, 260 + sw * 0.5, cap),
            diag_bar(105, cap - 155, 260, cap - 25, sw * 0.9),
            rect(90, 0, 420, hw),
        ],
    )
    # 2
    add(
        ord("2"),
        "two",
        560,
        [
            arc_n_arch(65, 495, cap * 0.45, cap, sw, hw),
            diag_bar(465, cap * 0.58, 70, hw * 0.5, sw),
            rect(60, 0, 505, hw),
        ],
    )
    # 3
    add(
        ord("3"),
        "three",
        560,
        [
            rect(85, cap - hw, 465, cap),
            rect(175, cap * 0.50 - hw * 0.5, 455, cap * 0.50 + hw * 0.5),
            rect(75, 0, 470, hw),
            rect(485 - sw, 0, 485, cap),
        ],
    )
    # 4
    add(
        ord("4"),
        "four",
        580,
        [
            rect(385, 0, 385 + sw, cap),
            diag_bar(385 + sw * 0.3, cap - 15, 55, 210, sw),
            rect(55, 195, 535, 195 + hw),
        ],
    )
    # 5
    add(
        ord("5"),
        "five",
        560,
        [
            rect(85, cap - hw, 485, cap),
            rect(85, cap * 0.48, 85 + sw, cap),
            rect(85, cap * 0.48, 435, cap * 0.48 + hw),
            oval(345, cap * 0.27, 175, cap * 0.27, n=12),
            oval(340, cap * 0.27, 175 - sw, cap * 0.27 - hw, hole=True, n=12),
        ],
    )
    # 6
    add(
        ord("6"),
        "six",
        570,
        ring(290, cap * 0.28, 220, cap * 0.28, 220 - sw, cap * 0.28 - hw)
        + [diag_bar(120, cap * 0.32, 345, cap, sw)],
    )
    # 7
    add(
        ord("7"),
        "seven",
        540,
        [rect(50, cap - hw, 490, cap), diag_bar(465, cap - hw * 0.4, 170, 0, sw)],
    )
    # 8
    add(
        ord("8"),
        "eight",
        580,
        ring(290, cap * 0.74, 190, cap * 0.26, 190 - sw, cap * 0.26 - hw)
        + ring(290, cap * 0.26, 220, cap * 0.26, 220 - sw, cap * 0.26 - hw),
    )
    # 9
    add(
        ord("9"),
        "nine",
        570,
        ring(280, cap * 0.72, 220, cap * 0.28, 220 - sw, cap * 0.28 - hw)
        + [diag_bar(450, cap * 0.68, 225, 0, sw)],
    )

    # ── Punctuation & Symbols ────────────────────────────────────────────────
    dot_r = max(46, sw * 0.62)
    add(ord("."), "period", 260, [oval(130, dot_r, dot_r, dot_r, n=10)])
    add(
        ord(","),
        "comma",
        260,
        [
            oval(130, dot_r, dot_r, dot_r, n=10),
            diag_bar(145, dot_r, 85, -105, sw * 0.65),
        ],
    )
    add(
        ord(":"),
        "colon",
        270,
        [
            oval(135, dot_r, dot_r, dot_r, n=10),
            oval(135, xh - dot_r, dot_r, dot_r, n=10),
        ],
    )
    add(
        ord(";"),
        "semicolon",
        270,
        [
            oval(135, dot_r, dot_r, dot_r, n=10),
            diag_bar(150, dot_r, 90, -105, sw * 0.65),
            oval(135, xh - dot_r, dot_r, dot_r, n=10),
        ],
    )
    add(
        ord("!"),
        "exclam",
        280,
        [
            rect(140 - sw * 0.5, 195, 140 + sw * 0.5, cap),
            oval(140, dot_r, dot_r, dot_r, n=10),
        ],
    )
    add(
        ord("?"),
        "question",
        500,
        [
            arc_n_arch(70, 430, cap * 0.55, cap, sw, hw),
            rect(240 - sw * 0.5, 195, 240 + sw * 0.5, cap * 0.56),
            oval(240, dot_r, dot_r, dot_r, n=10),
        ],
    )
    add(ord("-"), "hyphen", 360, [rect(60, xh * 0.5 - hw * 0.5, 300, xh * 0.5 + hw * 0.5)])
    add(ord("_"), "underscore", 480, [rect(20, -110, 460, -110 + hw)])
    add(ord("+"), "plus", 560, [rect(80, 360 - hw * 0.5, 480, 360 + hw * 0.5), rect(280 - sw * 0.5, 160, 280 + sw * 0.5, 560)])
    add(
        ord("="),
        "equal",
        560,
        [
            rect(80, 430 - hw * 0.5, 480, 430 + hw * 0.5),
            rect(80, 270 - hw * 0.5, 480, 270 + hw * 0.5),
        ],
    )
    add(ord("/"), "slash", 420, [diag_bar(360, cap + 30, 60, -90, sw * 0.85)])
    add(ord("\\"), "backslash", 420, [diag_bar(60, cap + 30, 360, -90, sw * 0.85)])
    add(ord("|"), "bar", 260, [rect(130 - sw * 0.45, -120, 130 + sw * 0.45, cap + 40)])
    add(ord("("), "parenleft", 340, [diag_bar(240, cap + 40, 125, cap * 0.5, sw * 0.85), diag_bar(125, cap * 0.5, 240, -120, sw * 0.85)])
    add(ord(")"), "parenright", 340, [diag_bar(100, cap + 40, 215, cap * 0.5, sw * 0.85), diag_bar(215, cap * 0.5, 100, -120, sw * 0.85)])
    add(ord("["), "bracketleft", 340, [rect(95, -110, 95 + sw * 0.9, cap + 30), rect(95, cap + 30 - hw, 260, cap + 30), rect(95, -110, 260, -110 + hw)])
    add(ord("]"), "bracketright", 340, [rect(245 - sw * 0.9, -110, 245, cap + 30), rect(80, cap + 30 - hw, 245, cap + 30), rect(80, -110, 245, -110 + hw)])
    add(ord("{"), "braceleft", 380, [rect(155, -110, 155 + sw * 0.85, cap + 30), rect(155, cap + 30 - hw, 290, cap + 30), rect(155, -110, 290, -110 + hw), rect(75, cap * 0.5 - hw * 0.5, 165, cap * 0.5 + hw * 0.5)])
    add(ord("}"), "braceright", 380, [rect(225 - sw * 0.85, -110, 225, cap + 30), rect(90, cap + 30 - hw, 225, cap + 30), rect(90, -110, 225, -110 + hw), rect(215, cap * 0.5 - hw * 0.5, 305, cap * 0.5 + hw * 0.5)])
    add(ord("<"), "less", 540, [diag_bar(450, 540, 90, 350, sw * 0.88), diag_bar(90, 350, 450, 160, sw * 0.88)])
    add(ord(">"), "greater", 540, [diag_bar(90, 540, 450, 350, sw * 0.88), diag_bar(450, 350, 90, 160, sw * 0.88)])
    add(ord("*"), "asterisk", 440, [rect(220 - sw * 0.4, 340, 220 + sw * 0.4, cap), diag_bar(95, 595, 345, 445, sw * 0.72), diag_bar(95, 445, 345, 595, sw * 0.72)])
    add(ord("#"), "numbersign", 580, [diag_bar(195, cap, 135, 0, sw * 0.78), diag_bar(445, cap, 385, 0, sw * 0.78), rect(65, 450, 520, 450 + hw * 0.85), rect(50, 210, 505, 210 + hw * 0.85)])
    add(ord("$"), "dollar", 570, [rect(285 - sw * 0.42, -90, 285 + sw * 0.42, cap + 90)] + g[ord("S")][2])
    add(ord("%"), "percent", 740, ring(185, cap - 155, 115, 135, 115 - sw * 0.75, 135 - hw * 0.75) + ring(555, 155, 115, 135, 115 - sw * 0.75, 135 - hw * 0.75) + [diag_bar(560, cap, 180, 0, sw * 0.8)])
    add(ord("&"), "ampersand", 630, ring(255, cap * 0.73, 145, cap * 0.22, 145 - sw * 0.8, cap * 0.22 - hw * 0.8) + ring(265, cap * 0.27, 195, cap * 0.27, 195 - sw * 0.85, cap * 0.27 - hw * 0.85) + [diag_bar(150, cap * 0.62, 560, 0, sw * 0.9)])
    add(ord("@"), "at", 820, [arc_c_shape(410, cap * 0.46, 345, cap * 0.48, 345 - sw * 0.85, cap * 0.48 - hw * 0.85, gap_deg=45)] + ring(395, cap * 0.44, 155, 175, 155 - sw * 0.8, 175 - hw * 0.8))
    add(ord("^"), "asciicircum", 480, [diag_bar(90, 440, 240, cap, sw * 0.82), diag_bar(240, cap, 390, 440, sw * 0.82)])
    add(ord("~"), "asciitilde", 560, [diag_bar(65, 340, 215, 420, sw * 0.78), diag_bar(215, 420, 345, 300, sw * 0.78), diag_bar(345, 300, 495, 380, sw * 0.78)])
    add(ord("'"), "quotesingle", 220, [rect(110 - sw * 0.45, cap - 240, 110 + sw * 0.45, cap)])
    add(ord('"'), "quotedbl", 380, [rect(115 - sw * 0.45, cap - 240, 115 + sw * 0.45, cap), rect(265 - sw * 0.45, cap - 240, 265 + sw * 0.45, cap)])
    add(ord("`"), "grave", 320, [diag_bar(100, cap + 20, 220, cap - 130, sw * 0.75)])

    # ── Currency, Math & Interface Symbols ───────────────────────────────────
    add(0x00A3, "sterling", 570, [arc_n_arch(130, 495, cap * 0.55, cap, sw, hw), rect(130, 0, 130 + sw, cap * 0.72), rect(65, 0, 505, hw), rect(65, 340, 415, 340 + hw)])
    add(0x00A5, "yen", 590, g[ord("Y")][2] + [rect(105, 320, 485, 320 + hw * 0.85), rect(105, 180, 485, 180 + hw * 0.85)])
    add(0x00A2, "cent", 500, g[ord("c")][2] + [rect(260 - sw * 0.42, -90, 260 + sw * 0.42, xh + 90)])
    add(0x20AC, "Euro", 610, g[ord("C")][2] + [rect(40, 405, 430, 405 + hw * 0.85), rect(40, 255, 400, 255 + hw * 0.85)])
    add(0x20B9, "rupee", 570, [rect(75, cap - hw, 495, cap), rect(75, cap * 0.65, 495, cap * 0.65 + hw), arc_n_arch(120, 410, cap * 0.35, cap, sw, hw), diag_bar(120, cap * 0.38, 455, 0, sw)])
    add(0x00B0, "degree", 380, ring(190, cap - 125, 115, 115, 115 - sw * 0.7, 115 - hw * 0.7))
    add(0x00B1, "plusminus", 560, g[ord("+")][2] + [rect(80, 55, 480, 55 + hw)])
    add(0x00D7, "multiply", 540, [diag_bar(100, 540, 440, 200, sw * 0.85), diag_bar(100, 200, 440, 540, sw * 0.85)])
    add(0x00F7, "divide", 560, [rect(80, 360 - hw * 0.5, 480, 360 + hw * 0.5), oval(280, 520, dot_r, dot_r, n=10), oval(280, 200, dot_r, dot_r, n=10)])
    add(0x2212, "minus", 560, [rect(80, 360 - hw * 0.5, 480, 360 + hw * 0.5)])
    add(0x2260, "notequal", 560, g[ord("=")][2] + [diag_bar(380, 580, 180, 120, sw * 0.8)])
    add(0x2264, "lessequal", 540, g[ord("<")][2] + [rect(90, 50, 450, 50 + hw)])
    add(0x2265, "greaterequal", 540, g[ord(">")][2] + [rect(90, 50, 450, 50 + hw)])
    add(0x2248, "approxequal", 560, g[ord("~")][2] + [diag_bar(65, 200, 215, 280, sw * 0.78), diag_bar(215, 280, 345, 160, sw * 0.78), diag_bar(345, 160, 495, 240, sw * 0.78)])
    add(0x221E, "infinity", 780, ring(230, 340, 175, 160, 175 - sw * 0.8, 160 - hw * 0.8) + ring(550, 340, 175, 160, 175 - sw * 0.8, 160 - hw * 0.8))
    add(0x2013, "endash", 520, [rect(50, 340 - hw * 0.45, 470, 340 + hw * 0.45)])
    add(0x2014, "emdash", 820, [rect(40, 340 - hw * 0.45, 780, 340 + hw * 0.45)])
    add(0x2026, "ellipsis", 760, [oval(140, dot_r, dot_r, dot_r, n=10), oval(380, dot_r, dot_r, dot_r, n=10), oval(620, dot_r, dot_r, dot_r, n=10)])
    add(0x2022, "bullet", 420, [oval(210, 350, 115, 115, n=12)])
    add(0x00B7, "periodcentered", 260, [oval(130, 350, dot_r, dot_r, n=10)])
    add(0x2018, "quoteleft", 240, g[ord("'")][2])
    add(0x2019, "quoteright", 240, g[ord("'")][2])
    add(0x201C, "quotedblleft", 400, g[ord('"')][2])
    add(0x201D, "quotedblright", 400, g[ord('"')][2])
    add(0x00A9, "copyright", 720, ring(360, cap * 0.5, 300, 300, 300 - sw * 0.75, 300 - hw * 0.75) + [arc_c_shape(370, cap * 0.5, 145, 155, 145 - sw * 0.7, 155 - hw * 0.7, gap_deg=80)])
    add(0x00AE, "registered", 720, ring(360, cap * 0.5, 300, 300, 300 - sw * 0.75, 300 - hw * 0.75))
    add(0x2122, "trademark", 760, [rect(60, cap - hw * 0.8, 340, cap), rect(200 - sw * 0.4, cap - 240, 200 + sw * 0.4, cap), rect(420, cap - 240, 420 + sw * 0.75, cap), rect(680 - sw * 0.75, cap - 240, 680, cap)])
    add(0x00A7, "section", 540, g[ord("S")][2])
    add(0x2192, "arrowright", 760, [rect(70, 350 - hw * 0.45, 670, 350 + hw * 0.45), diag_bar(480, 535, 680, 350, sw * 0.82), diag_bar(480, 165, 680, 350, sw * 0.82)])
    add(0x2190, "arrowleft", 760, [rect(90, 350 - hw * 0.45, 690, 350 + hw * 0.45), diag_bar(280, 535, 80, 350, sw * 0.82), diag_bar(280, 165, 80, 350, sw * 0.82)])
    add(0x2191, "arrowup", 540, [rect(270 - sw * 0.45, 60, 270 + sw * 0.45, 670), diag_bar(95, 480, 270, 680, sw * 0.82), diag_bar(445, 480, 270, 680, sw * 0.82)])
    add(0x2193, "arrowdown", 540, [rect(270 - sw * 0.45, 70, 270 + sw * 0.45, 680), diag_bar(95, 260, 270, 60, sw * 0.82), diag_bar(445, 260, 270, 60, sw * 0.82)])
    add(0x2713, "checkmark", 680, [diag_bar(90, 310, 265, 90, sw * 0.9), diag_bar(265, 90, 595, 620, sw * 0.9)])
    add(0x2715, "multiplyx", 600, [diag_bar(115, 575, 485, 165, sw * 0.9), diag_bar(115, 165, 485, 575, sw * 0.9)])
    add(0x25B8, "triangleright", 500, [poly([(110, 150), (110, 550), (410, 350)])])
    add(0x25BE, "triangledown", 540, [poly([(100, 490), (440, 490), (270, 180)])])

    # ── Extended Latin-1 (U+00C0..U+00FF) ────────────────────────────────────
    def accent_acute(cx, top_y):
        return [diag_bar(cx - 35, top_y + 45, cx + 65, top_y + 155, sw * 0.65)]

    def accent_grave(cx, top_y):
        return [diag_bar(cx + 35, top_y + 45, cx - 65, top_y + 155, sw * 0.65)]

    def accent_circumflex(cx, top_y):
        return [diag_bar(cx - 80, top_y + 55, cx, top_y + 145, sw * 0.62), diag_bar(cx, top_y + 145, cx + 80, top_y + 55, sw * 0.62)]

    def accent_dieresis(cx, top_y):
        r = max(36, sw * 0.45)
        return [oval(cx - 75, top_y + 95, r, r, n=8), oval(cx + 75, top_y + 95, r, r, n=8)]

    def accent_tilde(cx, top_y):
        return [diag_bar(cx - 95, top_y + 75, cx - 20, top_y + 125, sw * 0.58), diag_bar(cx - 20, top_y + 125, cx + 25, top_y + 65, sw * 0.58), diag_bar(cx + 25, top_y + 65, cx + 95, top_y + 115, sw * 0.58)]

    def accent_ring(cx, top_y):
        return ring(cx, top_y + 110, 75, 75, 75 - sw * 0.5, 75 - hw * 0.5)

    latin_ext = [
        (0x00C0, "Agrave", "A", accent_grave(325, cap)),
        (0x00C1, "Aacute", "A", accent_acute(325, cap)),
        (0x00C2, "Acircumflex", "A", accent_circumflex(325, cap)),
        (0x00C3, "Atilde", "A", accent_tilde(325, cap)),
        (0x00C4, "Adieresis", "A", accent_dieresis(325, cap)),
        (0x00C5, "Aring", "A", accent_ring(325, cap)),
        (0x00C7, "Ccedilla", "C", [rect(320, -110, 320 + sw * 0.65, 25)]),
        (0x00C8, "Egrave", "E", accent_grave(280, cap)),
        (0x00C9, "Eacute", "E", accent_acute(280, cap)),
        (0x00CA, "Ecircumflex", "E", accent_circumflex(280, cap)),
        (0x00CB, "Edieresis", "E", accent_dieresis(280, cap)),
        (0x00CC, "Igrave", "I", accent_grave(175, cap)),
        (0x00CD, "Iacute", "I", accent_acute(175, cap)),
        (0x00CE, "Icircumflex", "I", accent_circumflex(175, cap)),
        (0x00CF, "Idieresis", "I", accent_dieresis(175, cap)),
        (0x00D1, "Ntilde", "N", accent_tilde(340, cap)),
        (0x00D2, "Ograve", "O", accent_grave(350, cap)),
        (0x00D3, "Oacute", "O", accent_acute(350, cap)),
        (0x00D4, "Ocircumflex", "O", accent_circumflex(350, cap)),
        (0x00D5, "Otilde", "O", accent_tilde(350, cap)),
        (0x00D6, "Odieresis", "O", accent_dieresis(350, cap)),
        (0x00D8, "Oslash", "O", [diag_bar(100, 60, 600, cap - 60, sw * 0.8)]),
        (0x00D9, "Ugrave", "U", accent_grave(330, cap)),
        (0x00DA, "Uacute", "U", accent_acute(330, cap)),
        (0x00DB, "Ucircumflex", "U", accent_circumflex(330, cap)),
        (0x00DC, "Udieresis", "U", accent_dieresis(330, cap)),
        (0x00DD, "Yacute", "Y", accent_acute(295, cap)),
        (0x00E0, "agrave", "a", accent_grave(270, xh)),
        (0x00E1, "aacute", "a", accent_acute(270, xh)),
        (0x00E2, "acircumflex", "a", accent_circumflex(270, xh)),
        (0x00E3, "atilde", "a", accent_tilde(270, xh)),
        (0x00E4, "adieresis", "a", accent_dieresis(270, xh)),
        (0x00E5, "aring", "a", accent_ring(270, xh)),
        (0x00E7, "ccedilla", "c", [rect(250, -110, 250 + sw * 0.65, 25)]),
        (0x00E8, "egrave", "e", accent_grave(265, xh)),
        (0x00E9, "eacute", "e", accent_acute(265, xh)),
        (0x00EA, "ecircumflex", "e", accent_circumflex(265, xh)),
        (0x00EB, "edieresis", "e", accent_dieresis(265, xh)),
        (0x00EC, "igrave", "i", accent_grave(130, xh)),
        (0x00ED, "iacute", "i", accent_acute(130, xh)),
        (0x00EE, "icircumflex", "i", accent_circumflex(130, xh)),
        (0x00EF, "idieresis", "i", accent_dieresis(130, xh)),
        (0x00F1, "ntilde", "n", accent_tilde(280, xh)),
        (0x00F2, "ograve", "o", accent_grave(280, xh)),
        (0x00F3, "oacute", "o", accent_acute(280, xh)),
        (0x00F4, "ocircumflex", "o", accent_circumflex(280, xh)),
        (0x00F5, "otilde", "o", accent_tilde(280, xh)),
        (0x00F6, "odieresis", "o", accent_dieresis(280, xh)),
        (0x00F8, "oslash", "o", [diag_bar(75, 45, 485, xh - 45, sw * 0.78)]),
        (0x00F9, "ugrave", "u", accent_grave(280, xh)),
        (0x00FA, "uacute", "u", accent_acute(280, xh)),
        (0x00FB, "ucircumflex", "u", accent_circumflex(280, xh)),
        (0x00FC, "udieresis", "u", accent_dieresis(280, xh)),
        (0x00FD, "yacute", "y", accent_acute(255, xh)),
        (0x00FF, "ydieresis", "y", accent_dieresis(255, xh)),
    ]
    for cp, nm, base_ch, extra in latin_ext:
        _, adv, base_contours = g[ord(base_ch)]
        add(cp, nm, adv, base_contours + extra)
    # ß (germandbls)
    add(0x00DF, "germandbls", 560, [rect(sb, 0, sb + sw, cap), arc_n_arch(sb, 470, cap * 0.5, cap, sw, hw), oval(340, cap * 0.27, 165, cap * 0.27, n=10), oval(340, cap * 0.27, 165 - sw, cap * 0.27 - hw, hole=True, n=10)])
    # Æ, æ
    add(0x00C6, "AE", 860, g[ord("A")][2] + [rect(460, 0, 810, hw), rect(460, cap - hw, 810, cap), rect(460, cap * 0.5, 760, cap * 0.5 + hw)])
    add(0x00E6, "ae", 760, g[ord("a")][2] + [arc_c_shape(530, xh * 0.5, 190, xh * 0.5, 190 - sw, xh * 0.5 - hw, gap_deg=60), rect(350, xh * 0.52 - hw * 0.4, 710, xh * 0.52 + hw * 0.4)])

    return notdef, g


KERNING_PAIRS = {
    ("A", "V"): -55, ("A", "W"): -45, ("A", "Y"): -60, ("A", "T"): -45,
    ("V", "A"): -55, ("W", "A"): -45, ("Y", "A"): -60, ("T", "A"): -45,
    ("T", "o"): -40, ("T", "e"): -40, ("T", "a"): -35, ("T", "r"): -30, ("T", "y"): -30,
    ("W", "e"): -25, ("W", "o"): -25, ("W", "a"): -25,
    ("Y", "o"): -45, ("Y", "e"): -45, ("Y", "a"): -40,
    ("L", "T"): -45, ("L", "V"): -45, ("L", "W"): -35, ("L", "Y"): -50,
    ("F", "A"): -45, ("P", "A"): -40,
    ("r", "."): -35, ("r", ","): -35, ("f", "."): -25, ("f", ","): -25,
    ("r", "n"): 12,  # extra separation so 'rn' never merges into 'm'
}


def encode_glyf_entry(contours):
    if not contours:
        return b"", (0, 0, 0, 0)
    xs = [p[0] for c in contours for p in c]
    ys = [p[1] for c in contours for p in c]
    xmin, xmax = min(xs), max(xs)
    ymin, ymax = min(ys), max(ys)

    end_pts = []
    all_pts = []
    for c in contours:
        all_pts.extend(c)
        end_pts.append(len(all_pts) - 1)

    buf = bytearray()
    buf += struct.pack(">hhhhh", len(contours), xmin, ymin, xmax, ymax)
    for ep in end_pts:
        buf += struct.pack(">H", ep)
    buf += struct.pack(">H", 0)  # instructionLength = 0

    flags = bytearray()
    x_bytes = bytearray()
    y_bytes = bytearray()
    px, py = 0, 0
    for (x, y, on_curve) in all_pts:
        dx = x - px
        dy = y - py
        px, py = x, y
        f = 1 if on_curve else 0
        if dx == 0:
            f |= 0x10
        elif -255 <= dx <= 255:
            f |= 0x02
            if dx > 0:
                f |= 0x10
            x_bytes.append(abs(dx))
        else:
            x_bytes += struct.pack(">h", dx)

        if dy == 0:
            f |= 0x20
        elif -255 <= dy <= 255:
            f |= 0x04
            if dy > 0:
                f |= 0x20
            y_bytes.append(abs(dy))
        else:
            y_bytes += struct.pack(">h", dy)
        flags.append(f)

    buf += flags + x_bytes + y_bytes
    while len(buf) % 4 != 0:
        buf.append(0)
    return bytes(buf), (xmin, ymin, xmax, ymax)


def build_cmap_table(cp_to_gid):
    # Format 4 (BMP) + Format 12 (full Unicode)
    bmp = sorted((cp, gid) for cp, gid in cp_to_gid.items() if cp <= 0xFFFF)
    segs = []
    for cp, gid in bmp:
        if segs and segs[-1][1] + 1 == cp and segs[-1][2] + (cp - segs[-1][0]) == gid:
            segs[-1] = (segs[-1][0], cp, segs[-1][2])
        else:
            segs.append((cp, cp, gid))
    segs.append((0xFFFF, 0xFFFF, 0))
    seg_count = len(segs)
    seg_count_x2 = seg_count * 2
    search_range = 2 * (1 << (seg_count.bit_length() - 1))
    entry_selector = seg_count.bit_length() - 1
    range_shift = seg_count_x2 - search_range

    f4 = bytearray(
        struct.pack(
            ">HHHHHHH",
            4,
            16 + seg_count * 8,
            0,
            seg_count_x2,
            search_range,
            entry_selector,
            range_shift,
        )
    )
    for _, end, _ in segs:
        f4 += struct.pack(">H", end)
    f4 += struct.pack(">H", 0)
    for start, _, _ in segs:
        f4 += struct.pack(">H", start)
    for start, end, gid in segs:
        delta = 1 if start == 0xFFFF else (gid - start) & 0xFFFF
        f4 += struct.pack(">H", delta)
    for _ in segs:
        f4 += struct.pack(">H", 0)

    # Format 12
    groups = []
    for cp, gid in sorted(cp_to_gid.items()):
        if groups and groups[-1][1] + 1 == cp and groups[-1][2] + (cp - groups[-1][0]) == gid:
            groups[-1] = (groups[-1][0], cp, groups[-1][2])
        else:
            groups.append((cp, cp, gid))
    f12_len = 16 + len(groups) * 12
    f12 = bytearray(struct.pack(">HHIII", 12, 0, f12_len, 0, len(groups)))
    for s, e, gid in groups:
        f12 += struct.pack(">III", s, e, gid)

    header = struct.pack(">HH", 0, 2)
    off_f4 = 4 + 2 * 8
    off_f12 = off_f4 + len(f4)
    recs = struct.pack(">HHI", 3, 1, off_f4) + struct.pack(">HHI", 3, 10, off_f12)
    return header + recs + bytes(f4) + bytes(f12)


def build_name_table(subfamily, weight_name):
    full_name = f"Akssora UI {subfamily}" if subfamily != "Regular" else "Akssora UI"
    ps_name = f"AkssoraUI-{weight_name}"
    strings = [
        (0, "Copyright (c) 2026 Akssora. MIT License."),
        (1, "Akssora UI"),
        (2, subfamily),
        (3, f"AkssoraUI-{weight_name}-1.0"),
        (4, full_name),
        (5, "Version 1.000"),
        (6, ps_name),
    ]
    recs = bytearray()
    blob = bytearray()
    for nid, text in strings:
        enc = text.encode("utf-16-be")
        recs += struct.pack(">HHHHHH", 3, 1, 0x0409, nid, len(enc), len(blob))
        blob += enc
    return struct.pack(">HHH", 0, len(strings), 6 + len(recs)) + bytes(recs) + bytes(blob)


def build_kern_table(cp_to_gid):
    pairs = []
    for (c1, c2), val in KERNING_PAIRS.items():
        g1 = cp_to_gid.get(ord(c1))
        g2 = cp_to_gid.get(ord(c2))
        if g1 is not None and g2 is not None:
            pairs.append((g1, g2, val))
    pairs.sort()
    n = len(pairs)
    entry_sel = max(0, n.bit_length() - 1)
    search_r = (1 << entry_sel) * 6 if n > 0 else 0
    range_s = n * 6 - search_r
    sub_len = 14 + n * 6
    buf = bytearray(struct.pack(">HH", 0, 1))
    buf += struct.pack(">HHHHHH", 0, sub_len, 1, n, search_r, entry_sel)
    buf += struct.pack(">H", range_s)
    for g1, g2, val in pairs:
        buf += struct.pack(">HHh", g1, g2, val)
    return bytes(buf)


def sfnt_checksum(data):
    padded = data + b"\x00" * ((4 - len(data) % 4) % 4)
    total = 0
    for i in range(0, len(padded), 4):
        total = (total + struct.unpack(">I", padded[i : i + 4])[0]) & 0xFFFFFFFF
    return total


def compile_ttf(notdef, glyphs, subfamily, weight_class, weight_name):
    ordered = [notdef] + [glyphs[cp] for cp in sorted(glyphs.keys())]
    cp_to_gid = {cp: idx + 1 for idx, cp in enumerate(sorted(glyphs.keys()))}

    glyf_buf = bytearray()
    loca_buf = bytearray()
    bboxes = []
    advances = []
    max_pts = 0
    max_contours = 0
    for (_, adv, contours) in ordered:
        loca_buf += struct.pack(">I", len(glyf_buf))
        entry, bbox = encode_glyf_entry(contours)
        glyf_buf += entry
        bboxes.append(bbox)
        advances.append(adv)
        max_contours = max(max_contours, len(contours))
        max_pts = max(max_pts, sum(len(c) for c in contours))
    loca_buf += struct.pack(">I", len(glyf_buf))

    xmin = min(b[0] for b in bboxes)
    ymin = min(b[1] for b in bboxes)
    xmax = max(b[2] for b in bboxes)
    ymax = max(b[3] for b in bboxes)
    max_adv = max(advances)

    hmtx = bytearray()
    for adv, bbox in zip(advances, bboxes):
        hmtx += struct.pack(">Hh", adv, bbox[0])

    # head (54 bytes)
    head = bytearray(
        struct.pack(
            ">IIIIHHqqhhhhHHhhh",
            0x00010000,
            0x00010000,
            0,  # checkSumAdjustment patched later
            0x5F0F3CF5,
            0x000B,
            UPEM,
            0,
            0,
            xmin,
            ymin,
            xmax,
            ymax,
            1 if weight_class >= 700 else 0,
            8,
            2,
            1,  # indexToLocFormat = 1 (long)
            0,
        )
    )
    hhea = struct.pack(
        ">IhhhHhhhhhhhhhhhH",
        0x00010000,
        ASCENDER,
        DESCENDER,
        LINE_GAP,
        max_adv,
        xmin,
        0,
        0,
        1,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        len(ordered),
    )
    maxp = struct.pack(
        ">IHHHHHHHHHHHHHH",
        0x00010000,
        len(ordered),
        max_pts,
        max_contours,
        0,
        0,
        2,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    )
    os2 = struct.pack(
        ">HhHHHhhhhhhhhhhh10B4I4sHHHhhhHHIIhhHHH",
        4,
        540,
        weight_class,
        5,
        0,
        650,
        600,
        0,
        0,
        650,
        600,
        0,
        400,
        50,
        300,
        0,
        2,
        11,
        5,
        4,
        2,
        2,
        3,
        0,
        2,
        4,
        0x00000003,
        0,
        0,
        0,
        b"AKSS",
        0x0040 | (0x0020 if weight_class >= 700 else 0),
        0x0020,
        0x2715,
        ASCENDER,
        DESCENDER,
        LINE_GAP,
        ASCENDER,
        abs(DESCENDER),
        1,
        0,
        X_HEIGHT,
        CAP_HEIGHT,
        0,
        0x0020,
        2,
    )
    post = struct.pack(">IIhhIIIII", 0x00030000, 0, -90, 60, 0, 0, 0, 0, 0)

    tables = {
        b"OS/2": os2,
        b"cmap": build_cmap_table(cp_to_gid),
        b"glyf": bytes(glyf_buf),
        b"head": bytes(head),
        b"hhea": hhea,
        b"hmtx": bytes(hmtx),
        b"kern": build_kern_table(cp_to_gid),
        b"loca": bytes(loca_buf),
        b"maxp": maxp,
        b"name": build_name_table(subfamily, weight_name),
        b"post": post,
    }

    num_tables = len(tables)
    entry_sel = num_tables.bit_length() - 1
    search_range = (1 << entry_sel) * 16
    range_shift = num_tables * 16 - search_range
    offset_table = struct.pack(">IHHHH", 0x00010000, num_tables, search_range, entry_sel, range_shift)

    data_offset = 12 + num_tables * 16
    dir_records = bytearray()
    table_blobs = bytearray()
    head_file_offset = 0
    for tag in sorted(tables.keys()):
        raw = tables[tag]
        csum = sfnt_checksum(raw)
        if tag == b"head":
            head_file_offset = data_offset
        dir_records += struct.pack(">4sIII", tag, csum, data_offset, len(raw))
        padded = raw + b"\x00" * ((4 - len(raw) % 4) % 4)
        table_blobs += padded
        data_offset += len(padded)

    full = bytearray(offset_table + dir_records + table_blobs)
    whole_csum = sfnt_checksum(full)
    adj = (0xB1B0AFBA - whole_csum) & 0xFFFFFFFF
    struct.pack_into(">I", full, head_file_offset + 8, adj)
    return bytes(full)


def main():
    base_dir = Path(__file__).resolve().parent
    src_dir = base_dir / "sources"
    out_dir = base_dir / "static"
    src_dir.mkdir(parents=True, exist_ok=True)
    out_dir.mkdir(parents=True, exist_ok=True)

    for weight_name, weight_class, sw, hw, filename in WEIGHTS:
        notdef, glyphs = build_glyphs(sw, hw)
        # Write editable JSON source
        src_json = {
            "family": "Akssora UI",
            "weight": weight_name,
            "weight_class": weight_class,
            "units_per_em": UPEM,
            "metrics": {
                "ascender": ASCENDER,
                "descender": DESCENDER,
                "cap_height": CAP_HEIGHT,
                "x_height": X_HEIGHT,
                "stem_width": sw,
                "horizontal_width": hw,
            },
            "kerning": {f"{a}{b}": v for (a, b), v in KERNING_PAIRS.items()},
            "glyphs": [
                {
                    "codepoint": f"U+{cp:04X}",
                    "name": glyphs[cp][0],
                    "advance": glyphs[cp][1],
                    "contours": glyphs[cp][2],
                }
                for cp in sorted(glyphs.keys())
            ],
        }
        (src_dir / f"AkssoraUI-{weight_name}.json").write_text(
            json.dumps(src_json, indent=2)
        )

        ttf_bytes = compile_ttf(notdef, glyphs, weight_name, weight_class, weight_name)
        (out_dir / filename).write_bytes(ttf_bytes)
        print(f"Built {filename}: {len(glyphs)} glyphs, {len(ttf_bytes)} bytes")


if __name__ == "__main__":
    main()
