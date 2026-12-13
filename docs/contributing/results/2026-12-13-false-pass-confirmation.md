# Confirming the false-pass statement of `poc-levels-L` on new images: results (2026-12-13)

**On 600 synthetic images generated after the plan was fixed, level `L` with the key of `rakkan-poc` passed no hypothesis in any of the 9,600 unmarked trials: 0 of 600 images (C1 holds).** Every control passed: the marked `none` trials read their embedded ID on 600 of 600 images and no marked trial read another ID (PC1); with the marked and unmarked labels swapped, the event count found an event on 600 of 600 images (NC2); marks of another key were never read (NC1); and the two counters agreed on every count. By decision rule 5(a) of the [plan](2026-12-13-false-pass-confirmation-plan.md), the profile `poc-levels-L-syn@1` gets `c_FA` = pass for every ID of `A ∖ F` and `FW(A) ≤ U(600) ≈ 4.98 · 10⁻³`, measured at 95 % and **confirmatory**; hence `|E| = 2³² − 177,589`, `cap` in `[2³² − 177,589, 2³² − 177,589]` with the lower end measured and the upper end counted, and `b = 31`. The 600 periodic images of the stress set also gave no pass (C2, descriptive). Nothing in the library, the formats, the levels or the default output changes.

The plan was merged as commit `882a4a7` before any image of the study was generated; it is not edited. Departures from it are listed in "Departures".

## Runs

