# Test vectors

Inputs and expected values of [rakkan](https://github.com/kamiazya/rakkan), a watermark that puts a 32-bit ID into an image. Use them to check another implementation, in any language, against the [specification](../docs/reference/specification.md).

They are samples, not a proof: an implementation that agrees with all of them can still be wrong elsewhere. If you read a copy of this file in another project, its links to other directories lead into the rakkan repository.

## License

Everything in this directory, this README included, is under [CC0-1.0](../LICENSES/CC0-1.0.txt): copy it, change it and distribute it, without asking and without naming the source. CC0 does not grant any patent or trademark rights.

This holds for this directory only. The programs that made the values, the tests that read them and the rest of rakkan, the specification included, are under [AGPL-3.0-only](../LICENSE).

## Which version they belong to

The specification has no version number yet, and the format may change while rakkan is a preview. The vectors belong to the specification in the same commit, so note the commit when you copy them. They cover the formats that [formats.md](../docs/reference/formats.md) calls `rakkan-poc/parity/c1-blue` (level `L`), `rakkan-poc/parity/c4-luma` (level `M`) and, for the packet and its decoding only, `rakkan-poc/plain/c1-blue`.

## The files

| File | Checks | Sections of the specification | Numbers |
|---|---|---|---|
| [`xorshift32.txt`](#xorshift32txt) | one step of the random number generator | 4 | hexadecimal |
| [`chip_word.txt`](#chip_wordtxt) | 32 steps: a chip word, and the state after it | 4 | decimal |
| [`crc16_ccitt_false.txt`](#crc16_ccitt_falsetxt) | the CRC of the packet | 3 | decimal |
| [`packet_and_decode.txt`](#packet_and_decodetxt) | the packet of an ID, and the ID of a packet with wrong bits | 3, 14, 16 | hexadecimal, `T` decimal |
| [`tile_pattern_pixel.txt`](#tile_pattern_pixeltxt) | embedding into one pixel | 5, 7 | decimal |
| [`tile_pattern_word.txt`](#tile_pattern_wordtxt) | the same for four bytes of an image, as a GPU shader does it | 5, 7 | decimal |
| [`read_from_pixels.txt`](#read_from_pixelstxt) | from the pixels of an image to an ID | 2 to 6, 10, 12, 14, 16 | decimal, IDs hexadecimal |

- **Format.** ASCII text, one case per line, fields separated by single spaces. Lines that start with `#` are comments.
- **Comparing.** Every value is an exact integer and has to be equal. The only exception is `Z_MIN` in `read_from_pixels.txt`, a rounded floating-point number, which needs a tolerance.
- **Units.** Pixel values and amplitudes are levels of an 8-bit channel (0 to 255); positions and sizes are pixels. The other numbers have no unit.

In every file but the last, each number except `T` is an unsigned 32-bit word, or a 64-bit word where it has 16 hexadecimal digits.

### xorshift32.txt

`INPUT OUTPUT`: the state before and after one step. 1,088 cases: 64 boundary values, then 1,024 random ones.

### chip_word.txt

`SEED CHIPS STATE`: the chip word of 32 steps from `SEED`, and the state after them. With the seed of a key, `CHIPS` is `G0`; with that `STATE` as the seed, it is `G1`. The first two lines are those of the namespace `rakkan-poc`. 1,006 cases.

### crc16_ccitt_false.txt

`MAGIC ID CRC`: the CRC-16/CCITT-FALSE of the low 16 bits of `MAGIC` and then the 32 bits of `ID`, both big-endian. The higher bits of `MAGIC` are ignored; the specification only uses the magic 21067 (`0x524B`), as in the first line. 1,006 cases.

### packet_and_decode.txt

| Line | Meaning |
|---|---|
| `packet CODE ID = PACKET` | the packet of `ID`; `CODE` is `plain` (section 3) or `parity` (section 14) |
| `decode CODE T WORD = ID` | the only ID whose packet differs from `WORD` in at most `T` bits |
| `decode CODE T WORD = none` | no packet is that near |

106 packets and 238 decodings. `T` goes up to 1 for `plain` and 3 for `parity`, where never more than one packet is near enough.

### tile_pattern_pixel.txt

`P0 P1 X Y MASK SCALE AMP PIXEL RESULT`: the pixel at column `X` and row `Y` before and after embedding. 4,103 cases.

- `P0` and `P1` are the pattern words of section 7, not the chip words `G0` and `G1`. A set bit raises the pixel, and a clear bit lowers it. The most significant bit of `P0` is position 0, that of `P1` position 32.
- `PIXEL` and `RESULT` hold four channels, channel 0 in the lowest 8 bits: `R + 256 · G + 65536 · B + 16777216 · A`.
- Bit `j` of `MASK` selects channel `j`: 4 is blue, 7 is R, G and B. Higher bits than bit 3 are ignored, and a channel that is not selected stays as it is.
- `SCALE` is the chip size `c`, and `AMP` the amplitude `A`.

Some cases have arguments that no level uses. For them the vectors fix what the specification leaves open: a `SCALE` of 0 counts as 1, and of `AMP` only the low 8 bits count.

### tile_pattern_word.txt

`P0 P1 W CHANNELS MASK WIDTH SCALE AMP WORD RESULT`: the image is a sequence of bytes, row after row without padding, and `WORD` is its bytes `4W` to `4W + 3`, the first one in the lowest 8 bits. `CHANNELS` is the number of bytes of a pixel, and `WIDTH` the pixels in a row. The other columns are as in `tile_pattern_pixel.txt`. 4,103 cases.

Byte `b` belongs to channel `b mod CHANNELS` of pixel `⌊b / CHANNELS⌋`, counted from the top left. Also fixed here for unusual arguments: `b` is taken modulo 2³², `CHANNELS` and `WIDTH` of 0 count as 1, and bits 4 to 31 of `MASK` select the channels 4 to 31. Channels above 31 never change.

### read_from_pixels.txt

Four small images, each read at the levels `L` and `M`. You make the images yourself, in integers:

- `plain` is 128 × 96. Start with the 32-bit number `x = 1`. Go through the rows from the top, each row from the left, and in each pixel through R, G, B with `base` = 90, 110, 130. For each of them, replace `x` by one xorshift32 step of it (section 4); the value is `base + ⌊(px + py) / 16⌋ + (x >> s)`, where `px` is the column, `py` the row, and `s` is 31 in the left half (`px < 64`) and 29 in the right half.
- `marked-L` and `marked-M` are `plain` with ID 42 embedded at that level (section 5), under the key of the namespace `rakkan-poc` (section 2).
- `cropped-M` is `marked-M` without its first 3 columns and its first 5 rows.

| Line | Meaning |
|---|---|
| `image NAME = WIDTH HEIGHT R G B` | the size, and the sum of each channel, to check your copy of the image |
| `read NAME LEVEL = COUNT WEIGHTS PASSES` | the decodable hypotheses; how many of them have 0, 1, … 32 wrong check bits (section 6, "p-value"); each hypothesis that passes, in order of `dy` and then `dx`, or `none` |

A pass is `dx:dy:ID:CORRECTED:Z_MIN`, with the ID in hexadecimal and the number of corrected bits. Compare `Z_MIN` with a tolerance, such as a relative 10⁻⁹. Compare the weights too, not only the ID: a small mistake often leaves the ID right.

These images do not show everything: no value is near 0 or 255, every hypothesis is decodable, and there is no level `H`, no resized image and no alpha channel.

## How they were made

All values were computed by programs of this project and of [takakazu](https://github.com/kamiazya/takakazu), a code generator by the same author. None comes from a third party. For the five files that takakazu printed, its [Output Exception](https://github.com/kamiazya/takakazu/blob/fee578cefa04ec2d875954e787448a3b29d0167f/OUTPUT-EXCEPTION.md) allows distribution under any terms.

| File | Made by | Read by the test |
|---|---|---|
| `packet_and_decode.txt` | the Lean model in [`formal/`](../formal/README.md): `bash formal/check.sh` compares the file with what it prints, `--update` writes it | [`formal_model.rs`](../crates/rakkan-detect/tests/formal_model.rs) |
| `read_from_pixels.txt` | [`read_vectors.py`](../crates/rakkan-eval/tests/read_vectors.py), a second reader in plain Python, written from the specification without using the library | [`read_vectors.rs`](../crates/rakkan-eval/tests/read_vectors.rs) |
| the other five | Lean models of takakazu, evaluated by compiled Lean. The generators are no longer in this repository; [PROVENANCE.md](../PROVENANCE.md#former-lean-models-in-lean) names the commit that has them | `tests.rs` next to each function in [`rakkan-kernels`](../crates/rakkan-kernels/src); the CRC also by [`rakkan-gpu`](../crates/rakkan-embed/src/bin/rakkan-gpu.rs), which compares a GPU shader with the CPU |
