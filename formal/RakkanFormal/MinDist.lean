import RakkanFormal.Decode

/-!
# The minimum distances: 4 for the plain packets, 8 for the parity packets

There are 2^32 - 1 nonzero ID differences, too many to try in Lean's kernel. A light difference
is light in each of its parts, and that leaves few. The difference `delta c e` between the
packets of `e` and 0 is linear in `e`:

- It is a sum of rows of `fromId`, one for each bit of `e`. The ID bits are part of the packet,
  so a difference of weight at most 3 is a sum of at most 3 rows. That settles the plain
  packets, whose distance is 4.
- A parity difference of weight at most 7 has an ID part of weight at most 3, or head and CRC
  bits of weight at most 3 together (`checkBits`). It is also a sum of rows of `fromCheck`, one
  for each of these check bits, plus possibly `kernelDelta`, the one nonzero difference whose
  check bits are 0. So the second case leaves two sums for each choice of at most 3 rows.

Each of the four searches (one for the plain packets, three for the parity packets) goes through the 5,489 sums of at most 3 of 32 rows, in Lean's kernel
(`decide +kernel`; the compiler is not trusted). The tables were computed outside Lean; the
proofs only use that they pass the checks `delta_plain_rows`, `delta_parity_rows` and
`fromCheck_rows` on the 32 one-bit IDs.
-/

namespace RakkanFormal

/-! ## Weights of sums of few rows, in a form that the kernel evaluates quickly -/

/-- `w` has at least `d` bits that are 1: `d` times, there is one, and the lowest is cleared. -/
def heavy : Nat → Nat → Bool
  | 0, _ => true
  | d + 1, w => !Nat.beq w 0 && heavy d (w &&& (w - 1))

theorem zero_xor_left (a : BitVec n) : 0 ^^^ a = a := BitVec.zero_xor

theorem countP_testBit_succ (w n : Nat) : (List.range (n + 1)).countP w.testBit =
    w % 2 + (List.range n).countP (w / 2).testBit := by
  rw [List.range_succ_eq_map, List.countP_cons, List.countP_map, Nat.testBit_zero]
  have : w.testBit ∘ Nat.succ = (w / 2).testBit := by
    funext i; exact Nat.testBit_succ w i
  rw [this]
  rcases Nat.mod_two_eq_zero_or_one w with h | h <;> simp [h] <;> omega

theorem countP_clear_lowest : ∀ n w, w ≠ 0 → w < 2 ^ n →
    (List.range n).countP w.testBit = (List.range n).countP (w &&& (w - 1)).testBit + 1
  | 0, w, h, h' => by simp at h'; omega
  | n + 1, w, h, h' => by
    rw [countP_testBit_succ, countP_testBit_succ, Nat.and_div_two]
    rcases Nat.mod_two_eq_zero_or_one w with e | e
    · have m : (w &&& (w - 1)) % 2 = 0 := by
        have : ¬ (w &&& (w - 1)) % 2 = 1 := by rw [Nat.and_mod_two_eq_one]; omega
        omega
      rw [e, m, show (w - 1) / 2 = w / 2 - 1 by omega,
        countP_clear_lowest n (w / 2) (by omega) (by omega)]
      omega
    · have m : (w &&& (w - 1)) % 2 = 0 := by
        have : ¬ (w &&& (w - 1)) % 2 = 1 := by rw [Nat.and_mod_two_eq_one]; omega
        omega
      rw [e, m, show (w - 1) / 2 = w / 2 by omega, Nat.and_self]
      omega

theorem weight_eq_countP (x : BitVec n) : weight x = (List.range n).countP x.toNat.testBit := rfl

