"""Render the CLI's ANSI tour, including its changing slice readout."""
import argparse
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont
from matplotlib import font_manager

font = ImageFont.truetype(font_manager.findfont("DejaVu Sans Mono"), 15)
parser = argparse.ArgumentParser()
parser.add_argument("binary")
parser.add_argument("--region")
parser.add_argument("--atlas")
parser.add_argument("--scan")
parser.add_argument("--labels")
parser.add_argument("--network")
parser.add_argument("--radius")
args = parser.parse_args()
options = [args.scan] if args.scan else []
for option in ("atlas", "labels", "region", "network", "radius"):
    value = getattr(args, option)
    if value:
        options.extend(["--" + option, value])
command = "$ brainterm " + " ".join(options)
if args.scan:
    command = "custom NIfTI + TSV"
stream = subprocess.check_output([args.binary, "--tour", *options]).decode()
frames = []
for frame in stream.split("\033[H")[1:]:
    *lines, status = frame.split("\r\n")
    assert len(lines) == 72
    pixels = bytearray()
    for line in lines:
        upper = bytearray()
        lower = bytearray()
        for colors, blocks in re.findall(r"\x1b\[38;2;([0-9;]+)m(▀+)", line):
            values = bytes(map(int, colors.split(";")))
            upper.extend(values[:3] * len(blocks))
            lower.extend(values[-3:] * len(blocks))
        assert len(upper) == len(lower) == 456
        pixels.extend(upper + lower)
    image = Image.frombytes("RGB", (152, 144), bytes(pixels))
    canvas = Image.new("RGB", (600, 498), (16, 17, 21))
    canvas.paste(image.resize((456, 432), Image.Resampling.NEAREST), (72, 12))
    draw = ImageDraw.Draw(canvas)
    draw.line((24, 451, 576, 451), fill="#38393f")
    draw.text((24, 474), command, anchor="lm", font=font, fill="#f4dfbb")
    draw.text((576, 474), status.split(" | ")[-1] if args.atlas else status, anchor="rm", font=font, fill="#cbd5df")
    frames.append(canvas)

assert len(frames) == 96
palette = Image.new("RGB", (600, 498 * 8))
for index in range(8):
    palette.paste(frames[index * 12], (0, 498 * index))
palette = palette.quantize(128)
frames = [frame.quantize(palette=palette, dither=Image.Dither.NONE) for frame in frames]
start = 9 if args.atlas else (18 if args.region else 37)
frames = frames[start:] + frames[:start]
delays = [70] * len(frames)
delays[48 - start] = 550
output = "custom.gif" if args.scan else f"{args.atlas or args.region or 'brainterm'}.gif"
frames[0].save(output, save_all=True, append_images=frames[1:],
               duration=delays, loop=0, optimize=False)
