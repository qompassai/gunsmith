#!/usr/bin/env python3
"""pngcheck.py — verify an F3D render is a real, non-blank PNG.

Stdlib only. F3D exits 0 even when rendering fails and no file is
written (proven on primo, 2026-12-06, with the nixpkgs build whose GL
stack cannot initialise there), so an exit code is never evidence a
render happened. This checker is the evidence: it decodes the PNG and
counts pixels that differ from the corner (background) colour.

Usage: pngcheck.py FILE [--min-nonbg FRACTION]
Exit:  0 = valid PNG with at least FRACTION non-background pixels
       1 = invalid / blank / unreadable (reason on stderr)
"""
import struct
import sys
import zlib

def fail(msg):
    print(f"pngcheck: FAIL: {msg}", file=sys.stderr)
    sys.exit(1)

def decode(path):
    data = open(path, "rb").read()
    if len(data) < 8 or data[:8] != b"\x89PNG\r\n\x1a\n":
        fail(f"{path}: not a PNG (bad signature, {len(data)} bytes)")
    pos = 8
    idat = bytearray()
    plte = None
    width = height = bitdepth = colortype = None
    while pos < len(data):
        if pos + 8 > len(data):
            fail(f"{path}: truncated chunk header")
        length, ctype = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        if ctype == b"IHDR":
            width, height, bitdepth, colortype = struct.unpack(">IIBB", chunk[:10])
        elif ctype == b"PLTE":
            plte = chunk
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break
        pos += 12 + length
    if width is None:
        fail(f"{path}: no IHDR")
    if bitdepth != 8:
        fail(f"{path}: bit depth {bitdepth}, expected 8")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(colortype)
    if channels is None:
        fail(f"{path}: unsupported colour type {colortype}")
    try:
        raw = zlib.decompress(bytes(idat))
    except zlib.error as e:
        fail(f"{path}: IDAT does not decompress ({e})")
    stride = width * channels
    if len(raw) < (stride + 1) * height:
        fail(f"{path}: decompressed data too short ({len(raw)} bytes)")
    # Unfilter (filter types 0-4, Paeth included).
    out = bytearray(width * height * channels)
    prev = bytearray(stride)
    ppos = 0
    for y in range(height):
        f = raw[ppos]; ppos += 1
        line = bytearray(raw[ppos:ppos + stride]); ppos += stride
        if f == 1:
            for i in range(channels, stride):
                line[i] = (line[i] + line[i - channels]) & 0xFF
        elif f == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif f == 3:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 0xFF
        elif f == 4:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                b = prev[i]
                c = prev[i - channels] if i >= channels else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 0xFF
        elif f != 0:
            fail(f"{path}: unknown filter type {f}")
        out[y * stride:(y + 1) * stride] = line
        prev = line
    return width, height, channels, colortype, plte, out

def pixel(px, i, channels, colortype, plte):
    if colortype == 3:
        idx = px[i]
        return tuple(plte[idx * 3:idx * 3 + 3])
    if colortype == 0:
        g = px[i]
        return (g, g, g)
    return tuple(px[i:i + 3])

def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--min-nonbg")]
    min_nonbg = 0.003
    for a in sys.argv[1:]:
        if a.startswith("--min-nonbg"):
            min_nonbg = float(a.split("=", 1)[1] if "=" in a else sys.argv[sys.argv.index(a) + 1])
    if len(args) != 1:
        print("usage: pngcheck.py FILE [--min-nonbg FRACTION]", file=sys.stderr)
        sys.exit(2)
    path = args[0]
    try:
        width, height, channels, colortype, plte, px = decode(path)
    except OSError as e:
        fail(f"{path}: cannot read ({e})")
    if colortype == 3 and plte is None:
        fail(f"{path}: palette PNG without PLTE")
    bg = pixel(px, 0, channels, colortype, plte)
    step = 5  # sample every 5th pixel in both axes
    total = 0
    nonbg = 0
    for y in range(0, height, step):
        row = y * width * channels
        for x in range(0, width, step):
            i = row + x * channels
            r, g, b = pixel(px, i, channels, colortype, plte)
            total += 1
            if abs(r - bg[0]) + abs(g - bg[1]) + abs(b - bg[2]) > 36:
                nonbg += 1
    frac = nonbg / total if total else 0.0
    print(f"pngcheck: {path}: {width}x{height} type={colortype} "
          f"nonbg={frac:.4f} (min {min_nonbg})")
    if frac < min_nonbg:
        fail(f"{path}: only {frac:.4%} non-background pixels — render is blank")

if __name__ == "__main__":
    main()
