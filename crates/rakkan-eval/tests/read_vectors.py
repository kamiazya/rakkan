#!/usr/bin/env python3
"""A second reader of the levels L and M, written from docs/reference/specification.md and not from
the Rust code. It writes test-vectors/read_from_pixels.txt, which read_vectors.rs compares with the
library. This file is a rewrite, made after a first version had been compared with the library. No value is taken from the library.

  python3 crates/rakkan-eval/tests/read_vectors.py > test-vectors/read_from_pixels.txt

It follows the text, one hypothesis at a time, and is slow on large images. It has no level H, no
scale search and no p-value.
"""
import hashlib
import math

WIDTH, HEIGHT, ID = 128, 96, 42
MAGIC = 0x524B
# Section 16: the amplitude, the chip size, the channel and the correction radius.
LEVELS = {"L": (1, 1, "blue", 0), "M": (2, 4, "luma", 1)}


def xorshift32(x):  # section 4
    x ^= (x << 13) & 0xFFFFFFFF
    x ^= x >> 17
    return x ^ ((x << 5) & 0xFFFFFFFF)


def chips(namespace):  # sections 2 and 4: the 64 bits g_k
    x = int.from_bytes(hashlib.sha256(namespace.encode()).digest()[:4], "big")
    bits = []
    for _ in range(64):
        x = xorshift32(x)
        bits.append(x >> 31)
    return bits


def crc16(data, polynomial, crc):
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            crc = ((crc << 1) ^ (polynomial if crc & 0x8000 else 0)) & 0xFFFF
    return crc


def packet(id):  # sections 3 and 14
    crc = crc16(MAGIC.to_bytes(2, "big") + id.to_bytes(4, "big"), 0x1021, 0xFFFF)
    body = id << 16 | crc
    return crc16(body.to_bytes(6, "big"), 0x3D65, 0) << 48 | body


G = chips("rakkan-poc")


def image():
    """Rows of [R, G, B]: a slope, and noise of 0 or 1 in the left half and of 0 to 7 in the right."""
    x, rows = 1, []
    for py in range(HEIGHT):
        row = []
        for px in range(WIDTH):
            pixel = []
            for base in (90, 110, 130):
                x = xorshift32(x)
                pixel.append(base + (px + py) // 16 + (x >> (31 if px < WIDTH // 2 else 29)))
            row.append(pixel)
        rows.append(row)
    return rows


def embed(rows, level):  # section 5, "At a level"
    amplitude, c, channel, _ = LEVELS[level]
    out = []
    for y, row in enumerate(rows):
        out.append([])
        for x, pixel in enumerate(row):
            k = (x // c) % 8 + 8 * ((y // c) % 8)
            bit = packet(ID) >> (63 - k) & 1 ^ G[k]
            add = -amplitude if bit else amplitude
            channels = (2,) if channel == "blue" else (0, 1, 2)
            out[-1].append([min(255, max(0, v + add)) if i in channels else v for i, v in enumerate(pixel)])
    return out


def wiener(plane, c):  # section 12
    height, width, r = len(plane), len(plane[0]), 4 * c
    sums = [[(0, 0)] * (width + 1) for _ in range(height + 1)]
    for y in range(height):
        a = b = 0
        for x in range(width):
            a, b = a + plane[y][x], b + plane[y][x] ** 2
            above = sums[y][x + 1]
            sums[y + 1][x + 1] = (above[0] + a, above[1] + b)
    out = []
    for y in range(height):
        top, bottom = max(0, y - r), min(height, y + r)
        out.append([])
        for x in range(width):
            left, right = max(0, x - r), min(width, x + r)
            n = (bottom - top) * (right - left)
            s, s2 = (
                sums[bottom][right][i] - sums[top][right][i] - sums[bottom][left][i] + sums[top][left][i]
                for i in (0, 1)
            )
            variance = (n * s2 - s * s) / (n * n)
            out[-1].append((plane[y][x] - s / n) / max(variance, 1.0))
    return out


def read(rows, level):  # sections 6, 10 and 14
    _, c, channel, radius = LEVELS[level]
    if channel == "blue":
        plane = [[p[2] for p in row] for row in rows]
    else:
        plane = [[(299 * p[0] + 587 * p[1] + 114 * p[2] + 500) // 1000 for p in row] for row in rows]
    values = wiener(plane, c)
    height, width = len(values), len(values[0])
    decodable, weights, passing = 0, [0] * 33, []
    for dy in range(8 * c):
        for dx in range(8 * c):
            tiles = []
            for ty in range(dy, height - 8 * c + 1, 8 * c):
                for tx in range(dx, width - 8 * c + 1, 8 * c):
                    tile = [
                        sum(values[ty + v * c + j][tx + u * c + i] for j in range(c) for i in range(c)) / c**2
                        for v in range(8)
                        for u in range(8)
                    ]
                    mean = sum(tile) / 64
                    tiles.append([value - mean for value in tile])
            n = len(tiles)
            if n < 2:
                continue
            z, word = [], 0
            for k in range(64):
                r = [tile[k] for tile in tiles]
                mean = sum(r) / n
                sigma = math.sqrt(sum((v - mean) ** 2 for v in r) / (n - 1) / n)
                if sigma == 0 or mean == 0:
                    break
                z.append((-mean if G[k] else mean) / sigma)
                word = word << 1 | (z[k] < 0)
            if len(z) < 64:
                continue
            decodable += 1
            # Bits 16 to 47 are the ID, so the other 32 are the check bits.
            weights[bin(word ^ packet(word >> 16 & 0xFFFFFFFF)).count("1")] += 1
            for flip in [None] + (list(range(64)) if radius else []):
                near = word if flip is None else word ^ 1 << (63 - flip)
                id = near >> 16 & 0xFFFFFFFF
                if near == packet(id):
                    z_min = min(abs(v) for k, v in enumerate(z) if k != flip)
                    passing.append(f"{dx}:{dy}:{id:08x}:{int(flip is not None)}:{z_min:.12g}")
    return decodable, weights, passing


def main():
    print("# Written by read_vectors.py, which reads as docs/reference/specification.md says and does not use")
    print("# the library. docs/how-to-guides/check-the-calculations.md explains the images and the lines.")
    plain = image()
    marked = embed(plain, "M")
    images = {
        "plain": plain,
        "marked-L": embed(plain, "L"),
        "marked-M": marked,
        "cropped-M": [row[3:] for row in marked[5:]],
    }
    for name, rows in images.items():
        sums = [sum(p[i] for row in rows for p in row) for i in range(3)]
        print(f"image {name} = {len(rows[0])} {len(rows)}", *sums)
        for level in LEVELS:
            decodable, weights, passing = read(rows, level)
            print(f"read {name} {level} =", decodable, ",".join(map(str, weights)), *passing or ["none"])


if __name__ == "__main__":
    main()
