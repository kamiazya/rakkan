# Rectangular symbols in 2-D barcode standards, compared with shape-separated formats (2026-12-05)

**What this is.** A reading of public sources on the rectangular symbols of rMQR and Data
Matrix. It compares how they use shape with the studied use of tile shape to separate formats
(`2026-12-04-tile-shapes.md`, `2026-12-05-format-count.md`). The standards themselves
(ISO/IEC 23941, 16022, 21471) were **not read**: their pages and previews returned 403, and the
texts are paid. Everything below comes from library sources and secondary pages, listed at the
end. It makes no judgement on patentability or infringement.

**Summary.**
- **Telling sizes apart.** rMQR carries its version in its code, protected by a BCH code.
  Data Matrix carries none: its size is measured from the border, and a wrong size is caught
  only indirectly by the Reed–Solomon check.
- **Orientation.** Both standards fix orientation with asymmetric finder patterns, not with the
  aspect ratio.
- **Two differences from the studied formats.** The standards' sizes differ in area and stand
  for capacity, not for namespaces. The studied shapes 8 × 8, 4 × 16 and 2 × 32 all have 64
  cells, so only their aspect tells them apart.

## rMQR (Rectangular Micro QR Code)

- **Sizes.** There are 32 versions, R7 to R17 rows by 27 to 139 columns:
  - rows 7, 9, 15 and 17 come with 43, 59, 77, 99 or 139 columns;
  - rows 11 and 13 come with 27, 43, 59, 77, 99 or 139 columns.

  The number of alignment columns grows with the width. rMQR is a separate symbology, not an
  extension of the square sizes. (zxing-cpp `QRVersion.cpp`, citing the standard's Table 8 and
  Annex D.)
- **Version in the code.** The format information has 18 bits: 6 data bits and 12 parity bits
  of an extended BCH (18, 6) code. The data bits are 1 bit of error-correction level (M or H)
  and 5 bits of version.
  - It is placed twice, each copy under its own fixed mask (0x1FAB2 next to the finder, 0x20A7B
    next to the sub-finder).
  - The reader picks the nearest of the 64 candidates by Hamming distance.
  - Size can also be measured from the finder, the sub-finder and the timing patterns, then
    checked against the valid sizes.
  - Sources: zxing-cpp `QRFormatInformation.cpp`, `QRFormatInformation.h`, `QRDetector.cpp`;
    Wikipedia, citing sections 6.3 and 7.9 of the standard.
- **Orientation.** Set by an asymmetric layout: a 7 × 7 finder (1:1:3:1:1) at the top left, a
  sub-finder (1:1:1:1:1) at the bottom right, and corner patterns.
  - zxing-cpp tries four rotations and keeps one by the top timing row and the
    format-information distance.
  - Mirror reading is not implemented there (`isMirrored = false // TODO`).
- **Lattice.** There are timing patterns on all four sides, plus vertical timing at each
  alignment column. Rows and columns are counted separately.
- **Error correction and mask.** Reed–Solomon over GF(2⁸), at level M (about 15 %) or H
  (about 30 %) only. One fixed data mask, `((y/2) + (x/3)) mod 2 == 0` in the zxing-cpp
  comments; Wikipedia writes `mod 9`. The source matches QR's fourth mask, so it is taken as
  correct here, though this is not confirmed. No penalty rule for runs was found.

## Data Matrix rectangles (ECC 200 and DMRE)

- **Sizes.**
  - ISO/IEC 16022 rectangles: 8 × 18, 8 × 32, 12 × 26, 12 × 36, 16 × 36, 16 × 48.
  - DMRE (ISO/IEC 21471) adds 18 sizes, from 8 × 48 to 26 × 64.
  - The 24 square sizes run from 10 × 10 to 144 × 144.
  - All sizes share one layout and one error-correction scheme, with even rows and columns.

  Sources: zxing `datamatrix/decoder/Version.java`; the bwipp wiki for DMRE.
- **No version in the code.** The size is measured, not decoded:
  - an L-shaped solid border and two alternating timing borders give the rows and the columns;
  - zxing counts the top and right edges separately, adds 1 to an odd count, and treats an
    aspect below 1.5 as square;
  - it then looks the pair up in the table of sizes and rejects a pair that is not there
    (`getVersionForDimensions`).

  No code protects the size itself; the final Reed–Solomon check confirms it only indirectly.
  (zxing `datamatrix/detector/Detector.java`.)
- **Orientation.** The L fixes the rotation. It does not tell a mirror image apart: zxing-cpp
  retries on the transposed matrix (`FlippedL`) after a failure (`DMDecoder.cpp`).
- **Error correction.** Reed–Solomon over GF(2⁸), fixed per size (for example 8 × 18: 5 data
  and 7 check codewords). No mask was found in the sources read.

## Compared with shape-separated formats (interpretation)

- **Same.** Data Matrix decides its size from measured rows and columns alone, which is close
  to using shape as a namespace.
- **Different: purpose.** A standard's size stands for capacity; it does not separate
  namespaces.
- **Different: redundancy.** rMQR also writes into the code what its shape tells, protected by
  BCH. The studied formats rely on the shape alone, measured through lattice estimation.
- **Different: area.** The standards' sizes differ in area. The studied shapes all have 64
  cells, so only the aspect separates them, and the transposed pairs (4 × 16 and 16 × 4) differ
  only by a quarter turn. This is why they collide with the orientation search
  (`2026-12-05-format-count.md`).
- **Orientation.** The standards fix orientation with asymmetric finders and use the aspect at
  most as a hint. A shape-separated watermark has no finder: its orientation and its format
  must both come from the lattice and the decoded packet. Whether a separate orientation
  reference would be needed is open (conjecture).
- **Conjecture, not confirmed.** All Data Matrix rectangles are wider than tall, so a mirrored
  rectangle put upright by the L becomes tall and matches no valid size. Being rectangular may
  therefore help to reject mirror images. Whether the standards specify this was not checked.

## Not checked

- The standards' texts: whether mirror reading is required, Data Matrix masking, and the rMQR
  mask formula.
- Scanner documentation on mirrored Data Matrix (the page returned 406).

## Sources read

- https://www.qrcode.com/en/codes/rmqr.html
- https://en.wikipedia.org/wiki/Rectangular_Micro_QR_Code
- https://en.wikipedia.org/wiki/Data_Matrix
- zxing-cpp `core/src/qrcode/QRVersion.cpp`, `QRFormatInformation.cpp`, `QRFormatInformation.h`,
  `QRDetector.cpp`, `core/src/datamatrix/DMDecoder.cpp` (raw.githubusercontent.com)
- zxing `core/src/main/java/com/google/zxing/datamatrix/decoder/Version.java`,
  `detector/Detector.java`
- https://github.com/bwipp/postscriptbarcode/wiki/Data-Matrix-Rectangular-Extension

**Not read:** iso.org and the ANSI preview of ISO/IEC 23941 (403), the GS1 Data Matrix
guideline (403), a scanner manual page (406), and the paid texts of ISO/IEC 16022 and 21471.
