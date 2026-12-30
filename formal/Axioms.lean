import Lean.Elab.Command
import Lean.Util.CollectAxioms
import Main

/-!
Run by `check.sh`. Prints the axioms of the theorems that `README.md` names, and fails if any
declaration of this project, named here or not, rests on an axiom other than Lean's three
standard ones. `sorry` and `native_decide` add an axiom, so they fail here too.
-/

open RakkanFormal

#print axioms rem_isRem
#print axioms IsRem.unique
#print axioms crc16_check
#print axioms crc_isRem
#print axioms parity_isRem
#print axioms idOf_packet
#print axioms packet_xor
#print axioms distances_eq_weights
#print axioms minDist_iff
#print axioms mem_candidates
#print axioms decode_eq_some
#print axioms decode_eq_none
#print axioms within_unique
#print axioms decode_corrects
#print axioms decode_never_another
#print axioms decode_rejects
#print axioms plain_minDist
#print axioms plain_attains
#print axioms parity_minDist
#print axioms parity_attains
#print axioms plain_decode
#print axioms parity_decode
#print axioms chips_getLsbD
#print axioms chips_xor
#print axioms chips_eq_rows
#print axioms twin_marks
#print axioms Count.unique
#print axioms all_words
#print axioms passes_iff_decode
#print axioms every_key_passes
#print axioms uniform_passes
#print axioms uniform_passes_any
#print axioms seed_passes_iff
#print axioms plain_seeds
#print axioms parity_seeds
#print axioms parity_seeds_high
#print axioms parity_seeds_low
#print axioms usable_seeds
#print axioms parity_usable_seeds
#print axioms parity_usable_seeds_any
#print axioms parity_worst_content

open Lean Elab Command in
run_cmd do
  let env ← getEnv
  let mut declarations := 0
  let mut theorems := 0
  for (name, info) in env.constants.map₁.toList do
    let some i := env.getModuleIdxFor? name | continue
    let module := env.header.moduleNames[i.toNat]!
    unless module == `Main || (`RakkanFormal).isPrefixOf module do continue
    declarations := declarations + 1
    if info matches .thmInfo _ then theorems := theorems + 1
    for ax in ← liftCoreM (collectAxioms name) do
      unless [``propext, ``Classical.choice, ``Quot.sound].contains ax do
        throwError "{name} depends on the axiom {ax}"
  if theorems == 0 then throwError "found no theorems"
  logInfo m!"{declarations} declarations ({theorems} theorems, generated ones included): \
    only the three standard axioms"
