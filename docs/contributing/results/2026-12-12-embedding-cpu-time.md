# CPU time of the generated embedding, re-measured (2026-12-12)

**Question.** How much longer does the uniform CPU embedding take since its pixels go through the generated `tile_pattern_masked_pixel` (see [generated embedding on lavapipe](2026-12-06-generated-embedding-lavapipe.md)), for 3 and 4 channels at each level, and how much does that change the time of embedding plus detection?

## Result in short

- **Level L (the default: blue, amplitude 1, chip 1): about 1.5 to 1.75 times the former time.** Medians of 5.0–6.1 ms became 8.3–9.0 ms on a 2048 × 2048 image. The earlier figure of 1.6 to 1.7 times roughly holds: 1.56 to 1.65 with 3 channels and 1.48 to 1.75 with 4, depending on the run.
- **Level M (luma, amplitude 2, chip 4): 4 to 8 % longer.** Level H (luma, amplitude 4, chip 4): the same or slightly shorter (0.96 to 1.00).
- **Next to detection the difference is small.** The level's detector takes 440–500 ms at L and M and 8–10 s at H on the same image, so the embedding's share of embedding plus detection goes from about 1.1 % to 1.8 % at L, from 2.1 % to 2.3 % at M, and stays at 0.1 % at H.
- **The two functions give the same bytes** in every case measured (the program stops otherwise).

The former body touched only the selected bytes of each pixel (one at L); the generated function computes all four lanes and selects by the mask, which costs most where the mask selects one channel.

## Method

`rakkan-embed-bench` (`crates/rakkan-eval/src/bin/rakkan-embed-bench.rs`) compiles `rakkan_embed::embed_level` and a copy of the body of `embed_coded` at commit `dd8d052` into one release binary. For each level and for 3 and 4 channels it builds one random 2048 × 2048 image (SplitMix64, fixed seed), checks that the two give the same bytes, warms both once, then times 15 alternating repetitions of each (former first on even repetitions, generated first on odd ones), each on a fresh copy of the image, timing only the call. It also times the level's detector (`LevelDetector::detect`, 5 runs) on the marked image for the end-to-end share. It prints the median, minimum, maximum and interquartile range, the ratio of the medians, every raw time, and the load average before and after.

Command, from the repository root, run three times in a row:

```sh
cargo build --release --locked -p rakkan-eval --bin rakkan-embed-bench
./target/release/rakkan-embed-bench 15 2048
```

Environment: Ubuntu 24.04.5 LTS, Linux 6.18 x86_64, 4 × Intel Xeon @ 2.30 GHz, rustc 1.97.1 (8bab26f4f 2026-07-14), on the branch of the generated embedding with main merged, where this program was added; `Cargo.lock` SHA-256 `cdd76c5731387b5b196b4210bde27d68d2c5a52c2f6c3f082d1899b8595a50ce`. The runs held the machine's lock for heavy jobs, but the machine is shared: the 1-minute load average was 1.0 to 2.5 (on 4 cores) during the runs, and the 5-minute average fell from 5.5 to 4.2, as the earlier jobs ended. Maxima are up to 1.9 times the median in some cases; the interquartile ranges are at most 0.81 ms. The first timed call of the former body (repetition 0, which runs it first) is 1.6 to 1.9 times its median in every run despite the warm-up call; the medians are hardly affected.

## Medians per run (ms)

| Level | Channels | Former, runs 1 / 2 / 3 | Generated, runs 1 / 2 / 3 | Generated / former | Detection | Embedding share, former → generated |
|---|---|---|---|---|---|---|
| L | 3 | 5.09 / 5.38 / 5.29 | 8.38 / 8.39 / 8.26 | 1.65 / 1.56 / 1.56 | 442–482 | 1.1 % → 1.7–1.9 % |
| L | 4 | 4.98 / 6.10 / 6.10 | 8.70 / 9.00 / 9.02 | 1.75 / 1.48 / 1.48 | 446–483 | 1.1–1.3 % → 1.8–1.9 % |
| M | 3 | 10.23 / 10.34 / 10.37 | 10.70 / 10.73 / 10.81 | 1.05 / 1.04 / 1.04 | 453–498 | 2.0–2.2 % → 2.1–2.3 % |
| M | 4 | 10.37 / 9.91 / 10.48 | 10.95 / 10.66 / 11.24 | 1.06 / 1.08 / 1.07 | 463–467 | 2.1–2.2 % → 2.2–2.4 % |
| H | 3 | 10.77 / 10.96 / 11.17 | 10.48 / 10.52 / 10.79 | 0.97 / 0.96 / 0.97 | 8,091–9,971 | 0.1 % → 0.1 % |
| H | 4 | 11.19 / 11.15 / 11.20 | 10.96 / 11.11 / 11.21 | 0.98 / 1.00 / 1.00 | 9,011–9,526 | 0.1 % → 0.1 % |

