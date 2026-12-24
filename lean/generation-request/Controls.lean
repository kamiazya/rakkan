import RakkanRequest

/-!
# Negative controls

Each control changes one thing in the request of `RakkanRequest.lean`, in the crate's file tree,
in `hand-written.txt` or in the table of model function names (in memory; no file is changed),
and states the exact list of violations `checkEnv` must return on the models' environment, which
generated files the content check of `Check.lean` must report, and which model function names
its name check must report. Run from this directory with `lake env lean Controls.lean`, after
`lake build` in `lean/`; it fails unless every control gives exactly its expected result and the
unchanged request gives none.

C3 and C10 to C13 are accepted by `checkEnv` by design, and are kept to show its limits: a
test-only enforcer of a test-only item is allowed; the module reads no file content (a renamed
export is caught only by the content check here); it has no relation for one generated item
calling another (`xorshift32_next` calls `xorshift32_step`); any user definition is exportable,
whether or not the generator lowers it; it does not read names from the models.
-/

open Lean Elab Command Evidentc Evidentc.GenerationRequest RakkanRequest

/-- The request with the generated file at `path` changed by `g`. -/
def withFile (path : String) (g : File → File) : GenerationRequest :=
  { request with generated := request.generated.map fun f => if f.path == path then g f else f }

/-- The request without the generated file at `path`. -/
def withoutFile (path : String) : GenerationRequest :=
  { request with generated := request.generated.filter (·.path != path) }

/-- The request with the export `name` of the file at `path` changed by `g`. -/
def withExport (path name : String) (g : Export → Export) : GenerationRequest :=
  withFile path fun f => { f with exports := f.exports.map fun e => if e.name == name then g e else e }

def xorRs := "src/random/xorshift32.rs"
def xorWesl := "src/shaders/random/xorshift32.wesl"
def hostRs := "src/random/xorshift32/host.rs"
def tileRs := "src/image/tile_pattern.rs"

/-- One control: what it changes, and what each check must report. -/
structure Control where
  name : String
  request : GenerationRequest := request
  tree : List String → List String := id
  hand : List String → List String := id
  fnNames : List (Lean.Name × String) := modelFnNames
  errors : List Error := []
  content : List String := []
  names : List Lean.Name := []

def controls : List Control := [
  { name := "C0 the request unchanged" },
  { name := "C1 a hand-written file also generated",
    request := { request with generated := request.generated ++ [{ path := "src/lib.rs" }] },
    errors := [.bothOwners "src/lib.rs"] },
  { name := "C2 the contract glue gpu_seed_buffer dropped", request := withoutFile hostRs,
    errors := [.unowned hostRs, .missingEnforcer xorWesl "xorshift32_step" "gpu_seed_buffer"] },
  { name := "C3 gpu_seed_buffer test-only (it enforces the test-only WESL step: accepted)",
    request := withExport hostRs "gpu_seed_buffer" ({ · with role := .testOnly }) },
  { name := "C3' xorshift32_next test-only (it enforces the api Rust step)",
    request := withExport xorRs "xorshift32_next" ({ · with role := .testOnly }),
    errors := [.testOnlyEnforcer xorRs "xorshift32_step" "xorshift32_next"] },
  { name := "C4 a misspelt lowered declaration",
    request := withExport xorRs "xorshift32_step" ({ · with source := .decl `IntegerPrng.xorshift23 }),
    errors := [.notExportable `IntegerPrng.xorshift23] },
  { name := "C5 a theorem named as the contract of contract glue",
    request := withExport xorRs "xorshift32_next"
      ({ · with source := .contractGlue `IntegerPrng.stepContract_sound }),
    errors := [.notExportable `IntegerPrng.stepContract_sound] },
  { name := "C6 a file of the tree that no owner claims", tree := (· ++ ["src/random/extra.rs"]),
    errors := [.unowned "src/random/extra.rs"] },
  { name := "C7 a generated file missing from the tree",
    tree := (·.erase "src/image/tile_pattern/vectors_pixel.txt"),
    errors := [.missingFile "src/image/tile_pattern/vectors_pixel.txt"] },
  { name := "C8 hand-written.txt also lists a generated file", hand := (· ++ [xorRs]),
    errors := [.bothOwners xorRs] },
  { name := "C9 one file exports a name twice",
    request := withFile tileRs fun f => { f with exports := f.exports ++
      [{ name := "tile_pattern_masked_pixel", source := .decl `TilePattern.programPixel }] },
    errors := [.duplicateName tileRs "tile_pattern_masked_pixel",
      .duplicateName tileRs "tile_pattern_masked_pixel"],
    content := [tileRs] },
  { name := "C10 an export renamed (accepted by checkEnv; the content check rejects it)",
    request := withExport tileRs "tile_pattern_word" ({ · with name := "tile_pattern_wrd" }),
    content := [tileRs] },
  { name := "C11 xorshift32_step dropped while xorshift32_next, which calls it, stays \
      (accepted by checkEnv; the content check rejects it)",
    request := withFile xorRs fun f =>
      { f with exports := f.exports.filter (·.name != "xorshift32_step") },
    content := [xorRs] },
  { name := "C12 a definition the generator does not lower, IntegerPrng.step, as the source \
      (accepted by every check)",
    request := withExport xorRs "xorshift32_step" ({ · with source := .decl `IntegerPrng.step }) },
  { name := "C13 a model function name stated wrongly (accepted by checkEnv; the name check \
      rejects it)",
    fnNames := modelFnNames.map fun (n, s) =>
      if n == `Crc16.crcFnName then (n, "crc16_magic_id") else (n, s),
    names := [`Crc16.crcFnName] },
  { name := "C14 a matcher as the source",
    request := withExport xorRs "xorshift32_step"
      ({ · with source := .decl `IntegerPrng.Op.eval.match_1 }),
    errors := [.notExportable `IntegerPrng.Op.eval.match_1] },
  { name := "C15 an auxiliary recursor as the source",
    request := withExport xorRs "xorshift32_step"
      ({ · with source := .decl `IntegerPrng.Op.casesOn }),
    errors := [.notExportable `IntegerPrng.Op.casesOn] }]

/-- Definitions of the models' environment that only the matcher and auxiliary-recursor tests of
`exportable` reject (C14, C15): each must be in the environment as a definition. -/
def generatedDefinitions : List Lean.Name := [`IntegerPrng.Op.eval.match_1, `IntegerPrng.Op.casesOn]

#eval show CommandElabM Unit from do
  let env ← loadModels
  let tree ← crateTree crateRoot
  let hand ← readList handWrittenList
  let mut failures := 0
  for n in generatedDefinitions do
    unless env.find? n matches some (.defnInfo _) do
      failures := failures + 1
      logError m!"{n} is not a definition of the models' environment"
  for c in controls do
    let errs := checkEnv env (c.tree tree) { c.request with handWritten := c.hand hand }
    let content := (← contentMismatches crateRoot c.request).map (·.1)
    let names := (fnNameMismatches env c.fnNames).map (·.1)
    if errs == c.errors && content == c.content && names == c.names then
      logInfo m!"{c.name}: {repr errs}; content {content}; names {names}"
    else
      failures := failures + 1
      logError m!"{c.name}: expected {repr c.errors}, content {c.content}, names {c.names}; \
        got {repr errs}, content {content}, names {names}"
  if failures > 0 then throwError "{failures} control(s) gave another result"
  logInfo m!"{controls.length} controls, each gave its expected result"
