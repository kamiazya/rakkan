# wallpaper-pd-cc0: 40 real images for the evaluation

Forty photographs and artworks of the kinds people use as wallpapers, all from Wikimedia Commons and all either in the public domain or dedicated to it with CC0. They are used by `docs/contributing/results/2026-11-30-real-images.md`. The images themselves are not in the repository; `manifest.tsv` lists where each one comes from, and `fetch.sh` downloads them, checks their SHA-256 and prepares them.

```
datasets/wallpaper-pd-cc0/fetch.sh
./target/release/rakkan-eval --images datasets/wallpaper-pd-cc0/png --out runs/real-default
```

The default is robustness level `L`. The run above should give `summary.md` `b46d409cb008c7ff19d4872c36c4b5fd2e6763c6c1a7f37e618365405b5310dd`, `trials.jsonl` `d16c4c55c759bd70436d454f953dba7c9d17af31cac7ecdd1c9a21aa4a8c56e3` and `images.jsonl` `df58abd5a5218af254d433e23b7291d585c5312c584a4b46199eddc8c465ad0f` (SHA-256). With `--legacy` (the plain packet of `docs/contributing/results/2026-11-30-real-images.md`), it gives `3243b8c4…be82`, `5d84fb97…a9` and `5306df6a…58`.

## Licences

Only two licences were accepted, as shown on each file's Commons page:

- **Public domain**: works of the US federal government (`{{PD-USGov-NPS}}`, `{{PD-USGov-NOAA}}`, `{{PD-USGov-NASA}}` and `{{PD-USGov-NASA-AP}}`), and one painting whose author died in 1926 (`{{Licensed-PD-Art|PD-old-auto-expired|Cc-zero}}`: the painting is in the public domain and the photograph of it is CC0).
- **CC0**: `{{Cc-zero}}` and `{{self|cc-zero}}`, including Metropolitan Museum of Art and Art Institute of Chicago open-access images and `{{Unsplash}}` (which applies `{{Cc-zero}}` to photos published on Unsplash under its earlier CC0 terms).

A file was rejected if any of these held:

- the Commons metadata said attribution is required, or the licence was not CC0 or public domain;
- the page also carried a licence with conditions (for example `{{cc-by-2.0}}` next to `{{PD-USGov-NPS}}`, which happens with Flickr imports; four otherwise suitable NPS photos were dropped for this);
- it came from Unsplash and was still in `Category:Images from Unsplash (review needed)`, that is, Commons had not yet confirmed that the photo was published under the earlier CC0 terms. Only three Unsplash files with a completed review remain.

The licence and tag columns of the manifest record what the page showed on 2026-11-30, at the revision in `page_revision`. Licence statements are the uploaders' and Commons reviewers' claims; they were read, not independently verified. Some photographs show buildings or bridges; none shows a person as its subject.

## Kinds

Eight kinds, five images each, chosen by hand from Commons searches for each kind (for example `hastemplate:"PD-USGov-NPS" fog`, `hastemplate:"Cc-zero" MET textile pattern`, `incategory:"Images_from_Unsplash" sky clouds`), so the set is not a random sample:

| Kind | Files | Content |
|---|---|---|
| landscape | 01–05 | mountains and hills by day (NPS) |
| sky | 06–10 | clouds, cloudy and twilight skies (Unsplash, NOAA) |
| gradient | 11–15 | fog and sunsets, with large smooth areas (Unsplash, NPS) |
| texture | 16–20 | textile patterns and a textile design (MET) and a macro of dried flower buds: fine, repetitive detail |
| dark | 21–25 | a misty forest, a log pile, tree silhouettes at dusk, a snowy path, clouds under a black sky seen from orbit (NASA); the last two are mostly bright |
| night | 26–30 | night sky with aurora (NPS), an illuminated bridge, ruin and tower, noctilucent clouds seen from orbit (NASA) |
| space | 31–35 | the Earth from orbit: city lights at night, a full disc, mountains and clouds by day (NASA) |
| illustration | 36–40 | woodblock prints by Hiroshige (MET) and two paintings by Monet (Art Institute of Chicago) |

## Download and preparation

- **What is downloaded.** The 1280-pixel-wide JPEG thumbnail that Commons serves for each file (`download_url`), not the original. Commons answered requests for the originals with HTTP 429 and asked automated clients to use the standard thumbnail sizes instead. The thumbnail is a resampled and re-encoded copy made by Commons, so every image in the set has been through at least one JPEG compression and one downscale before the evaluation sees it. `commons_sha1` is the SHA-1 that Commons reports for the original, which identifies the exact file version the thumbnail was made from.
- **Stability.** Commons may regenerate a thumbnail with different bytes, for example after a change of its scaler. `fetch.sh` then reports a mismatch of `download_sha256`; the set as evaluated is the one with the recorded digests. This happened to `11-gradient` on 2026-12-05: the thumbnail's bytes changed while the prepared PNG stayed identical, so only its `download_sha256` was updated.
- **Preparation.** `rakkan-prepare` (in `crates/rakkan-eval/src/bin`) takes the central square of side `min(W, H)` at offset `(floor((W − s) / 2), floor((H − s) / 2))`, resizes it to 512 × 512 with `image` 0.25 `imageops::resize` and `FilterType::Lanczos3`, and writes an 8-bit RGB PNG. 512 × 512 is the size of the synthetic images of the earlier reports, so crop offsets, tile counts and the resize conditions are the same. EXIF orientation is ignored and alpha is dropped. `png_sha256` is the digest of the result with the crate versions in `Cargo.lock`.
- **Courtesy.** `fetch.sh` sends a generic browser User-Agent, waits `DELAY` seconds (default 10) between downloads, and lets `curl` retry after a 429 answer. Commons often answers 429 at first; `curl` then prints `error: 429` for the attempt and retries, and only the final status counts.

## Manifest columns

`name` (file name without extension, also the order in which `rakkan-eval` reads the PNGs), `kind`, `page_id` (Commons page ID of the file), `page_url` (percent-encoded, like `download_url`), `page_revision` (revision of the page whose licence was read), `download_url`, `author` (as on the page; the author or the publishing agency), `license` (as Commons reports it), `license_tag` (the licence template on the page), `retrieved`, `commons_sha1`, `download_sha256`, `png_sha256`.
