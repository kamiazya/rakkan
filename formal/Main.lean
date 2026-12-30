import RakkanFormal

/-!
# The reference model as a program

`rakkan-model vectors` prints the test vectors, always the same. `rakkan-model serve` answers
one request per line from standard input. Requests, with hexadecimal words:

```
packet CODE ID          -> the packet of ID
decode CODE T WORD      -> the only ID within T bits of WORD, or none
```

A vector is a request, ` = `, and its answer.
-/

open RakkanFormal

def hex (x : BitVec n) : String := x.toHex

def parseHex (n : Nat) (s : String) : Option (BitVec n) :=
  if s.length = (n + 3) / 4 then
    (s.toList.foldlM (init := 0) fun v ch =>
      if '0' ≤ ch ∧ ch ≤ '9' then some (v * 16 + (ch.toNat - '0'.toNat))
      else if 'a' ≤ ch ∧ ch ≤ 'f' then some (v * 16 + (ch.toNat - 'a'.toNat + 10))
      else none).map (BitVec.ofNat n)
  else none

def codeName : Code → String
  | .plain => "plain"
  | .parity => "parity"

def parseCode : String → Option Code
  | "plain" => some .plain
  | "parity" => some .parity
  | _ => none

/-- The answer to one request, from the definitions that the theorems are about. -/
def answer (request : String) : Option String :=
  match request.splitOn " " with
  | ["packet", c, id] => return hex (packet (← parseCode c) (← parseHex 32 id))
  | ["decode", c, t, r] => do
    match decode (← parseCode c) (← t.toNat?) (← parseHex 64 r) with
    | some id => return hex id
    | none => return "none"
  | _ => none

/-! ## The inputs of the vectors -/

/-- One step of xorshift32, only to draw inputs. -/
def next (x : BitVec 32) : BitVec 32 :=
  let x := x ^^^ (x <<< 13)
  let x := x ^^^ (x >>> 17)
  x ^^^ (x <<< 5)

def randoms : Nat → BitVec 32 → List (BitVec 32)
  | 0, _ => []
  | n + 1, x => next x :: randoms n (next x)

/-- 0, the largest values, the IDs of the table in section 3, and the 32 one-bit IDs. -/
def fixedIds : List (BitVec 32) :=
  [0, 0xffffffff, 0x7fffffff, 0xfffffffe, 0x12345678] ++ (List.range 32).map (BitVec.twoPow 32)

/-- A word with `n` bits set, at positions drawn from the state `x`. -/
def errors : (fuel : Nat) → (n : Nat) → BitVec 32 → BitVec 64 → BitVec 64
  | 0, _, _, e | _, 0, _, e => e
  | fuel + 1, n + 1, x, e =>
    let x := next x
    let bit := BitVec.twoPow 64 (x.toNat % 64)
    if e &&& bit = 0 then errors fuel n x (e ||| bit) else errors fuel (n + 1) x e

/-- The first `n` set bits of `d`. -/
def firstBits (n : Nat) (d : BitVec 64) : BitVec 64 :=
  ((List.range 64).filter d.getLsbD |>.take n).foldl (· ||| BitVec.twoPow 64 ·) 0

def packetRequests : List String :=
  [Code.plain, .parity].flatMap fun c =>
  (fixedIds ++ randoms 16 0x5eed0001).map fun id =>
  s!"packet {codeName c} {hex id}"

/-- The largest radius below half the minimum distance. -/
def maxRadius : Code → Nat
  | .plain => 1
  | .parity => 3

def request (c : Code) (t : Nat) (r : BitVec 64) : String :=
  s!"decode {codeName c} {t} {hex r}"

/-- Packets with 0 to 7 wrong bits at random positions. -/
def randomReads : List String :=
  [Code.plain, .parity].flatMap fun c =>
  (List.range (maxRadius c + 1)).flatMap fun t =>
  (List.range 8).flatMap fun n =>
  (randoms 4 (BitVec.ofNat 32 (0x9e3779b9 * (64 * n + 8 * t + maxRadius c)))).map fun x =>
  request c t (packet c x ^^^ errors 1000 n (next x) 0)

/-- Reads on the way from one packet to one at the minimum distance: the first `n` bits in
which they differ are wrong, so the answer changes from the one ID over `none` to the other. -/
def readsBetween : List String :=
  [(Code.plain, (4 : BitVec 32), (0 : BitVec 32), 4), (.parity, 0x220, 0, 8)].flatMap
    fun (c, a, b, d) =>
  (List.range (maxRadius c + 1)).flatMap fun t =>
  (List.range (d + 1)).map fun n =>
  request c t (packet c a ^^^ firstBits n (packet c a ^^^ packet c b))

def vectors : List String := packetRequests ++ randomReads ++ readsBetween

partial def serve (input output : IO.FS.Stream) : IO Unit := do
  let line ← input.getLine
  if line.isEmpty then return
  output.putStrLn ((answer line.trimAscii.toString).getD "error")
  output.flush
  serve input output

def main : List String → IO UInt32
  | ["vectors"] => do
    IO.println "# Printed by `lake exe rakkan-model vectors` in formal/. Do not edit; see formal/README.md."
    for r in vectors do
      IO.println s!"{r} = {(answer r).getD "error"}"
    return 0
  | ["serve"] => do
    serve (← IO.getStdin) (← IO.getStdout)
    return 0
  | _ => do
    IO.eprintln "usage: rakkan-model vectors|serve"
    return 2
