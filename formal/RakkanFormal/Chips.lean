import RakkanFormal.MinDist

/-!
# The chips of a key

Sections 2 and 4 of `docs/reference/specification.md`: a key is made from a 32-bit seed, and its
64 chips are the most significant bits of the next 64 states of xorshift32. As a word, chip `k`
is bit `63 - k`, like payload bit `k` of a packet, so the marked bits are `packet c id ^^^ chips s`.

The chips are linear in the seed (`chips_xor`), so the 32 one-bit seeds determine them
(`chips_eq_rows`). The Rust test `keys_have_the_chips_of_the_lean_model` compares `Key::from_seed`
with the same rows.
-/

namespace RakkanFormal

/-- One step of xorshift32. -/
def step (x : BitVec 32) : BitVec 32 :=
  let x := x ^^^ (x <<< 13)
  let x := x ^^^ (x >>> 17)
  x ^^^ (x <<< 5)

/-- The state after `n` steps from the seed `s`. -/
def state (s : BitVec 32) : Nat → BitVec 32
  | 0 => s
  | n + 1 => step (state s n)

/-- The first `n` chips: chip `k` is the most significant bit of the state after `k + 1` steps. -/
def firstChips (s : BitVec 32) : Nat → BitVec 64
  | 0 => 0
  | k + 1 => firstChips s k ^^^ if (state s (k + 1)).msb then BitVec.twoPow 64 (63 - k) else 0

/-- The 64 chips of the seed `s`, chip 0 at the most significant bit. -/
def chips (s : BitVec 32) : BitVec 64 := firstChips s 64

/-- Chip `k` of the word is what section 4 says. -/
theorem chips_getLsbD (s : BitVec 32) {k : Nat} (hk : k < 64) :
    (chips s).getLsbD (63 - k) = (state s (k + 1)).msb := by
  suffices ∀ n, n ≤ 64 →
      (firstChips s n).getLsbD (63 - k) = (decide (k < n) && (state s (k + 1)).msb) by
    simpa [chips, hk] using this 64 (Nat.le_refl _)
  intro n
  induction n with
  | zero => simp [firstChips]
  | succ n ih =>
    intro hn
    rw [firstChips, BitVec.getLsbD_xor, ih (by omega)]
    rcases Nat.lt_trichotomy k n with h | rfl | h
    · split <;> simp [h, show k < n + 1 by omega, show 63 - n ≠ 63 - k by omega]
    · split <;> simp [*, show 63 - k < 64 by omega]
    · split <;> simp [show ¬ k < n by omega, show ¬ k < n + 1 by omega,
        show 63 - n ≠ 63 - k by omega]

/-! ## The chips are linear in the seed -/

theorem step_xor (a b : BitVec 32) : step (a ^^^ b) = step a ^^^ step b := by
  have left (a b : BitVec 32) (n : Nat) :
      (a ^^^ b) ^^^ ((a ^^^ b) <<< n) = (a ^^^ (a <<< n)) ^^^ (b ^^^ (b <<< n)) := by
    rw [BitVec.shiftLeft_xor_distrib]; ac_rfl
  have right (a b : BitVec 32) (n : Nat) :
      (a ^^^ b) ^^^ ((a ^^^ b) >>> n) = (a ^^^ (a >>> n)) ^^^ (b ^^^ (b >>> n)) := by
    rw [BitVec.ushiftRight_xor_distrib]; ac_rfl
  simp only [step, left, right]

theorem state_xor (a b : BitVec 32) : ∀ n, state (a ^^^ b) n = state a n ^^^ state b n
  | 0 => rfl
  | n + 1 => by rw [state, state_xor a b n, step_xor]; rfl

theorem firstChips_xor (a b : BitVec 32) :
    ∀ n, firstChips (a ^^^ b) n = firstChips a n ^^^ firstChips b n
  | 0 => by simp [firstChips]
  | n + 1 => by
    simp only [firstChips, firstChips_xor a b n, state_xor, BitVec.msb_xor, ite_xor_word]
    ac_rfl

/-- The chips of `a ^^^ b` are the sum of those of `a` and `b`. -/
theorem chips_xor (a b : BitVec 32) : chips (a ^^^ b) = chips a ^^^ chips b :=
  firstChips_xor a b 64

/-- The chips of the 32 one-bit seeds. -/
def chipRows : List (BitVec 64) :=
  [0x28695d254857d410, 0x0a158f1749725762, 0x1a591563dfcfa9ec, 0x338f73f05d1d0242,
   0x2b480666e73c6760, 0x6222c3dfae3e06ac, 0x0bb5b84ce1010448, 0x054f794dca312e27,
   0x2c5cb4b736f01170, 0x3163e863186064f5, 0x12660106f9b7fa72, 0x3415506e8ee711e3,
   0x46ae2165df1b03b5, 0xb3e09ed0654e2905, 0x01eee528ec65f372, 0x0f1b93b06ac5ecfc,
   0x1b4f81234ef81afd, 0x2fd512f4352fb0de, 0xa979ba6013885399, 0x1465cc5dd6f20e9d,
   0x24bfd559c0a438ee, 0x6382a1849f2f0d4a, 0x29256ec6e262af36, 0x1cd8c85db00ef135,
   0x23b838c86ee8946c, 0x7213b8ad2a015a00, 0xbeac0c885e2d144b, 0x0b2b7192712e0d85,
   0x1ac9b0c4bff506f5, 0x27291170a6139126, 0x0988e3902dbdd674, 0xf37918d31672ab5a]

theorem chips_rows : ∀ i, i < 32 →
    chips (BitVec.twoPow 32 i) = sumAt chipRows 0 (BitVec.twoPow 32 i) := by decide +kernel

/-- For every seed, the chips are the sum of the rows at the bits of the seed. -/
theorem chips_eq_rows (s : BitVec 32) : chips s = sumAt chipRows 0 s :=
  additive_ext chips_xor (sumAt_xor · · chipRows 0) chips_rows s

/-! ## Two seeds that give the same marks -/

/-- The chips of this seed are a difference between two parity packets. -/
def twin : BitVec 32 := 0xcf3f755e

theorem chips_twin : chips twin = delta .parity 0x2f89e5e9 := by decide +kernel

/-- Every mark (parity packet with the chips) of the seed `s` is one of the seed
`s ^^^ 0xcf3f755e`, for the ID `id ^^^ 0x2f89e5e9`. -/
theorem twin_marks (s id : BitVec 32) :
    packet .parity (id ^^^ 0x2f89e5e9) ^^^ chips (s ^^^ 0xcf3f755e) =
      packet .parity id ^^^ chips s := by
  rw [show (0xcf3f755e : BitVec 32) = twin from rfl, chips_xor, chips_twin, delta, packet_xor]
  generalize packet .parity 0x2f89e5e9 = x
  generalize packet .parity 0 = z
  calc packet .parity id ^^^ x ^^^ z ^^^ (chips s ^^^ (x ^^^ z))
      = packet .parity id ^^^ chips s ^^^ (x ^^^ z) ^^^ (x ^^^ z) := by ac_rfl
    _ = _ := xor_xor_self ..

end RakkanFormal
