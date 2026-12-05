# Prior-art survey for three studied techniques (2026-12-05)

**What this is.** A first search of public literature for three techniques studied in the
results of 2026-12-04 and 2026-12-05, to prepare a patent re-check before any of them is
adopted. It makes no judgement on patentability or infringement, and it is not that re-check.
Patent documents found are not listed here.

**Summary.**

| Technique | Close prior art found | Not found |
|---|---|---|
| 1. Ignoring smooth decoded words at detection; not issuing smooth or shift-risky IDs | At issuing: fiducial-marker codebooks exclude codewords that form simple geometric patterns because they occur in natural scenes, and guarantee distance under rotation | Discarding a decoded word at detection because its sign pattern is spatially smooth; excluding IDs that a 2-D translated read turns into another valid word |
| 2. Separating formats by the tile's aspect (8 × 8, 4 × 16, 2 × 32) | Formats told apart by tile size (square tiles of different sizes) and by header bits; rectangular symbol shapes in 2-D barcodes; a reported remark that non-square tiles reduce the rotation ambiguity to 180° (not verified in the original) | Tile aspect used as a format or namespace separator |
| 3. Stretching the plane so a rectangular lattice is square, estimating with the square-lattice method, mapping back | Affine estimation from periodic lattices whose two directions may have different spacings; tiles whose width and height are changed unequally, with the image re-shaped before decoding | The stretch-estimate-map-back procedure stated as such |

## Note added after a review (2026-12-05)

- **What was already known.** An earlier survey (2026-12-02, not published) had already confirmed in the original literature that a non-square tile reduces the orientation ambiguity; that survey led to the study of non-square tiles. This note did not carry that over, and its remark in section 2 that the original was "not verified" is superseded by that earlier confirmation. What is new here is the purpose: using tile shape to separate formats, which is distinct from the synchronisation principle.
- **Follow-up reading.** The two-dimensional self-synchronising codes and the fiducial-marker dictionaries were read in full afterwards and compared in `2026-12-05-shift-codes.md`; the rectangular symbols of 2-D barcode standards are compared separately.
- **What remains before adoption.** An earlier patent check covered the method as it stood on 2026-12-02. Before any of the techniques here (issuing or detection rules, shape-separated formats, rectangular lattice estimation, shift-invariant codes) becomes part of the method, a re-check is to be made of: the claims of the patent documents found (not only their first parts), their counterparts in other countries, continuations and prosecution history, and the full text of the papers known only from abstracts. This note makes no judgement on patentability or infringement.

## 1. Smooth words and risky IDs

- **Olson, "AprilTag: A robust and flexible visual fiducial system", ICRA 2011**
  (<https://april.eecs.umich.edu/pdfs/olson2011a.pdf>, section V.A, read).
  - The codebook generation rejects codewords whose pattern is geometrically simple, measured
    by the number of rectangles needed to draw it, because "such simple geometric patterns
    commonly occur in natural scenes, resulting in false positives".
  - It also keeps a minimum Hamming distance under all four rotations.
  - It notes that an earlier system forbade two codes that occur by chance.
  - Differences: these are fiducial markers, not watermarks. The exclusion is at code
    generation only, with no rule at detection, and only rotations are covered, not
    translations.
- **Garrido-Jurado et al., ArUco, 2014.** Reported, from secondary sources only, to build its
  dictionaries by the number of bit transitions and by the distance of a word to its own
  rotations. The original was not read.
- **LFTag** (<https://arxiv.org/pdf/2006.00842v1.pdf>). Reported from a search summary to drop
  low-complexity patterns to reduce false positives. Not read in full.
- **QR code mask selection (ISO/IEC 18004).** Penalties for runs and 2 × 2 blocks of one
  colour choose among masks, so a pattern is changed rather than an ID excluded. Known from
  tutorials and libraries only (<https://www.thonky.com/qr-code-tutorial/data-masking>); the
  standard was not obtained.
- **Comma-free codes (Golomb, Gordon and Welch, 1958)**
  (<https://en.wikipedia.org/wiki/Comma-free_code>). No word read across the boundary of two
  concatenated words is a valid word. This is the 1-D counterpart of excluding IDs that a
  shifted read turns into another packet. It does not cover 2-D tiles.

## 2. Tile aspect as a format separator

- Patent literature shows formats (protocols) told apart by tile size (a large square tile,
  and a smaller square tile with bits that mark the format) and by header bits. No example with
  differently shaped tiles was found in the parts read.
- 2-D barcodes (ISO/IEC 16022) have rectangular symbol sizes, from 8 × 18 to 16 × 48. These
  are symbol sizes, not format separation. The standard was not obtained.
- A remark that non-square tiles (K ≠ L) reduce the rotation ambiguity to 180° is attributed
  in search summaries to Delannay's thesis "Digital Watermarking Algorithms Robust Against
  Loss of Synchronization" (2004) or to Lichtenauer et al. Neither original was read; the
  second could not be fetched.

## 3. Stretch, estimate, map back

- Patent literature on periodic-lattice watermarks models the points as the crossings of two
  families of equally spaced lines, whose spacings may differ between the families. It
  estimates a general affine matrix from them; its implementation uses square patterns.
- Kutter (SPIE 3528, 1998) estimates geometric distortions from autocorrelation peaks. Known
  from the abstract and secondary sources only.
- Patent literature on screen watermarks changes the width and the height of tiles unequally
  and re-shapes the captured image to the right aspect before decoding. There, the stretch
  corrects the appearance; it is not used as a tool of lattice estimation.
- A 2026 preprint (<https://arxiv.org/abs/2601.18385>, abstract only) codes the lattice lines
  differently in the two directions. Its abstract does not mention rectangular tiles or a
  stretch to a square.
- Conjecture, not a finding: a general affine estimator already covers rectangular lattices,
  so the procedure may be read as a change of basis.

## Not checked

- The originals of ArUco and ARTag, and the remark about non-square tiles.
- The standards ISO/IEC 18004 and 16022.
- The full text of the patent documents (only their first parts were read).
- Non-English literature.

This survey is a starting point for the re-check, which remains to be done.
