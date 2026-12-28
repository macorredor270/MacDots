"""Draws MacDotsShapes.otf: the two ends of a 6 px rounded box, one terminal cell each.

shapes.py [ABOVE BELOW WIDTH] OUTPUT: pixels of the cell over and under the baseline, and its
width, at 11.5 pt. The default is JetBrains Mono with cell_height 112%. Needs python-fonttools.
"""
import sys

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen

*cell, output = sys.argv[1:]
PIXEL = 1000 / 15.333
top, bottom, width = (float(value) * PIXEL for value in cell or (18, 6, 9))
bottom = -bottom
RADIUS = 6 * PIXEL
CURVE = 0.5523 * RADIUS
ADVANCE = 600


def end(right):
    pen = T2CharStringPen(ADVANCE, None)
    at = (lambda x, y: (width - x, y)) if right else (lambda x, y: (x, y))
    pen.moveTo(at(width, bottom))
    pen.lineTo(at(width, top))
    pen.lineTo(at(RADIUS, top))
    pen.curveTo(at(RADIUS - CURVE, top), at(0, top - RADIUS + CURVE), at(0, top - RADIUS))
    pen.lineTo(at(0, bottom + RADIUS))
    pen.curveTo(at(0, bottom + RADIUS - CURVE), at(RADIUS - CURVE, bottom), at(RADIUS, bottom))
    pen.closePath()
    return pen.getCharString()


empty = T2CharStringPen(ADVANCE, None).getCharString()
glyphs = {".notdef": empty, "space": empty, "left": end(False), "right": end(True)}
font = FontBuilder(1000, isTTF=False)
font.setupGlyphOrder(list(glyphs))
font.setupCharacterMap({0x20: "space", 0xF8F0: "left", 0xF8F1: "right"})
font.setupCFF("MacDotsShapes", {}, glyphs, {})
font.setupHorizontalMetrics(dict.fromkeys(glyphs, (ADVANCE, 0)))
font.setupHorizontalHeader(ascent=1020, descent=-300)
font.setupNameTable({"familyName": "MacDots Shapes", "styleName": "Regular"})
font.setupOS2(sTypoAscender=1020, sTypoDescender=-300, usWinAscent=1020, usWinDescent=300)
font.setupPost(isFixedPitch=1)
font.save(output)
