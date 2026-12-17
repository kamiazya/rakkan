#!/usr/bin/env python3
"""Check that the proven claims of a manifest state trust in the Lean compiler exactly where
their theorems depend on it.

Input 1, the output of `lake env lean Axioms/<Model>.lean`: one report per `#print axioms`,

    'NAME' depends on axioms: [AXIOM, AXIOM, ...]
    'NAME' does not depend on any axioms

where a line that starts with white space continues the report before it (Lean breaks long
reports). Every other non-empty line, and a theorem reported twice, rejects the output. The
axiom `NAME._native.TACTIC.ax_N` (from Lean 4.36, added by native_decide and bv_decide) counts
as Lean.ofReduceBool, as takakazu's scripts/check-axioms.py counts it.

Input 2, the manifest JSON that `lake exe gen-<model> manifest` prints: its list `claims`,
each with `claim`, `status` and `evidence`. For a claim of status `proven`, the evidence must be
a list `THEOREM (NOTE), THEOREM, ...` separated by ", ", where THEOREM is a Lean name with a
namespace (at least two components) and the note in parentheses is optional and contains no
parentheses. The note states that the theorem depends on Lean.ofReduceBool by one of its
"; "-separated parts being exactly `trusts the Lean.ofReduceBool axiom`; any other part that
mentions Lean.ofReduceBool is rejected, so that no other wording is read either way.

The check fails a proven claim when its evidence does not have this form, when a theorem in it
has no report, or when its note states Lean.ofReduceBool and the theorem does not depend on it,
or the other way round. It also fails when the manifest has no proven claim.

Usage: claim_axioms.py join AXIOMS_OUTPUT
         print the reports one per line, continuation lines joined with one space
       claim_axioms.py check AXIOMS_JOINED MANIFEST_JSON
         exit code 0 when every proven claim passes, 1 otherwise
       claim_axioms.py controls AXIOMS_JOINED MANIFEST_JSON
         negative controls: for each theorem of a proven claim, a copy of the manifest with its
         note's statement flipped, and one with the theorem renamed to one without a report;
         exit code 0 when `check` rejects every copy and accepts the manifest itself
"""
import copy
import json
import re
import sys

REDUCE_BOOL = "Lean.ofReduceBool"
STATEMENT = "trusts the Lean.ofReduceBool axiom"
REPORT = re.compile(r"'([^']+)' (?:depends on axioms: \[(.*)\]|does not depend on any axioms)")
IDENT = r"[^\W\d][\w'!?\u2080-\u209c]*"
ITEM = re.compile(rf"({IDENT}(?:\.{IDENT})+)(?: \(([^()]*)\))?")


class Rejected(Exception):
    pass


def reports(text):
    """The report lines of `text`, continuation lines joined; theorem -> set of axioms."""
    lines = []
    for line in text.splitlines():
        if not line.strip():
            continue
        if line[0].isspace():
            if not lines:
                raise Rejected(f"continuation line before any report: {line!r}")
            lines[-1] += " " + line.strip()
        else:
            lines.append(line.rstrip())
    axioms = {}
    for line in lines:
        m = REPORT.fullmatch(line)
        if m is None:
            raise Rejected(f"not an axiom report: {line!r}")
        name = m.group(1)
        if name in axioms:
            raise Rejected(f"reported twice: {name}")
        native = re.compile(re.escape(name) + r"\._native\.[A-Za-z_][A-Za-z0-9_]*\.ax(?:_[0-9]+)+")
        axioms[name] = {REDUCE_BOOL if native.fullmatch(a) else a
                        for a in (s.strip() for s in (m.group(2) or "").split(",")) if a}
    return lines, axioms


