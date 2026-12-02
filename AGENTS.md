# Instructions for agents

- Write in English. Keep every document self-contained: do not link to, quote or mention private repositories, private issue numbers or internal discussions.
- Keep claims honest. Distinguish measured (with the data set, the command and the digests), tested (with the inputs), estimated under a model (say which), assumed and unknown. Do not present a finite test as a guarantee, and do not state a false-detection rate as a bound on real images.
- Do not weaken a requirement or a threshold to make a check pass. Report it as unmet.
- A measurement in `docs/contributing/results/` keeps the commands that reproduce it. Do not commit raw output (`runs/`) or downloaded images (`datasets/*/downloads/`, `datasets/*/png/`).
- The computations that come from Evident (`evident-kernels`, see `PROVENANCE.md`) are not re-implemented or vendored here. Change the pinned revision only together with `PROVENANCE.md`. When raising it, check that the tests pass, that the GPU embedding matches the CPU, and that `rakkan-eval --synthetic 100` gives byte-identical output at the old and the new commit (CI compares it with `crates/rakkan-eval/default-output.sha256`); if the output changes, report what changed before merging.
- Every file is AGPL-3.0-only unless `REUSE.toml` says otherwise. Do not add third-party material without its source and license next to it (`CONTRIBUTING.md`).
- The README example is run as a doctest of `rakkan-embed`. Keep it a real, complete program.
- Never put links to AI assistant sessions (for example `claude.ai/code/session_...` or a `Claude-Session:` trailer) in commit messages, pull requests, issues or files. They point to private conversations. Run `git config core.hooksPath .githooks` once per clone; the commit-msg hook strips such lines, and CI rejects pull requests that contain them.
