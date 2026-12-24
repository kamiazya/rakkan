import Evidentc
import Evidentc.Ir
import Evidentc.Ir.Loop
import Evidentc.Ir.RustLower
import Evidentc.Ir.WgslLower
import Evidentc.Target.Rust
import Evidentc.Target.Wgsl
import EvidentStd
import EvidentStd.Assurance

/-!
# What the Lean code here uses of Evidentc

One list of the names of takakazu's `evidentc` library and its std library (`Evidentc.*`,
`Evident.*`, `EvidentStd.*`) that the models, the kernels, the generators, `PayloadCrc` and the
axiom lists of this directory use. Upstream does not document them as a supported API, so
raising the pin can rename or remove any of them. This file is rakkan's own, not a copy, and no
generator reads it.

`lake build` checks the list: a name written with two backquotes must be a declaration, or the
build fails with ``Unknown constant `NAME` `` for each name that is gone. The imports above are
the library modules that the files here import; one that is gone fails first, by its path, and
hides the names until it is corrected. Only the existence of a name is checked. A change of its
type or meaning is left to the proofs, the generators and `check.sh`; a use that is missing
from the list is not detected.

The list holds:

* each library declaration that a source file here refers to, in a proof or a `#print axioms`
  line too;
* each one that Lean fills in for the source, in a statement or in a definition that is not a
  proof: the constructor behind `⟨…⟩`, an inferred type, an instance.

It leaves out what only a tactic or a compiled `match` brings in (equation lemmas, recursors,
unfolded definitions): the source does not ask for them. It also leaves out what Lean fills in
inside an `example` or a `#guard`, whose declarations Lean does not keep.

`EvidentStd.*` names are deprecated aliases of `Evident.*`. The copied files use them, so they
are listed as aliases, and the build fails here when upstream removes them.

When a file here starts or stops using a library name, or a new pin renames one, change the
list in the same pull request, and name an added internal in its description.

"Replaced by" names the upstream capability that would make a group unnecessary. None exists as
a supported API at the pinned commit; when upstream documents one, update the group.

* F1: the `u32` IR, its checked lowerings with their theorems, and the emitted function type
* F2: a file template that rejects a missing or unused placeholder
* F3: contract predicate to target type or condition, or a refusal with a reason
* F4: a generation request (names, module paths, visibility, vectors) that gives the file layout
* F5: a manifest whose claims the caller places
* F6: the fingerprint of the mapping (lowering and printing), computed upstream
* F7: the axiom check and the memory bound as versioned entry points
* F8: a small import for generators, instead of all of `Evidentc` (the imports above)

The design note is the first comment of <https://github.com/kamiazya/rakkan/issues/89>.

## Scripts

Not Lean names; `check.sh` runs both from the pinned package on every run, and fails without
them. Replaced by: F7.

* `scripts/lean-mem.py`: the memory bound of every Lean and Lake process (`check.sh`,
  `generate-crate.sh`)
* `scripts/check-axioms.py`: the axioms that each theorem may depend on (`check.sh`)
-/

namespace EvidentcApi

/-! ## Compiler core

The IR in which the models state their programs, its checked lowerings to Rust and WGSL ASTs,
and the semantics and theorems that the proofs use.
Replaced by: F1. IntegerPrng has its own IR and builds the target ASTs directly, so the names
under "IntegerPrng" go away only when that model lowers through the shared IR. -/

