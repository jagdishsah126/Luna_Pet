"""Export the idle poses from the exact packaged 8 x 11 sheets."""
from gi.repository import GdkPixbuf
from pathlib import Path

pix = GdkPixbuf.Pixbuf
strip = pix.new(GdkPixbuf.Colorspace.RGB, True, 8, 4*160, 168)
strip.fill(0x28253eff)
for i, name in enumerate(("luna", "Pipal", "Tara", "Kalo")):
    sheet = pix.new_from_file_at_scale(str(Path(name+".png")), 1152, 1716, False)
    sheet.copy_area(0, 0, 144, 156, strip, 8+i*160, 6)
strip.savev("companions.png", "png", [], [])
