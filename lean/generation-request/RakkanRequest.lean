import Evidentc.GenerationRequest

/-!
# The generation request of `crates/rakkan-kernels`

What `lean/generate-crate.sh` writes into `crates/rakkan-kernels`, as an
`Evidentc.GenerationRequest`: each generated file by its path relative to the crate, and the
items it exports, with the Lean declaration each comes from and its role. The hand-written files
are not stated here: `Check.lean` derives them from the crate's file tree and compares them with
`crates/rakkan-kernels/hand-written.txt`.

The models are not imported. This package is pinned to another evidentc commit than `lean/`,
and the models do not compile against it, so the declarations are plain names, checked against
the environment that `lean/` builds, which `loadModels` reads (`Check.lean`). For the same
reason the function names are stated, and `Check.lean` compares those that a model declares as a
string (`modelFnNames`) with the model's value. `xorshift32_next` and `gpu_seed_buffer` exist
only in the text of the generator (`lean/Generate/IntegerPrng.lean`).

Roles, as observed in this repository's sources: `api` when code outside `rakkan-kernels` uses
the item outside tests, or when it is contract glue that enforces the precondition of an `api`
item; `testOnly` when only tests use it (in this crate or another). A role is stated per file,
so the Rust and the WESL form of one function can differ. Contract glue: `xorshift32_next` and
`host::gpu_seed_buffer` carry the precondition `state != 0` of `IntegerPrng.stepContract` into
the Rust type `NonZeroU32`, for the Rust `xorshift32_step` and for the seed buffer of the WESL
`xorshift32_step` (the generated `xorshift32.wesl` names `gpu_seed_buffer` as its enforcer).
-/

namespace RakkanRequest

open Evidentc Evidentc.GenerationRequest

/-- A file of exports. -/
def file (path : String) (exports : List Export) : File := { path, exports }

/-- A data file (test vectors): generated, with no export. -/
def data (path : String) : File := { path }