def compilerCore : List Lean.Name := [
  -- IR: programs, statements and expressions.
  ``Evidentc.Ir.CmpOp.eq, ``Evidentc.Ir.CmpOp.lt, ``Evidentc.Ir.Expr, ``Evidentc.Ir.Expr.add,
  ``Evidentc.Ir.Expr.and, ``Evidentc.Ir.Expr.div, ``Evidentc.Ir.Expr.lit, ``Evidentc.Ir.Expr.mul,
  ``Evidentc.Ir.Expr.not, ``Evidentc.Ir.Expr.or, ``Evidentc.Ir.Expr.rem, ``Evidentc.Ir.Expr.select,
  ``Evidentc.Ir.Expr.shl, ``Evidentc.Ir.Expr.shlBy, ``Evidentc.Ir.Expr.shr,
  ``Evidentc.Ir.Expr.shrBy, ``Evidentc.Ir.Expr.sub, ``Evidentc.Ir.Expr.var, ``Evidentc.Ir.Expr.xor,
  ``Evidentc.Ir.Program, ``Evidentc.Ir.Program.body, ``Evidentc.Ir.Program.mk,
  ``Evidentc.Ir.Program.params, ``Evidentc.Ir.Program.result, ``Evidentc.Ir.Stmt,
  ``Evidentc.Ir.Stmt.assign, ``Evidentc.Ir.Stmt.decl, ``Evidentc.Ir.Stmt.loop,
  -- IR: evaluation and the theorems about it.
  ``Evidentc.Ir.Env, ``Evidentc.Ir.Env.lookup, ``Evidentc.Ir.Env.set,
  ``Evidentc.Ir.Expr.below32_eval, ``Evidentc.Ir.Expr.eval, ``Evidentc.Ir.Expr.nonZero_eval,
  ``Evidentc.Ir.Program.checked, ``Evidentc.Ir.Program.eval, ``Evidentc.Ir.Stmt.exec,
  ``Evidentc.Ir.Stmt.exec_loop, ``Evidentc.Ir.Stmt.exec_loop_unroll, ``Evidentc.Ir.execStmts,
  ``Evidentc.Ir.execStmts_append, ``Evidentc.Ir.execStmts_loop_unroll, ``Evidentc.Ir.loopIter,
  ``Evidentc.Ir.paramEnv, ``Evidentc.forRange, ``Evidentc.forRange_succ,
  -- IR: unrolling of loops (`ChipWord`).
  ``Evidentc.Ir.assignsOnly, ``Evidentc.Ir.notReads, ``Evidentc.Ir.unroll_of_not_reads,
  -- Checked lowerings and their theorems.
  ``Evidentc.Ir.Program.toRust, ``Evidentc.Ir.Program.toRust?, ``Evidentc.Ir.Program.toRust?_eval,
  ``Evidentc.Ir.Program.toRust?_ok_iff, ``Evidentc.Ir.Program.toRust_eval,
  ``Evidentc.Ir.Program.toWgsl, ``Evidentc.Ir.Program.toWgsl?, ``Evidentc.Ir.Program.toWgsl?_eval,
  ``Evidentc.Ir.Program.toWgsl?_noConstArith, ``Evidentc.Ir.Program.toWgsl?_ok_iff,
  ``Evidentc.Ir.Program.toWgsl_eval, ``Evidentc.Ir.Program.toWgsl_noConstArith,
  ``Evidentc.Target.validName,
  -- The emitted functions of `u32` programs.
  ``Evidentc.Rust.U32FnDef, ``Evidentc.Rust.U32FnDef.eval, ``Evidentc.Wgsl.U32FnDef,
  ``Evidentc.Wgsl.U32FnDef.eval, ``Evidentc.Wgsl.U32FnDef.noConstArith,
  -- IntegerPrng: Rust AST and its semantics (`IntegerPrng/RustLower.lean`).
  ``Evidentc.Rust.BinOp, ``Evidentc.Rust.BinOp.apply, ``Evidentc.Rust.BinOp.shl,
  ``Evidentc.Rust.BinOp.shr, ``Evidentc.Rust.BinOp.xor, ``Evidentc.Rust.Env,
  ``Evidentc.Rust.Env.lookup, ``Evidentc.Rust.Env.set, ``Evidentc.Rust.Expr.bin,
  ``Evidentc.Rust.Expr.eval, ``Evidentc.Rust.Expr.lit, ``Evidentc.Rust.Expr.var,
  ``Evidentc.Rust.FnDef, ``Evidentc.Rust.FnDef.body, ``Evidentc.Rust.FnDef.eval,
  ``Evidentc.Rust.FnDef.mk, ``Evidentc.Rust.FnDef.name, ``Evidentc.Rust.FnDef.param,
  ``Evidentc.Rust.FnDef.paramTy, ``Evidentc.Rust.FnDef.result, ``Evidentc.Rust.FnDef.retTy,
  ``Evidentc.Rust.Stmt, ``Evidentc.Rust.Stmt.exec, ``Evidentc.Rust.Stmt.letMut,
  ``Evidentc.Rust.Stmt.opAssign, ``Evidentc.Rust.Ty, ``Evidentc.Rust.Ty.u32,
  ``Evidentc.Rust.execStmts,
  -- IntegerPrng: WGSL AST and its semantics (`IntegerPrng/WgslLower.lean`).
  ``Evidentc.Wgsl.BinOp, ``Evidentc.Wgsl.BinOp.apply, ``Evidentc.Wgsl.BinOp.canOverflow,
  ``Evidentc.Wgsl.BinOp.shl, ``Evidentc.Wgsl.BinOp.shr, ``Evidentc.Wgsl.BinOp.xor,
  ``Evidentc.Wgsl.Env, ``Evidentc.Wgsl.Env.lookup, ``Evidentc.Wgsl.Env.set,
  ``Evidentc.Wgsl.Expr.bin, ``Evidentc.Wgsl.Expr.eval, ``Evidentc.Wgsl.Expr.lit,
  ``Evidentc.Wgsl.Expr.var, ``Evidentc.Wgsl.FnDef, ``Evidentc.Wgsl.FnDef.body,
  ``Evidentc.Wgsl.FnDef.eval, ``Evidentc.Wgsl.FnDef.mk, ``Evidentc.Wgsl.FnDef.name,
  ``Evidentc.Wgsl.FnDef.param, ``Evidentc.Wgsl.FnDef.paramTy, ``Evidentc.Wgsl.FnDef.result,
  ``Evidentc.Wgsl.FnDef.retTy, ``Evidentc.Wgsl.Stmt, ``Evidentc.Wgsl.Stmt.assign,
  ``Evidentc.Wgsl.Stmt.exec, ``Evidentc.Wgsl.Stmt.varDecl, ``Evidentc.Wgsl.Ty,
  ``Evidentc.Wgsl.Ty.u32, ``Evidentc.Wgsl.execStmts]

