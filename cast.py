"""Render original articulated companions into Luna's 8 x 11 animation grid."""
import math
import sys
from pathlib import Path
import cairo

W, H = 144, 156
INK = "302338"
CREAM = "fff2d7"
CAST = {
    "Pipal": ("ec7645", "843f41", "ffc083", "56d7bb"),
    "Tara": ("fce7ed", "bb8bbb", "fffaff", "8870de"),
    "Kalo": ("494363", "292640", "817eab", "e6aa48"),
}


def paint(ctx, name, i):
    base, shade, light, scarf = CAST[name]
    rabbit, cat = name == "Tara", name == "Kalo"
    row, k = divmod(i, 8)
    step = math.sin(k * math.pi / 4)
    walk = row in (1, 2)
    doze = i == 2 or row == 5
    hop = math.sin(min(k, 4) * math.pi / 4) if row == 4 else 0
    angle = (i - 72) * math.pi / 8
    gaze = (math.sin(angle) * 3, -math.cos(angle) * 3) if i >= 72 else (2 if walk else 0, 0)
    sway = step if i < 72 else 0
    ctx.set_line_cap(cairo.LINE_CAP_ROUND)
    ctx.set_line_join(cairo.LINE_JOIN_ROUND)

    def color(hexcode):
        ctx.set_source_rgb(*(v / 255 for v in bytes.fromhex(hexcode)))

    def finish(fill, width=2.7):
        color(fill)
        ctx.fill_preserve()
        if width:
            color(INK)
            ctx.set_line_width(width)
            ctx.stroke()
        ctx.new_path()

    def oval(x, y, w, h, fill, line=2.7, tilt=0):
        ctx.save()
        ctx.translate(x, y)
        ctx.rotate(tilt)
        ctx.scale(w, h)
        ctx.arc(0, 0, 1, 0, math.tau)
        ctx.restore()
        finish(fill, line)

    def line(points, width=2, tone=INK):
        ctx.move_to(*points[0])
        for pt in points[1:]:
            if len(pt) == 6:
                ctx.curve_to(*pt)
            else:
                ctx.line_to(*pt)
        ctx.set_line_width(width)
        color(tone)
        ctx.stroke()

    def star(x, y, r, tone):
        for n in range(8):
            t = n * math.pi / 4
            radius = r if n % 2 == 0 else r * .36
            ctx.line_to(x + math.sin(t) * radius, y - math.cos(t) * radius)
        ctx.close_path()
        finish(tone, 1.3)

    oval(72, 144, 37, 5, "bda5c8", 0)
    ctx.translate(72, 140 - hop * (7 if rabbit else 10) - (4 * abs(step) if walk else 0))
    if row == 2:
        ctx.scale(-1, 1)
    if rabbit:
        oval(-29, -17, 13, 13, CREAM)
    elif cat:
        tail = [(-18, -9), (-70, -3, -51, -48, -58 + 4*sway, -59)]
        line(tail, 17)
        line(tail, 12, base)
        oval(-58 + 4*sway, -59, 6, 7, light, 0)
    else:
        ctx.save()
        ctx.translate(-21, -17)
        ctx.rotate(.34 + .15*sway)
        oval(-24, -8, 21, 33, shade)
        for y, w in [(-29, 13), (-12, 19), (6, 17)]:
            oval(-24, y, w, 6, base, 0, -.12)
        ctx.restore()
    for side in (-1, 1):
        oval(16*side + (8*side*step if walk else 0), -1, 12, 7, shade if not rabbit else base)
    oval(0, -25, 29, 30, base)
    oval(0, -20, 16, 18, light if not cat else CREAM, 0)
    # Scarf, trailing ribbon and brass bell.
    line([(-15, -43), (-33, -39, -30, -25, -43, -31 + 5*sway)], 12)
    line([(-15, -43), (-33, -39, -30, -25, -43, -31 + 5*sway)], 8, scarf)
    oval(0, -42, 30, 10, scarf)
    for side in (-1, 1):
        wave = row == 3 and side == 1
        up = wave or row in (4, 6) or (row == 7 and side == -1)
        rot = (-.8 if up else .4) + (sway*.45 if wave else 0)
        oval(side * (33 if up else 23), -33 if up else -21, 9, 15,
             shade if not rabbit else base, 2.4, side*rot)
    ctx.save()
    ctx.translate(4 if walk else 0, (-69 if rabbit else -74) + (6 if doze else 0) + sway*1.8)
    ctx.rotate({6: -.18, 7: .16, 8: -.09}.get(row, sway*.035))
    for side in (-1, 1):
        ctx.save()
        ctx.translate(27*side, -21)
        ctx.rotate(side*(.25 + .08*sway + (.4 if doze else 0)))
        if rabbit:
            oval(-side*10, -15, 11, 25, base)
            oval(-side*10, -15, 5, 19, "f8aabe", 0)
        elif cat:
            ctx.move_to(-18, 0)
            ctx.line_to(0, -31)
            ctx.line_to(18, 2)
            finish(base)
            oval(0, -10, 6, 11, "ef98ab", 0)
        else:
            oval(0, -6, 18, 19, CREAM)
            oval(0, -6, 12, 13, shade, 0)
        ctx.restore()
    oval(0, 0, 44, 36, base)
    if not rabbit and not cat:
        for s in (-1, 1):
            oval(s*23, 7, 18, 20, CREAM, 0, s*.38)
            oval(s*18, 7, 11, 15, shade, 0, s*.33)
            oval(s*16, -16, 8, 4, CREAM, 0, s*.27)
    if cat:
        star(0, -21, 7, "ffdc83")
    if rabbit:
        for a in range(5):
            oval(26 + math.sin(a*math.tau/5)*6, -24 + math.cos(a*math.tau/5)*6, 4, 4, scarf, 1)
        oval(26, -24, 3, 3, "ffdd73", 0)
    oval(0, 16, 13, 9, CREAM, 0)
    for s in (-1, 1):
        x = s*18
        oval(29*s, 14, 7, 3, "ee8994", 0)
        if doze or row == 4:
            line([(x-7, 4), (x-4, 4+(7 if doze else -7), x+4, 4+(7 if doze else -7), x+7, 4)], 3)
        else:
            oval(x, 4, 9, 11, "fbe49b" if cat else "fff6ec", 1.6)
            oval(x+gaze[0], 4+gaze[1], 6, 8, INK, 0)
            oval(x+gaze[0]-2, 1+gaze[1], 2.4, 2.4, "ffffff", 0)
        if cat:
            for y in (9, 15):
                line([(s*35, y), (s*49, y+(y-12)*.9)], 1.7)
        if i in (57, 58):
            line([(s*10, -6), (s*24, -13)], 3)
    oval(0, 12, 4, 3, INK, 0)
    line([(-6, 17), (-3, 21, -1, 19, 0, 16), (1, 19, 3, 21, 6, 17)])
    ctx.restore()
    oval(0, -32, 6, 6, "ffcf65", 1.7)
    if row in (3, 4, 6, 8):
        star(49, -75 + 7*sway, 7 + 2*sway, "ffdb69")
    if doze:
        line([(37,-98),(48,-98),(37,-87),(48,-87)], 3, "9586dc")


def render(folder):
    for name in CAST:
        sheet = cairo.ImageSurface(cairo.FORMAT_ARGB32, W*8, H*11)
        c = cairo.Context(sheet)
        for i in range(88):
            c.save()
            c.translate(i % 8 * W, i // 8 * H)
            c.rectangle(0, 0, W, H)
            c.clip()
            paint(c, name, i)
            c.restore()
        sheet.write_to_png(str(folder / (name + ".png")))


if __name__ == "__main__":
    render(Path(sys.argv[1]))
