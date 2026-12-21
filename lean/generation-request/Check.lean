import RakkanRequest

/-!
# The request against the models and the crate

Run from this directory with `lake env lean Check.lean` (check.sh does), after `lake build` in
`lean/`, so that the models' environment and the crate are read on every run rather than at build
time. Fails unless:

1. the generated paths of the request are those of `lean/evident-kernels.sha256`;
2. `Evidentc.GenerationRequest.checkEnv`, on the environment of the four models as `lean/`
   builds them, accepts the request with the crate's file tree and `hand-written.txt` as the
   hand-written list;
3. the hand-written files derived from the tree (`handWrittenOf`) are those of `hand-written.txt`,
   and `checkEnv` accepts the request with that derived list too;
4. each generated file defines exactly the functions the request states it exports, in order;
5. the function names that the models declare as strings are those the request states.
-/

open Lean Elab Command Evidentc Evidentc.GenerationRequest RakkanRequest

/-- Whether two lists hold the same elements, each once. -/
def sameSet (a b : List String) : Bool :=
  a.Nodup && b.Nodup && a.all (· ∈ b) && b.all (· ∈ a)

#eval show CommandElabM Unit from do
  let env ← loadModels
  let tree ← crateTree crateRoot
  let recorded ← readList generatedList
  let hand ← readList handWrittenList
  let r := request
  let mut failed := false
  logInfo m!"models loaded: {env.header.moduleNames.size} modules; tree: {tree.length} files; \
    request: {(paths r).length} generated files, {(exports r).length} exports; \
    evident-kernels.sha256: {recorded.length}; hand-written.txt: {hand.length}"
  for (role, glue) in [(Role.api, false), (.api, true), (.testOnly, false), (.testOnly, true)] do
    let es := (exports r).filter fun e => e.role == role && e.source.isGlue == glue
    logInfo m!"role {repr role}, contract glue {glue}: {es.length} {es.map (·.name)}"
  -- 1
  unless sameSet (paths r) recorded do
    failed := true
    logError m!"generated paths differ from evident-kernels.sha256: request only \
      {(paths r).filter (· ∉ recorded)}, list only {recorded.filter (· ∉ paths r)}"
  -- 2
  let errs := checkEnv env tree { r with handWritten := hand }
  unless errs.isEmpty do
    failed := true
    logError m!"checkEnv with hand-written.txt: {repr errs}"
  -- 3
  let derived := handWrittenOf tree r
  unless sameSet derived hand do
    failed := true
    logError m!"derived hand-written files differ from hand-written.txt: derived only \
      {derived.filter (· ∉ hand)}, listed only {hand.filter (· ∉ derived)}"
  let errs := checkEnv env tree { r with handWritten := derived }
  unless errs.isEmpty do
    failed := true
    logError m!"checkEnv with the derived hand-written list: {repr errs}"
  -- 4
  for (path, stated, defined) in ← contentMismatches crateRoot r do
    failed := true
    logError m!"{path}: the request states {stated}, the file defines {defined}"
  -- 5
  for (n, stated, got) in fnNameMismatches env modelFnNames do
    failed := true
    logError m!"{n}: the request states {stated}, the model has {got}"
  if failed then throwError "the generation request does not agree with the models and the crate"
  logInfo m!"the generation request agrees with the models and the crate: {derived.length} \
    hand-written files derived, equal to hand-written.txt; {modelFnNames.length} model function \
    names equal"