/-! ## Templates

The file header and doc comment around a printed function. The generators also fill some
templates with `String.replace`, which is not Evidentc's. Replaced by: F2. -/

def templates : List Lean.Name := [
  ``Evidentc.Template.fill]

/-! ## Contract types

The contract of `IntegerPrng/Contract.lean`, and the Rust type and WESL text of its predicates.
Replaced by: F3. -/

def contractTypes : List Lean.Name := [
  -- Deprecated aliases.
  ``EvidentStd.Contract, ``EvidentStd.Contract.Sound, ``EvidentStd.Contract.ensures,
  ``EvidentStd.Contract.requires, ``EvidentStd.StatePred.all,
  -- Current names.
  ``Evident.Verification.Contract.mk, ``Evident.Verification.StatePred,
  ``Evident.Verification.StatePred.nonzero,
  -- Predicate to target type or text.
  ``Evidentc.ContractTarget.rustType, ``Evidentc.ContractTarget.weslText]

/-! ## Generation settings

No library name: Evidentc has no settings object. The function names are in the kernel files
and in `IntegerPrng/RustLower.lean` and `IntegerPrng/WgslLower.lean`; the module paths, the WESL
visibility, the spliced test modules
and the oracle's seed and count are in `regenerate.sh`; the other vector inputs are in
`Generate/`. Replaced by: F4. -/

/-! ## Manifest

The claims of the four manifests with their target and layer, the layer fingerprints, the cost
member and the JSON text; for IntegerPrng also the conclusion derived from its claims, and the
theorems about that derivation whose axioms `Axioms/IntegerPrng.lean` reports.
Replaced by: F5. -/

