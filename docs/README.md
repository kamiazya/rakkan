# rakkan documentation

The documents are arranged by what you need from them, following [Diátaxis](https://diataxis.fr/).

## Tutorials: learn by doing

- [Embed a mark and read it back](tutorials/embed-and-read-a-mark.md): embed a 32-bit ID, read it, and check an unmarked image, in a few minutes.

## How-to guides: get a task done

- [Choose a level](how-to-guides/choose-a-level.md): pick `L`, `M` or `H` for what will happen to your images, and measure a level on your own images.
- [Read without knowing the level](how-to-guides/read-without-knowing-the-level.md): one reader for images of several levels, and what it costs.
- [Read images that were downscaled](how-to-guides/read-downscaled-images.md): when the original size is unknown.
- [Check the calculations yourself](how-to-guides/check-the-calculations.md): with your own code, the Rust tests or Lean, and what backs each function.

## Reference: look things up

- [Specification](reference/specification.md): the embedding, the detection, the p-value and the levels, section by section.
- [Public API](reference/public-api.md): what the library crates offer to other code, and why.
- [Formats](reference/formats.md): formats, embedding profiles and detection policies, and what a preview promises.
- [Valid ID spaces](reference/valid-id-space.md): a research specification of which IDs can be issued under a quality profile, with what evidence, and how many together.
- [Test vectors](../test-vectors/README.md): inputs and expected values for other implementations, which may be copied freely (CC0-1.0).
- The API documentation: `cargo doc --workspace --no-deps --open`.

## Explanation: understand

- [What a mark can and cannot show](explanation/what-a-mark-shows.md): what a detection means and does not protect, what the p-value is, what has been measured, and what the application must check.

## Contributing

- [Working on rakkan](contributing/README.md): the tests, the GPU comparison, the evaluation harness and the measurements.
- [Results](contributing/results/README.md): every measurement, with the commands and digests that reproduce it.
- [Findings](contributing/findings.md): a catalogue of the conclusions of the results and the specification, with their status (proved, counted, measured, conjectured), whether they are adopted, and when to revisit them.

CI runs every complete Rust example in the tutorial and the how-to guides as a doctest of `rakkan-embed`.