/-- The contract-glue export `name` of `IntegerPrng.stepContract`. -/
def stepGlue (name : String) : Export :=
  { name, source := .contractGlue `IntegerPrng.stepContract }

def request : GenerationRequest where
  generated := [
    file "src/random/xorshift32.rs" [
      { name := "xorshift32_step", source := .decl `IntegerPrng.xorshift32,
        enforcedBy := ["xorshift32_next"] },
      stepGlue "xorshift32_next"],
    file "src/random/xorshift32/host.rs" [stepGlue "gpu_seed_buffer"],
    file "src/shaders/random/xorshift32.wesl" [
      { name := "xorshift32_step", source := .decl `IntegerPrng.xorshift32, role := .testOnly,
        enforcedBy := ["gpu_seed_buffer"] }],
    data "src/random/xorshift32/vectors.txt",
    file "src/random/chip_word.rs" [
      { name := "xorshift32_chip_word", source := .decl `ChipWord.chipWordProgram },
      { name := "xorshift32_state32", source := .decl `ChipWord.state32Program }],
    file "src/shaders/random/chip_word.wesl" [
      { name := "xorshift32_chip_word", source := .decl `ChipWord.chipWordProgram },
      { name := "xorshift32_state32", source := .decl `ChipWord.state32Program }],
    data "src/random/chip_word/vectors.txt",
    file "src/image/tile_pattern.rs" [
      { name := "tile_pattern_word", source := .decl `TilePattern.program, role := .testOnly },
      { name := "tile_pattern_masked_word", source := .decl `TilePattern.programMasked,
        role := .testOnly },
      { name := "tile_pattern_masked_pixel", source := .decl `TilePattern.programPixel }],
    file "src/shaders/image/tile_pattern.wesl" [
      { name := "tile_pattern_word", source := .decl `TilePattern.program, role := .testOnly },
      { name := "tile_pattern_masked_word", source := .decl `TilePattern.programMasked },
      { name := "tile_pattern_masked_pixel", source := .decl `TilePattern.programPixel,
        role := .testOnly }],
    data "src/image/tile_pattern/vectors.txt",
    data "src/image/tile_pattern/vectors_masked.txt",
    data "src/image/tile_pattern/vectors_pixel.txt",
    file "src/checksum/crc16_ccitt_false.rs" [
      { name := "crc16_ccitt_false_magic_id", source := .decl `Crc16.crcProgram }],
    file "src/shaders/checksum/crc16_ccitt_false.wesl" [
      { name := "crc16_ccitt_false_magic_id", source := .decl `Crc16.crcProgram }],
    data "src/checksum/crc16_ccitt_false/vectors.txt"]
  handWritten := []

/-- The function names that a model declares as a string, with the name the request states. -/
def modelFnNames : List (Lean.Name × String) := [
  (`ChipWord.chipWordFnName, "xorshift32_chip_word"),
  (`ChipWord.state32FnName, "xorshift32_state32"),
  (`TilePattern.fnName, "tile_pattern_word"),
  (`TilePattern.maskedFnName, "tile_pattern_masked_word"),
  (`TilePattern.pixelFnName, "tile_pattern_masked_pixel"),
  (`Crc16.crcFnName, "crc16_ccitt_false_magic_id")]

/-! ## Reading the models and the crate (used by `Check.lean` and `Controls.lean`) -/

/-- The four models and the build directories of `lean/`, from this directory. -/
def models : Array Lean.Name := #[`IntegerPrng, `ChipWord, `TilePattern, `Crc16]
def modelSearchPath : List System.FilePath := [
  "../.lake/build/lib/lean",
  "../.lake/packages/evidentc/.lake/build/lib/lean",
  "../.lake/packages/evidentc/std/.lake/build/lib/lean"]

/- Loading with `loadExts := true` and initializers enabled is what makes matchers known to
`exportable`; without them a matcher reads as an ordinary definition. Running the models'
initializers in this process is safe only while this package imports Lean core and the
request module alone, so that no initializer here can clash with one of the models'. -/
unsafe def loadModelsImpl : IO Lean.Environment := do
  let saved ← Lean.searchPathRef.get
  Lean.searchPathRef.set
    ((← Lean.getBuiltinSearchPath (← Lean.findSysroot)) ++ modelSearchPath)
  Lean.enableInitializersExecution
  try
    Lean.importModules (models.map ({ module := · })) {} (loadExts := true)
  finally
    Lean.searchPathRef.set saved

/-- The environment of the four models as `lean/` builds them. The search path is set to Lean's
own and `modelSearchPath` only while they are imported. The environment extensions are loaded:
without them `Lean.Meta.isMatcherCore` answers `false` for every matcher, and `exportable` would
accept one (control C14). -/
@[implemented_by loadModelsImpl]
opaque loadModels : IO Lean.Environment

/-- The value of `n` when it is a definition whose value is a string literal. -/
def stringDef? (env : Lean.Environment) (n : Lean.Name) : Option String :=
  match env.find? n with
  | some (.defnInfo { value := .lit (.strVal s), .. }) => some s
  | _ => none

/-- The entries of `table` whose stated name differs from the model's string, with that string
(`none` when the model has no such string definition). -/
def fnNameMismatches (env : Lean.Environment) (table : List (Lean.Name × String)) :
    List (Lean.Name × String × Option String) :=
  table.filterMap fun (n, stated) =>
    let got := stringDef? env n
    if got == some stated then none else some (n, stated, got)

/-- The paths of a list file: per line, the last whitespace-separated field, skipping blank
lines and `#` comments, as `tests/file_classification.rs` reads `hand-written.txt` and
`lean/evident-kernels.sha256`. -/
def readList (p : System.FilePath) : IO (List String) := do
  let lines := (← IO.FS.readFile p).splitOn "\n"
  pure <| lines.filterMap fun l =>
    let fields := ((l.replace "\t" " ").splitOn " ").filter (!·.isEmpty)
    match fields with
    | [] => none
    | first :: _ => if first.startsWith "#" then none else fields.getLast?

/-- Every file under `root`, relative to it with `/` separators, sorted: the tree that
`tests/file_classification.rs` walks. -/
def crateTree (root : System.FilePath) : IO (List String) := do
  let mut out : Array String := #[]
  for p in ← root.walkDir do
    unless ← p.isDir do
      out := out.push (String.join ((p.components.drop root.components.length).intersperse "/"))
  pure (out.qsort (· < ·)).toList

/-- The names of the functions a generated file defines at the start of a line: `pub fn NAME`
in Rust, `public fn NAME` in WESL; none in a data file. -/
def definedFns (path text : String) : List String :=
  let lead := if path.endsWith ".rs" then some "pub fn "
    else if path.endsWith ".wesl" then some "public fn " else none
  match lead with
  | none => []
  | some lead => (text.splitOn "\n").filterMap fun l =>
    if l.startsWith lead then
      some (String.ofList (((l.drop lead.length).toString.toList).takeWhile
        fun c => c.isAlphanum || c == '_'))
    else none

/-- The generated files of `r` present under `root` whose stated export names differ from the
functions the file defines, in order: `(path, stated, defined)`. The module reads no file
content; this is the check on the content that it leaves to its user. -/
def contentMismatches (root : System.FilePath) (r : GenerationRequest) :
    IO (List (String × List String × List String)) := do
  let mut out := #[]
  for f in r.generated do
    if ← (root / f.path).pathExists then
      let stated := f.exports.map (·.name)
      let defined := definedFns f.path (← IO.FS.readFile (root / f.path))
      unless stated == defined do out := out.push (f.path, stated, defined)
  pure out.toList

/-- The crate, `lean/evident-kernels.sha256` and `hand-written.txt`, from this directory. -/
def crateRoot : System.FilePath := "../../crates/rakkan-kernels"
def generatedList : System.FilePath := "../evident-kernels.sha256"
def handWrittenList : System.FilePath := crateRoot / "hand-written.txt"

end RakkanRequest