def manifest : List Lean.Name := [
  -- Claims and their status.
  ``Evident.Verification.Assurance.Status.assumed, ``Evident.Verification.Assurance.Status.proven,
  ``Evident.Verification.Assurance.Status.tested, ``Evident.Verification.Assurance.Status.unknown,
  ``Evidentc.BuildProfileClaim, ``Evidentc.Claim, ``Evidentc.Claim.id, ``Evidentc.Claim.mk,
  ``Evidentc.Claim.toStd, ``Evidentc.instBEqString,
  -- Target and layer of each claim.
  ``Evidentc.Report.Layer, ``Evidentc.Report.Layer.execution, ``Evidentc.Report.Layer.lowering,
  ``Evidentc.Report.Layer.model, ``Evidentc.Report.Layer.printing, ``Evidentc.Report.Target,
  ``Evidentc.Report.Target.rust, ``Evidentc.Report.Target.shared, ``Evidentc.Report.Target.wesl,
  ``Evidentc.Report.allPlaced, ``Evidentc.Report.placedClaimsJson,
  -- Layers and fingerprints (`Generate/IntegerPrng.lean`).
  ``Evidentc.Layer, ``Evidentc.Layer.mk, ``Evidentc.fingerprints, ``Evidentc.layersJson,
  ``Evidentc.printFingerprints, ``Evidentc.printLayerText,
  -- Cost and JSON.
  ``Evidentc.Cost.FnCost, ``Evidentc.Cost.manifestMember, ``Evidentc.Cost.ofRust,
  ``Evidentc.Cost.ofRustU32, ``Evidentc.Cost.ofWgsl, ``Evidentc.Cost.ofWgslU32,
  ``Evidentc.Json.objectLines, ``Evidentc.Json.str,
  -- The derived conclusion of `Generate/IntegerPrng.lean`: deprecated aliases.
  ``EvidentStd.Assurance.Claim, ``EvidentStd.Assurance.Claim.assumptions,
  ``EvidentStd.Assurance.Claim.premises, ``EvidentStd.Assurance.Claim.status,
  ``EvidentStd.Assurance.Conclusion, ``EvidentStd.Assurance.Conclusion.deriveFrom,
  ``EvidentStd.Assurance.Conclusion.ofClaim, ``EvidentStd.Assurance.Conclusion.supports,
  ``EvidentStd.Assurance.Status, ``EvidentStd.Assurance.Status.assumed,
  ``EvidentStd.Assurance.Status.proven, ``EvidentStd.Assurance.Status.tested,
  ``EvidentStd.Assurance.SupportRequirement, ``EvidentStd.Assurance.checkSupports,
  ``EvidentStd.Assurance.deriveFrom,
  -- The same conclusion: current names, which the aliases above lead to.
  ``Evident.Verification.Assurance.Claim, ``Evident.Verification.Assurance.Claim.support,
  ``Evident.Verification.Assurance.Conclusion,
  ``Evident.Verification.Assurance.Conclusion.addSupports,
  ``Evident.Verification.Assurance.Support, ``Evident.Verification.Assurance.Support.assumptions,
  ``Evident.Verification.Assurance.Support.status,
  ``Evident.Verification.Assurance.SupportRequirement.mk,
  -- `Axioms/IntegerPrng.lean`: deprecated aliases.
  ``EvidentStd.Assurance.Extended.addSupports,
  ``EvidentStd.Assurance.SupportRequirement.Meets.mono,
  ``EvidentStd.Assurance.SupportRequirement.Satisfied.mono,
  ``EvidentStd.Assurance.SupportRequirement.holds_iff,
  ``EvidentStd.Assurance.checkSupports_addSupports_refuted,
  ``EvidentStd.Assurance.checkSupports_eq_nil_iff, ``EvidentStd.Assurance.checkSupports_mono,
  ``EvidentStd.Assurance.combine_mem_deriveSupports, ``EvidentStd.Assurance.deriveSupports_le,
  ``EvidentStd.Assurance.deriveSupports_mono,
  ``EvidentStd.Assurance.deriveSupports_no_silent_weakening,
  ``EvidentStd.Assurance.deriveSupports_ofClaim, ``EvidentStd.Assurance.deriveSupports_refuted,
  ``EvidentStd.Assurance.mem_addSupports, ``EvidentStd.Assurance.mem_checkSupports,
  ``EvidentStd.Assurance.not_satisfied_of_refuted]