def evidence_items(text):
    """[(theorem, whether its note states Lean.ofReduceBool)] of an evidence text."""
    items, pos = [], 0
    while True:
        m = ITEM.match(text, pos)
        if m is None:
            raise Rejected(f"no theorem name with a namespace at column {pos + 1}")
        parts = [] if m.group(2) is None else m.group(2).split("; ")
        bad = [p for p in parts if REDUCE_BOOL in p and p != STATEMENT]
        if bad:
            raise Rejected(f"the note of {m.group(1)} mentions {REDUCE_BOOL} as {bad[0]!r}")
        items.append((m.group(1), STATEMENT in parts))
        pos = m.end()
        if pos == len(text):
            return items
        if not text.startswith(", ", pos):
            raise Rejected(f"expected ', ' or the end at column {pos + 1}")
        pos += 2


def failures(axioms, manifest):
    proven = [c for c in manifest["claims"] if c["status"] == "proven"]
    out = [] if proven else ["the manifest has no proven claim"]
    for c in proven:
        try:
            items = evidence_items(c["evidence"])
        except Rejected as e:
            out.append(f"{c['claim']}: evidence not of the form THEOREM (NOTE), ...: {e}")
            continue
        for theorem, stated in items:
            if theorem not in axioms:
                out.append(f"{c['claim']}: no axiom report for {theorem}")
            elif stated and REDUCE_BOOL not in axioms[theorem]:
                out.append(f"{c['claim']}: the note of {theorem} states {REDUCE_BOOL}, "
                           "on which it does not depend")
            elif not stated and REDUCE_BOOL in axioms[theorem]:
                out.append(f"{c['claim']}: {theorem} depends on {REDUCE_BOOL}, "
                           "which its note does not state")
    return out, len(proven)


def mutants(manifest):
    """(description, manifest) with one theorem's statement flipped or its name changed."""
    for i, c in enumerate(manifest["claims"]):
        if c["status"] != "proven":
            continue
        for theorem, stated in evidence_items(c["evidence"]):
            # The item as written, and the same item with the statement flipped.
            m = re.search(r"(?<![\w.])" + re.escape(theorem) + r"(?: \([^()]*\))?(?=, |$)",
                          c["evidence"])
            written = m.group(0)
            if stated:
                parts = [p for p in written[len(theorem) + 2:-1].split("; ") if p != STATEMENT]
                flipped = theorem + (f" ({'; '.join(parts)})" if parts else "")
            elif written == theorem:
                flipped = f"{theorem} ({STATEMENT})"
            else:
                flipped = f"{written[:-1]}; {STATEMENT})"
            for what, item in (("statement flipped", flipped),
                               ("renamed", theorem + "_absent" + written[len(theorem):])):
                mutant = copy.deepcopy(manifest)
                e = c["evidence"]
                mutant["claims"][i]["evidence"] = e[:m.start()] + item + e[m.end():]
                yield f"{c['claim']}: {theorem} {what}", mutant


def main(argv):
    if len(argv) == 3 and argv[1] == "join":
        with open(argv[2], encoding="utf-8") as f:
            lines, _ = reports(f.read())
        print("\n".join(lines))
        return 0
    if len(argv) == 4 and argv[1] in ("check", "controls"):
        with open(argv[2], encoding="utf-8") as f:
            _, axioms = reports(f.read())
        with open(argv[3], encoding="utf-8") as f:
            manifest = json.load(f)
        if argv[1] == "check":
            out, n = failures(axioms, manifest)
            for msg in out:
                print(f"FAIL: {msg}")
            print(f"proven claims checked against their axioms: {n}, failures: {len(out)}")
            return 1 if out else 0
        if failures(axioms, manifest)[0]:
            print("FAIL: the manifest itself does not pass")
            return 1
        missed = total = 0
        for what, mutant in mutants(manifest):
            total += 1
            if not failures(axioms, mutant)[0]:
                missed += 1
                print(f"FAIL: not rejected: {what}")
        print(f"negative controls: {total}, not rejected: {missed}")
        return 1 if missed or not total else 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Rejected as e:
        print(f"FAIL: rejected: {e}", file=sys.stderr)
        sys.exit(1)