## Limits

- One machine, one image size, one random image per case; no other CPU or compiler.
- The machine was shared, so the absolute times carry noise; the ratios come from alternating repetitions in one process and are steadier than the times.
- Only the embedding call is timed. Decoding and encoding the image file, which an end-to-end use also pays, are not included; the share above uses detection only.

## Raw output

The full output of the three runs (every time in microseconds):

```text
## run 1
# Embedding CPU time, former body against the generated function

2048 × 2048 pixels, 15 alternating repetitions per function, ID 0x12345678, key `Key::poc()`.
Load average before: 2.48 3.65 5.51 4/158 8247

| level | channels | former median (min–max, IQR) ms | generated median (min–max, IQR) ms | generated / former | detection median ms | embedding share of embed + detect, former → generated |
|---|---|---|---|---|---|---|
| L | 3 | 5.09 (4.97–8.04, 0.13) | 8.38 (8.23–10.41, 0.15) | 1.65 | 441.7 | 1.1 % → 1.9 % |
| L | 4 | 4.98 (4.82–8.82, 0.75) | 8.70 (8.40–10.13, 0.41) | 1.75 | 445.8 | 1.1 % → 1.9 % |
| M | 3 | 10.23 (9.87–11.10, 0.20) | 10.70 (10.46–10.82, 0.22) | 1.05 | 453.1 | 2.2 % → 2.3 % |
| M | 4 | 10.37 (10.13–11.92, 0.22) | 10.95 (10.66–11.84, 0.35) | 1.06 | 457.9 | 2.2 % → 2.3 % |
| H | 3 | 10.77 (10.58–11.47, 0.14) | 10.48 (10.32–11.44, 0.10) | 0.97 | 8091.2 | 0.1 % → 0.1 % |
| H | 4 | 11.19 (11.13–12.61, 0.20) | 10.96 (10.87–13.22, 0.80) | 0.98 | 9010.9 | 0.1 % → 0.1 % |

Load average after: 1.30 2.91 5.05 1/150 8364

Detection is the level's detector (`LevelDetector::detect`), at most 5 runs per case; it is the same code for both.

## Raw times (µs)

- L, 3 channels, former: 8040 5020 5025 5195 5185 5088 5093 5152 5096 4979 4974 5135 5061 4996 4995
- L, 3 channels, generated: 8846 8374 8227 10413 8803 8440 8457 8434 8303 8270 8384 8261 8385 8372 8278
- L, 3 channels, detection: 446669 440563 438704 443694 441671
- L, 4 channels, former: 8820 5697 5051 4834 4822 4983 4924 4911 5512 5005 4945 4976 4949 5735 6434
- L, 4 channels, generated: 10133 8752 8462 8397 8566 8702 8553 8424 8728 8654 8693 8765 9580 8977 8987
- L, 4 channels, detection: 481853 437807 449034 437791 445766
- M, 3 channels, former: 11098 10331 10482 10159 10225 10129 10314 10016 9867 10197 10352 10239 10293 10117 10067
- M, 3 channels, generated: 10823 10798 10723 10635 10582 10795 10758 10689 10527 10461 10804 10816 10698 10538 10573
- M, 3 channels, detection: 451580 457539 458189 447942 453057
- M, 4 channels, former: 11923 10428 10126 10164 10140 10459 10375 10385 10207 10161 10363 10393 10355 10486 10428
- M, 4 channels, generated: 11843 10949 10658 10666 10695 11729 11052 11023 10726 10706 10689 10919 11022 11054 11000
- M, 4 channels, detection: 464329 457787 457947 459752 449516
- H, 3 channels, former: 11469 11061 10692 10701 10673 10718 10583 10728 10837 10814 10755 10768 11096 10859 10793
- H, 3 channels, generated: 10698 11439 10368 10332 10516 10469 10485 10321 10542 10528 10411 10515 10481 10509 10430
- H, 3 channels, detection: 8054714 8013295 8091223 9268054 10017687
- H, 4 channels, former: 11686 11381 11290 11186 11184 11157 11208 11195 11140 11181 11193 11805 11133 11174 12610
- H, 4 channels, generated: 11107 13219 10963 10924 10944 10949 10936 10933 11741 10874 11846 10940 11036 11080 12592
- H, 4 channels, detection: 10275435 10831135 9010851 8279833 8473950
## run 2
# Embedding CPU time, former body against the generated function

2048 × 2048 pixels, 15 alternating repetitions per function, ID 0x12345678, key `Key::poc()`.
Load average before: 1.30 2.91 5.05 1/150 8365

| level | channels | former median (min–max, IQR) ms | generated median (min–max, IQR) ms | generated / former | detection median ms | embedding share of embed + detect, former → generated |
|---|---|---|---|---|---|---|
| L | 3 | 5.38 (5.16–9.00, 0.59) | 8.39 (8.22–13.08, 0.40) | 1.56 | 471.0 | 1.1 % → 1.7 % |
| L | 4 | 6.10 (5.99–11.49, 0.08) | 9.00 (8.90–12.51, 0.73) | 1.48 | 455.0 | 1.3 % → 1.9 % |
| M | 3 | 10.34 (9.88–11.14, 0.31) | 10.73 (10.28–11.24, 0.21) | 1.04 | 498.1 | 2.0 % → 2.1 % |
| M | 4 | 9.91 (9.86–12.33, 0.19) | 10.66 (10.58–10.72, 0.09) | 1.08 | 466.9 | 2.1 % → 2.2 % |
| H | 3 | 10.96 (10.54–11.34, 0.24) | 10.52 (10.20–11.44, 0.41) | 0.96 | 9971.0 | 0.1 % → 0.1 % |
| H | 4 | 11.15 (10.75–13.06, 0.25) | 11.11 (10.80–11.72, 0.13) | 1.00 | 9094.3 | 0.1 % → 0.1 % |

Load average after: 1.05 2.34 4.61 1/146 8399

Detection is the level's detector (`LevelDetector::detect`), at most 5 runs per case; it is the same code for both.

## Raw times (µs)

- L, 3 channels, former: 9003 5166 5179 5158 8793 5306 5437 5885 5553 5289 6133 5306 5291 5724 5380
- L, 3 channels, generated: 8353 8232 8217 8311 8618 8338 9341 8386 8607 8714 8264 8283 9151 13076 8567
- L, 3 channels, detection: 485617 468138 466604 471033 471871
- L, 4 channels, former: 11492 6263 6034 6121 6036 6075 6085 6149 6101 6066 6108 5992 6048 6101 6171
- L, 4 channels, generated: 12509 9237 8900 9818 8973 9001 8958 9721 9036 8906 8961 8896 9685 9022 8898
- L, 4 channels, detection: 485502 471348 439586 454954 440447
- M, 3 channels, former: 11135 9903 10146 9882 9946 9920 10154 10482 10261 10336 10376 10394 10458 10450 10612
- M, 3 channels, generated: 10410 10451 10556 10448 10279 11109 11238 10727 10655 10743 10768 10733 10725 10737 10929
- M, 3 channels, detection: 504455 498112 503554 480769 449828
- M, 4 channels, former: 12325 9920 9929 9898 9898 9941 10810 9884 9895 9861 9912 9894 9871 10083 10827
- M, 4 channels, generated: 10676 10691 10697 10658 10600 10644 10590 10612 10604 10580 10703 10687 10720 10656 10595
- M, 4 channels, detection: 462446 469278 469493 466946 461831
- H, 3 channels, former: 11335 10727 10535 10608 10576 10851 11050 10879 11029 11306 11090 11090 11206 10958 10891
- H, 3 channels, generated: 10367 10200 10197 10240 10345 10523 10383 10485 10752 11438 10999 10588 10774 10686 10786
- H, 3 channels, detection: 9971034 8248500 8789544 10145308 10030221
- H, 4 channels, former: 13055 11198 11153 10922 10829 11195 11967 11107 10944 11139 11180 11172 11161 10746 10883
- H, 4 channels, generated: 11258 11131 11157 10865 11137 11181 11720 11099 11111 10915 11175 11046 11066 10804 10876
- H, 4 channels, detection: 9094277 8416569 9496895 9046053 9609972
## run 3
# Embedding CPU time, former body against the generated function

2048 × 2048 pixels, 15 alternating repetitions per function, ID 0x12345678, key `Key::poc()`.
Load average before: 1.05 2.34 4.61 1/146 8400

| level | channels | former median (min–max, IQR) ms | generated median (min–max, IQR) ms | generated / former | detection median ms | embedding share of embed + detect, former → generated |
|---|---|---|---|---|---|---|
| L | 3 | 5.29 (5.25–9.38, 0.06) | 8.26 (8.16–8.75, 0.07) | 1.56 | 482.4 | 1.1 % → 1.7 % |
| L | 4 | 6.10 (5.89–10.66, 0.38) | 9.02 (8.87–11.96, 0.75) | 1.48 | 482.8 | 1.2 % → 1.8 % |
| M | 3 | 10.37 (10.31–11.10, 0.03) | 10.81 (10.67–11.01, 0.18) | 1.04 | 461.0 | 2.2 % → 2.3 % |
| M | 4 | 10.48 (10.28–12.40, 0.40) | 11.24 (11.17–12.99, 0.21) | 1.07 | 463.3 | 2.2 % → 2.4 % |
| H | 3 | 11.17 (11.12–11.91, 0.11) | 10.79 (10.70–11.20, 0.16) | 0.97 | 8254.9 | 0.1 % → 0.1 % |
| H | 4 | 11.20 (11.16–12.66, 0.26) | 11.21 (11.15–11.54, 0.10) | 1.00 | 9525.5 | 0.1 % → 0.1 % |

Load average after: 1.01 1.94 4.22 1/146 8400

Detection is the level's detector (`LevelDetector::detect`), at most 5 runs per case; it is the same code for both.

## Raw times (µs)

- L, 3 channels, former: 9385 5348 5266 5291 5255 5250 5324 5342 5250 5319 5267 5323 5245 5307 5267
- L, 3 channels, generated: 8698 8275 8207 8299 8177 8260 8178 8406 8226 8248 8287 8753 8227 8159 8301
- L, 3 channels, detection: 485487 489992 480120 482450 477965
- L, 4 channels, former: 10663 5970 5893 5971 5990 6523 8510 6096 6133 6143 6088 5996 6027 6375 6097
- L, 4 channels, generated: 11959 9368 9025 8932 9678 10068 9203 8959 9738 9092 8909 8970 8876 8931 8871
- L, 4 channels, detection: 483984 482812 486225 456310 448121
- M, 3 channels, former: 11102 10352 10360 10316 10544 10348 10334 10355 10315 10386 10375 10609 10369 10365 10369
- M, 3 channels, generated: 10815 10773 11012 10829 10937 10822 10713 10789 10936 10974 10731 10950 10757 10665 10708
- M, 3 channels, detection: 468450 458062 454992 463273 460988
- M, 4 channels, former: 12401 10475 10394 10502 10463 10593 10817 10487 10417 11009 10283 10409 10430 11215 10398
- M, 4 channels, generated: 12988 12245 11439 11329 11245 11208 11288 11221 11542 11228 11234 11237 11189 11241 11167
- M, 4 channels, detection: 465270 463345 458320 464256 462346
- H, 3 channels, former: 11769 11115 11133 11226 11170 11395 11256 11139 11176 11142 11175 11910 11147 11160 11150
- H, 3 channels, generated: 11196 10757 10760 10939 10754 10703 10763 10785 10803 10790 10923 10911 10948 10794 10869
- H, 3 channels, detection: 8254928 8250648 8910435 9030524 8249722
- H, 4 channels, former: 12656 11202 11165 11202 11228 11204 11230 11180 11160 11210 11196 11190 12139 11460 12075
- H, 4 channels, generated: 11219 11269 11248 11288 11535 11184 11502 11218 11152 11194 11173 11163 11155 11205 11169
- H, 4 channels, detection: 8678816 9095266 11341656 9525499 10375904
```