Profile `poc-levels-L-syn@1`, spec version `vids-0.1`; preregistered on 2026-12-13 (the plan's merge), with no tuning split. Built and run at commit `882a4a7527215c7c3c6c07a8f11e053b21dfd650`, whose generated code is `evident-kernels` pinned to takakazu commit `3aeb137c54cd5750ea2e9e3dfa6cc069ea0db27e` (`PROVENANCE.md`), with `cargo +1.97.1 build --release --locked -p rakkan-eval`. Binary SHA-256 `63d32e4073e0ab33c6013ae49e772b9281cb2ca45a927119a1562436bd656da1`, `Cargo.lock` SHA-256 `67846c4a218c0fc49cd50fa64c245a5d3330f56aed408caaa13aff010c3bbce6`. The five runs of the plan's section 9 ran one after another as one job holding a slot of the machine's shared lock for heavy jobs (a file-lock wrapper outside the repository), each run with a 4-hour time limit (`timeout 4h`) and an 8 GiB virtual-memory limit (`ulimit -v`, which bounds address space rather than resident memory); all finished within the limits, and none was rerun.

```sh
E=target/release/rakkan-eval   # O: an output folder outside the repository
$E --synthetic 600 --image-seed 5eeda1 --level L --p-value --threads 4 --out $O/syn
$E --synthetic 600 --image-seed 5eeda1 --level L --flips --p-value --threads 4 --out $O/syn-flips
$E --periodic 600 --image-seed 5eeda2 --level L --p-value --threads 4 --out $O/per
$E --periodic 600 --image-seed 5eeda2 --level L --flips --p-value --threads 4 --out $O/per-flips
$E --synthetic 100 --image-seed 5eeda3 --level L --embed-seed 2b --threads 4 --out $O/nc1
```

| Output | SHA-256 |
|---|---|
| `syn/trials.jsonl` | `ee45722c11ed9d6c41cc5d0011660b0f669744487f47c1dbf7e666a78395a631` |
| `syn-flips/trials.jsonl` | `e6b8cfc5c26f97367c84fb353b02e1b37af303c9fe207ecb95869035e98e5113` |
| `per/trials.jsonl` | `2ff7993fe8b86fc81a6cd269f85c5e9debf5632c107cc48b329c2c97e913a564` |
| `per-flips/trials.jsonl` | `8c05dd0dc65bc3e730996121e53dd3d9b09b250ed7bfcb6b3d0613ed154af46c` |
| `nc1/trials.jsonl` | `a5da8f04acb4ca4e6f9d496a11b4f3fca79fc623da6effda63041a5d49b63a7e` |
| `syn/images.jsonl`, `syn-flips/images.jsonl` (identical) | `4539dc8be98a1aeae6f63a9bf616de00fb661e6dd6608933f240ab81e79595c7` |
| `per/images.jsonl`, `per-flips/images.jsonl` (identical) | `d1afe8f1c9c9f6401d7327bd9a1ded6a97751d45e853728c77c099df5446d2c3` |
| `nc1/images.jsonl` | `729237497de736b1f07b1fd7a3271bc0f7226f783c923b0123b7a59cc2924929` |
| `syn/summary.md` | `a3c35bf2cfb79e6356afb0a60c888fb87111b3a5ec41a94021b1517facb3e637` |
| `syn-flips/summary.md` | `404e9654889f3189606767f248ac2fb5c5e41724a175ea32971d967b77877138` |
| `per/summary.md` | `3f9af4c463f55d34e844deee496497b0a427407141faaca9e50345ca8657938e` |
| `per-flips/summary.md` | `a1d746868763624a1464073b25d23d0bb6bb458e5eaa032cd26967cc49d5b231` |
| `nc1/summary.md` | `23192f2b6cf7217418b2c64587b26299e900e44111770e00c033497b7f77763a` |

The standard and flip runs of each set read the same images (their `images.jsonl` are byte-identical).

## Results

### Counts (second counter; the first counter agrees, see "Agreement")

| Run | Unmarked trials | Unmarked images | Images with an event | Marked `none` trials reading their ID | Marked trials reading another ID |
|---|---|---|---|---|---|
| `syn` | 9,000 | 600 | **0** | 600 of 600 | 0 |
| `syn-flips` | 600 | 600 | 0 | 600 of 600 | 0 |
| `per` | 9,000 | 600 | 0 | 564 of 600 | 0 |
| `per-flips` | 600 | 600 | 0 | 564 of 600 | 0 |
| `nc1` | 1,500 | 100 | 0 | 0 of 100 (no detection at all) | 0 |

An event is an unmarked trial with `passing` at least 1 or a non-empty `passing_hypotheses` (plan, section 4). The main set's 600 images had 9,600 unmarked trials together (`syn` and `syn-flips`), 15 distinct reads per image.

### Hypotheses

| Id | Prediction | Observed | Verdict |
|---|---|---|---|
| C1 | 0 images of 600 (main set) | 0 of 600 | holds |
| C2 | 0 images of 600 (stress set) | 0 of 600 | holds (descriptive) |
| C3 | at least 540 of 600 marked `none` trials of `syn` read their ID, none another ID | 600 of 600; 0 read another ID in any marked trial of `syn` | holds |
| C4 | 0 detections (wrong key) | 0 detections in 1,500 marked and 1,500 unmarked trials | holds |

### Controls

- **PC1** (the detector reads marks in this run): C3 holds.
- **NC2** (swapped labels): with every marked trial of `syn` counted as unmarked and the reverse (the labels are swapped in memory as the counter reads `trials.jsonl`; the file is not changed), the second counter found an event on 600 of 600 images (1,800 event trials). The event count of C1 sees passes.
- **NC1** (wrong key, a sanity check without power for C1): 0 detections. The run read with the profile's key, not with the embedding key.
- **Agreement** (plan, 7.2): the first counter is the `summary.md` that `rakkan-eval` writes. For each of the five runs it reports `0/n` false positives in every condition of its unmarked table and "No hypothesis passed on any unmarked trial"; for the marked trials its `none` rows give 600/600 (`syn`, `syn-flips`), 564/600 (`per`, `per-flips`) and 0/100 (`nc1`) detected with the right ID, and 0 wrong IDs. The second counter gives the same numbers. No difference.

### Independent baseline: the fair-coin expectation

The unmarked trials of `syn` had 574,552 decodable hypotheses (of at most 64 × 9,000) and those of `syn-flips` 38,197, 612,749 for the main set; at `t = 0` each passes a fair coin with probability `2⁻³²`, so the expected number of passing hypotheses is `612,749 · 2⁻³² ≈ 1.43 · 10⁻⁴` (`1.34 · 10⁻⁴` without the flip trials, which repeat the pixels of condition `none`). The stress set: 576,000 and 38,400, `≈ 1.43 · 10⁻⁴`. Observed: 0 in both. 22 unmarked trials of `syn` (3 of them at condition `none`) and, separately, 3 unmarked trials of `syn-flips` (the same pixels as those 3) had no decodable hypothesis and read `unknown`: 25 of the main set's 9,600. They count as trials without an event, as the plan's event definition implies.

### Descriptive

- **The stress set** gave no pass on 600 periodic images either; its zero-event bound is the same `U(600)`, for the periodic generator's population. As the plan says, no image of that set is an axis-aligned texture at the tile's period, so it does not show the worst case for the tile.
- **Reads on periodic images.** 36 of the 600 marked periodic images were not read at condition `none` (not detected, no wrong ID). This is outside the profile, which has no `MISS` criterion, and is recorded only as an observation.
- The head-match proxy and the p-value sections of each `summary.md` are not part of the plan and are not interpreted here.

## What this decides

By decision rule 5(a), for `poc-levels-L-syn@1` ([plan](2026-12-13-false-pass-confirmation-plan.md), section 2):

- `c_FA(x)` = pass for every `x` in `A ∖ F`, by one pooled statement at `ε_FA = U(600) = 1 − 0.05^(1/600) ≈ 4.98 · 10⁻³`, measured (95 %, one-sided) and **confirmatory**: the threshold, population and rule were fixed before the data.
- `FW(A) ≤ U(600)`, so every `S ⊆ A ∖ F` meets the open-mode set risk.
- With `F` from the exact counts (F-157), `E = A ∖ F`, `|E| = 2³² − 177,589`, and `cap` lies in `[2³² − 177,589, 2³² − 177,589]`: the lower end measured (95 %, confirmatory), the upper end counted. `b = 31`.

It says nothing about reading (no `MISS` or sub-chip `WI` criterion), real images (none were in `D'`), other keys, levels or transformations. `poc-levels-L@1` is unchanged: its evidence stays exploratory (rule 5(f)).

## Departures from the plan

- **`--threads 4`** was added to every command. It sets the number of worker threads; the default is the available parallelism, which is 4 on the machine used, so it changes nothing there. The counts do not depend on the order in which images are processed.
- **Output folder.** The runs wrote to a folder outside the repository instead of `runs/fpc/`, so that no raw output is committed (as for every report in this folder).
- **Resource limits as applied.** The plan's 8 GiB of memory was applied as an 8 GiB virtual-memory limit, which is stricter than a resident-memory limit; the plan's 4 cores are the machine's 4 cores and `--threads 4`.
- **Seen before the run** (disclosed in the plan): the plan's review generated and read images 0 and 1 of seeds `0x5eeda1` and `0x5eeda3`. They stay in the sets.

No other departure. No image was dropped, no threshold changed, and the counts were read only after all five runs had finished.

## Appendix: the second counter

Abridged from the script that was run: the run's version also printed the listed events (none) and the trial totals, and had an unused option for a shuffle seed. The counting rules are the same; this abridged version gives the same numbers on every run.

```python
# Second counter for the preregistered false-pass confirmation plan (section 6).
# Reads trials.jsonl alone. usage: python3 -I fpc_count.py RUN_DIR [--swap]
import json, sys

def passes(t):
    return (t.get("passing") or 0) >= 1 or bool(t.get("passing_hypotheses"))

def main():
    d = sys.argv[1]
    swap = "--swap" in sys.argv
    rows = [json.loads(l) for l in open(f"{d}/trials.jsonl") if l.strip()]
    if swap:  # NC2: marked trials counted as unmarked and the reverse
        for t in rows:
            t["amplitude"] = 1 if t.get("amplitude") is None else None
    unmarked = [t for t in rows if t.get("amplitude") is None]
    marked = [t for t in rows if t.get("amplitude") is not None]
    events = [t for t in unmarked if passes(t)]
    none_marked = [t for t in marked if t.get("condition") == "none"]
    emb = lambda t: t.get("embedded_id", t.get("id"))
    print(json.dumps({
        "unmarked_trials": len(unmarked),
        "unmarked_images": len({t["image"] for t in unmarked}),
        "event_images": len({t["image"] for t in events}),
        "event_trials": len(events),
        "marked_none_read_own": sum(1 for t in none_marked
                                    if t.get("decoded_id") is not None and t["decoded_id"] == emb(t)),
        "marked_read_other_id": sum(1 for t in marked
                                    if t.get("decoded_id") is not None and t["decoded_id"] != emb(t)),
        "marked_detections": sum(1 for t in marked if t.get("decoded_id") is not None),
    }, indent=1))

main()
```