/-! ## Printing

What prints a target AST, and what `mappingText` in `Generate/IntegerPrng.lean` reads to
fingerprint the printer: its templates, the operators, methods and types with their tokens, and
the `Repr` instances, whose text contains full constructor names. A change to any of these can
change the mapping fingerprint while the 15 generated files stay the same.
Replaced by: F1 (`print` of an emitted function), F6 (the rest of what `mappingText` reads).
Neither replaces `Rust.Stmt.print` (the text of an operation) or `instReprContract` (the text of
the contract layer). -/

def printing : List Lean.Name := [
  -- The printed functions of the generated files.
  ``Evidentc.Rust.FnDef.print, ``Evidentc.Rust.U32FnDef.print, ``Evidentc.Wgsl.FnDef.print,
  ``Evidentc.Wgsl.U32FnDef.print,
  -- One statement, in the text of an operation (`Generate/IntegerPrng.lean`).
  ``Evidentc.Rust.Stmt.print,
  -- Rust, in `mappingText`.
  ``Evidentc.Rust.BinOp.token, ``Evidentc.Rust.Method, ``Evidentc.Rust.Method.token,
  ``Evidentc.Rust.Ty.token, ``Evidentc.Rust.allBinOps, ``Evidentc.Rust.allMethods,
  ``Evidentc.Rust.allTys, ``Evidentc.Rust.asF32Template, ``Evidentc.Rust.assignTemplate,
  ``Evidentc.Rust.binTemplate, ``Evidentc.Rust.f32LitTemplate, ``Evidentc.Rust.fnTemplate,
  ``Evidentc.Rust.instReprBinOp, ``Evidentc.Rust.instReprFnDef, ``Evidentc.Rust.instReprMethod,
  ``Evidentc.Rust.instReprTy, ``Evidentc.Rust.letMutTemplate, ``Evidentc.Rust.methodTemplate,
  ``Evidentc.Rust.opAssignTemplate, ``Evidentc.Rust.paramSeparator, ``Evidentc.Rust.paramTemplate,
  ``Evidentc.Rust.parenTemplate, ``Evidentc.Rust.stmtLineTemplate, ``Evidentc.Rust.u32FnTemplate,
  -- WGSL, in `mappingText`.
  ``Evidentc.Wgsl.BinOp.token, ``Evidentc.Wgsl.Ty.literalSuffix, ``Evidentc.Wgsl.Ty.token,
  ``Evidentc.Wgsl.allBinOps, ``Evidentc.Wgsl.allTys, ``Evidentc.Wgsl.assignTemplate,
  ``Evidentc.Wgsl.binTemplate, ``Evidentc.Wgsl.f32LitTemplate, ``Evidentc.Wgsl.f32OfTemplate,
  ``Evidentc.Wgsl.fnTemplate, ``Evidentc.Wgsl.instReprBinOp, ``Evidentc.Wgsl.instReprFnDef,
  ``Evidentc.Wgsl.instReprTy, ``Evidentc.Wgsl.litTemplate, ``Evidentc.Wgsl.paramSeparator,
  ``Evidentc.Wgsl.paramTemplate, ``Evidentc.Wgsl.parenTemplate, ``Evidentc.Wgsl.returnTemplate,
  ``Evidentc.Wgsl.stmtLineTemplate, ``Evidentc.Wgsl.u32FnTemplate, ``Evidentc.Wgsl.varDeclTemplate,
  -- Contracts, in the contract layer and `mappingText`.
  ``Evident.Verification.instReprContract, ``Evident.Verification.instReprStatePred]

end EvidentcApi