theorem heavy_le {n : Nat} : ∀ d w, w < 2 ^ n → heavy d w = true →
    d ≤ (List.range n).countP w.testBit
  | 0, _, _, _ => Nat.zero_le _
  | d + 1, w, hw, h => by
    simp only [heavy, Bool.and_eq_true, Bool.not_eq_true'] at h
    have ne : w ≠ 0 := fun e => by rw [e] at h; exact absurd h.1 (by decide)
    have := heavy_le d _ (Nat.lt_of_le_of_lt Nat.and_le_left hw) h.2
    rw [countP_clear_lowest n w ne hw]
    omega

/-- The sum of the rows of `table` at the bits of `s`, from bit `i` on. -/
def sumAt : List (BitVec 64) → Nat → BitVec 32 → BitVec 64
  | [], _, _ => 0
  | x :: table, i, s => (if s.getLsbD i then x else 0) ^^^ sumAt table (i + 1) s

/-- `a` plus each sum of at most `t` rows is 0 or has weight at least `d`. -/
def allHeavy (d : Nat) : List (BitVec 64) → Nat → Nat → Bool
  | [], _, a => Nat.beq a 0 || heavy d a
  | _ :: _, 0, a => Nat.beq a 0 || heavy d a
  | x :: table, t + 1, a => allHeavy d table (t + 1) a && allHeavy d table t (a ^^^ x.toNat)

theorem far_of_check {d : Nat} {a : BitVec 64} (h : (Nat.beq a.toNat 0 || heavy d a.toNat) = true) :
    a = 0 ∨ d ≤ weight a := by
  rw [Bool.or_eq_true] at h
  rcases h with h | h
  · exact .inl (BitVec.eq_of_toNat_eq (Nat.eq_of_beq_eq_true h))
  · exact .inr (heavy_le d _ a.isLt h)

theorem sumAt_eq_zero {s : BitVec 32} : ∀ (table : List (BitVec 64)) (i : Nat),
    (List.range' i table.length).countP s.getLsbD = 0 → sumAt table i s = 0
  | [], _, _ => rfl
  | x :: table, i, h => by
    rw [List.length_cons, List.range'_succ, List.countP_cons] at h
    have b : s.getLsbD i = false := by
      cases e : s.getLsbD i with
      | false => rfl
      | true => rw [e] at h; simp at h
    rw [sumAt, b, sumAt_eq_zero table (i + 1) (by omega)]
    simp

theorem of_allHeavy {d : Nat} {s : BitVec 32} : ∀ (table : List (BitVec 64)) (i t : Nat)
    (a : BitVec 64), allHeavy d table t a.toNat = true →
    (List.range' i table.length).countP s.getLsbD ≤ t →
    a ^^^ sumAt table i s = 0 ∨ d ≤ weight (a ^^^ sumAt table i s)
  | [], _, _, a, h, _ => by
    rw [sumAt, xor_zero_right]
    exact far_of_check (by simpa [allHeavy] using h)
  | x :: table, i, 0, a, h, c => by
    rw [sumAt_eq_zero (x :: table) i (by omega), xor_zero_right]
    exact far_of_check (by simpa [allHeavy] using h)
  | x :: table, i, t + 1, a, h, c => by
    rw [allHeavy, Bool.and_eq_true, ← BitVec.toNat_xor] at h
    rw [List.length_cons, List.range'_succ, List.countP_cons] at c
    rw [sumAt]
    by_cases b : s.getLsbD i = true
    · rw [ite_eq_left b, ← BitVec.xor_assoc]
      exact of_allHeavy table (i + 1) t _ h.2 (by rw [ite_eq_left b] at c; omega)
    · rw [ite_eq_right b, zero_xor_left]
      exact of_allHeavy table (i + 1) (t + 1) a h.1 (by omega)

theorem ite_xor_word (a b : Bool) (x : BitVec n) :
    (if (a ^^ b) = true then x else 0) =
      (if a = true then x else 0) ^^^ (if b = true then x else 0) := by
  cases a <;> cases b <;> simp

theorem sumAt_xor (s u : BitVec 32) : ∀ (table : List (BitVec 64)) (i : Nat),
    sumAt table i (s ^^^ u) = sumAt table i s ^^^ sumAt table i u
  | [], _ => by simp [sumAt]
  | x :: table, i => by
    simp only [sumAt, sumAt_xor s u table (i + 1), BitVec.getLsbD_xor, ite_xor_word]
    ac_rfl

/-- `of_allHeavy` for a table of 32 rows. -/
theorem light_sum {d : Nat} {table : List (BitVec 64)} (len : table.length = 32) {a : BitVec 64}
    (h : allHeavy d table 3 a.toNat = true) {s : BitVec 32} (hs : weight s ≤ 3) :
    a ^^^ sumAt table 0 s = 0 ∨ d ≤ weight (a ^^^ sumAt table 0 s) :=
  of_allHeavy table 0 3 a h (by rw [len, ← List.range_eq_range']; exact hs)

/-! ## The differences between packets -/

theorem xor_offsets (a b z : BitVec n) : a ^^^ b ^^^ z ^^^ z = (a ^^^ z) ^^^ (b ^^^ z) := by
  ac_rfl

/-- The difference between the packet of `e` and that of 0. -/
def delta (c : Code) (e : BitVec 32) : BitVec 64 := packet c e ^^^ packet c 0

theorem delta_eq (c : Code) (e : BitVec 32) :
    delta c e = (head c e ^^^ head c 0) ++ e ++ (crc e ^^^ crc 0) := by
  rw [delta, packet, packet, ← append_xor, ← append_xor, xor_zero_right]

theorem delta_xor (c : Code) (a b : BitVec 32) : delta c (a ^^^ b) = delta c a ^^^ delta c b := by
  rw [delta, delta, delta, packet_xor, xor_offsets]

theorem weight_le_delta (c : Code) (e : BitVec 32) : weight e ≤ weight (delta c e) := by
  rw [delta_eq, weight_append, weight_append]
  omega

theorem delta_ne_zero {c : Code} {e : BitVec 32} (h : e ≠ 0) : delta c e ≠ 0 := fun z =>
  h (packet_injective (BitVec.xor_eq_zero_iff.1 z))

theorem minDist_of_delta {c : Code} {d : Nat} (h : ∀ e, delta c e = 0 ∨ d ≤ weight (delta c e)) :
    MinDist c d := by
  rw [minDist_iff]
  exact fun e ne => (h e).resolve_left (delta_ne_zero ne)

/-- `delta .parity` of the 32 one-bit IDs. Without their head bits they are `delta .plain`. -/
def fromId : List (BitVec 64) :=
  [0xefa2000000011021, 0xe221000000022042, 0xf927000000044084, 0xcf2b000000088108,
   0x4c91000000101231, 0x9922000000202462, 0x0f210000004048c4, 0x1e42000000809188,
   0xd326000001003331, 0x9b29000002006662, 0x0b3700000400ccc4, 0xf9cc0000080089a9,
   0x215f000010000373, 0x42be0000200006e6, 0x857c000040000dcc, 0x379d000080001b98,
   0x6f3a000100003730, 0xde74000200006e60, 0x818d00040000dcc0, 0xd1dd00080000a9a1,
   0x717d001000004363, 0xe2fa0020000086c6, 0x1733004000001dad, 0x2e66008000003b5a,
   0x5ccc0100000076b4, 0xb99802000000ed68, 0xa1f704000000caf1, 0x91290800000085c3,
   0xf095100000001ba7, 0xdc4f20000000374e, 0x85fb400000006e9c, 0x369380000000dd38]

def fromIdPlain : List (BitVec 64) := fromId.map (· &&& 0xFFFFFFFFFFFF)

theorem delta_parity_rows : ∀ i, i < 32 →
    delta .parity (BitVec.twoPow 32 i) = sumAt fromId 0 (BitVec.twoPow 32 i) := by decide +kernel

theorem delta_plain_rows : ∀ i, i < 32 →
    delta .plain (BitVec.twoPow 32 i) = sumAt fromIdPlain 0 (BitVec.twoPow 32 i) := by
  decide +kernel

/-! ## Plain -/

theorem plain_light : allHeavy 4 fromIdPlain 3 0 = true := by decide +kernel

/-- Two different plain packets differ in at least 4 bits. -/
theorem plain_minDist : MinDist .plain 4 := minDist_of_delta fun e => by
  by_cases h : weight e ≤ 3
  · rw [additive_ext (delta_xor .plain) (sumAt_xor · · fromIdPlain 0) delta_plain_rows e]
    have := light_sum (a := 0) rfl plain_light h
    rwa [zero_xor_left] at this
  · exact .inr (by have := weight_le_delta .plain e; omega)

/-- Two plain packets that differ in 4 bits. -/
theorem plain_attains : dist (packet .plain 4) (packet .plain 0) = 4 := by decide +kernel

/-! ## Parity -/

/-- The head and CRC bits of `delta .parity e`. -/
def checkBits (e : BitVec 32) : BitVec 32 :=
  (head .parity e ^^^ head .parity 0) ++ (crc e ^^^ crc 0)

theorem weight_delta_parity (e : BitVec 32) :
    weight (delta .parity e) = weight e + weight (checkBits e) := by
  rw [delta_eq, weight_append, weight_append, checkBits, weight_append]
  omega

theorem checkBits_xor (a b : BitVec 32) : checkBits (a ^^^ b) = checkBits a ^^^ checkBits b := by
  simp only [checkBits]
  rw [← append_xor, head_xor, crc_xor, xor_offsets, xor_offsets]

/-- The nonzero difference without check bits: `delta .parity 0xe58cbf43`. -/
def kernelDelta : BitVec 64 := 0x0000e58cbf430000

/-- For each check bit, a word such that the sum over the check bits of `e` is the difference
of `e`, or of `e` plus `0xe58cbf43`. -/
def fromCheck : List (BitVec 64) :=
  [0x0000b5340a5e0001, 0x0000a1716a3a0002, 0x000089fbaaf20004, 0x0000d8ee2b620008,
   0x00007ac528420010, 0x0000f58a50840020, 0x0000200ddf8e0040, 0x0000401bbf1c0080,
   0x000080377e380100, 0x0000cb7782f60200, 0x00005df67b6a0400, 0x0000bbecf6d40800,
   0x0000bcc0932e1000, 0x0000b29858da2000, 0x0000ae29cf324000, 0x0000974ae0e28000,
   0x0000000000000000, 0x0003c6c605780000, 0x00058053710e0000, 0x00090d7999e20000,
   0x0011dc3536bc0000, 0x0021b5b516860000, 0x004166b556f20000, 0x00810baca89c0000,
   0x0101d19f54400000, 0x0201aee1d37e0000, 0x0401501cdd020000, 0x080166ffbf7c0000,
   0x10010b397b800000, 0x2001d0b4f2780000, 0x4001acb69f0e0000, 0x800154b245e20000]

theorem fromCheck_rows : ∀ i, i < 32 → delta .parity (BitVec.twoPow 32 i) =
    (if (BitVec.twoPow 32 i).getLsbD 0 then kernelDelta else 0) ^^^
      sumAt fromCheck 0 (checkBits (BitVec.twoPow 32 i)) := by decide +kernel

/-- The check bits determine the difference up to `kernelDelta`. -/
theorem delta_from_check (e : BitVec 32) : delta .parity e =
    (if e.getLsbD 0 then kernelDelta else 0) ^^^ sumAt fromCheck 0 (checkBits e) := by
  refine additive_ext (g := fun e =>
    (if e.getLsbD 0 then kernelDelta else 0) ^^^ sumAt fromCheck 0 (checkBits e))
    (delta_xor .parity) ?_ fromCheck_rows e
  intro a b
  simp only [BitVec.getLsbD_xor, ite_xor_word, checkBits_xor, sumAt_xor]
  ac_rfl

theorem parity_light_id : allHeavy 8 fromId 3 0 = true := by decide +kernel

theorem parity_light_check : allHeavy 8 fromCheck 3 0 = true := by decide +kernel

theorem parity_light_check' : allHeavy 8 fromCheck 3 kernelDelta.toNat = true := by
  decide +kernel

/-- Two different parity packets differ in at least 8 bits. -/
theorem parity_minDist : MinDist .parity 8 := minDist_of_delta fun e => by
  by_cases h : weight e ≤ 3
  · rw [additive_ext (delta_xor .parity) (sumAt_xor · · fromId 0) delta_parity_rows e]
    have := light_sum (a := 0) rfl parity_light_id h
    rwa [zero_xor_left] at this
  · by_cases h' : weight (checkBits e) ≤ 3
    · rw [delta_from_check]
      split
      · exact light_sum rfl parity_light_check' h'
      · exact light_sum rfl parity_light_check h'
    · exact .inr (by rw [weight_delta_parity]; omega)

/-- Two parity packets that differ in 8 bits. -/
theorem parity_attains : dist (packet .parity 0x220) (packet .parity 0) = 8 := by decide +kernel

/-! ## The levels

Section 16 uses the parity packet with `t = 0` (level L) and `t = 1` (levels M and H). -/

/-- The parity packet with `t ≤ 3`: at most `t` wrong bits are corrected, more than `t` and at
most `7 - t` are rejected, and so with at most `7 - t` no other ID is read. -/
theorem parity_decode {t : Nat} (ht : t ≤ 3) {r : BitVec 64} {id : BitVec 32} :
    (dist r (packet .parity id) ≤ t → decode .parity t r = some id) ∧
    (t < dist r (packet .parity id) → dist r (packet .parity id) ≤ 7 - t → decode .parity t r = none) ∧
    (dist r (packet .parity id) ≤ 7 - t → ∀ id', decode .parity t r = some id' → id' = id) :=
  ⟨decode_corrects parity_minDist (by omega),
   fun h h' => decode_rejects parity_minDist h (by omega),
   fun h _ => decode_never_another parity_minDist (by omega)⟩

/-- The plain packet with `t ≤ 1`: at most `t` wrong bits are corrected, more than `t` and at
most `3 - t` are rejected, and so with at most `3 - t` no other ID is read. -/
theorem plain_decode {t : Nat} (ht : t ≤ 1) {r : BitVec 64} {id : BitVec 32} :
    (dist r (packet .plain id) ≤ t → decode .plain t r = some id) ∧
    (t < dist r (packet .plain id) → dist r (packet .plain id) ≤ 3 - t → decode .plain t r = none) ∧
    (dist r (packet .plain id) ≤ 3 - t → ∀ id', decode .plain t r = some id' → id' = id) :=
  ⟨decode_corrects plain_minDist (by omega),
   fun h h' => decode_rejects plain_minDist h (by omega),
   fun h _ => decode_never_another plain_minDist (by omega)⟩

end RakkanFormal
