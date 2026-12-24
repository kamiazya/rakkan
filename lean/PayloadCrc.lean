import Crc16

/-!
# What `payload_crc` relies on

`rakkan_format::payload_crc` takes a 16-bit magic, widens it to `u32`, calls the generated
`crc16_ccitt_false_magic_id`, and keeps the low 16 bits of the `u32` result. The theorems here
state why that is the CRC and why the narrowing loses nothing. They are rakkan's own: the
files of `Crc16/` are copies and stay unchanged, and no generated file depends on this one.

`crcRust_eval_crcMagicId` and `crcWgsl_eval_crcMagicId` state the same as `Crc16.crcRust_eval`
and `Crc16.crcWgsl_eval`, about the same ASTs. Those trust the Lean compiler through
`bv_decide`; the proofs here do not, and use only Lean's three standard axioms. The update of
a byte is linear for xor, so it is enough that Lean's kernel evaluates it on the 256 high and
the 256 low bytes of the register.
-/

namespace PayloadCrc

open Crc16

/-- The low 16 bits of the kernel's result are the CRC of its six input bytes. -/
theorem crcMagicId_low (magic id : BitVec 32) :
    (crcMagicId magic id).setWidth 16 = crc16 (magicIdBytes magic id) := by
  simp [crcMagicId]

/-- The high 16 bits of the kernel's result are zero. -/
theorem crcMagicId_lt (magic id : BitVec 32) : (crcMagicId magic id).toNat < 2 ^ 16 := by
  simp only [crcMagicId, BitVec.toNat_setWidth]
  exact Nat.lt_of_le_of_lt (Nat.mod_le _ _) (BitVec.isLt _)

/-! ## The update of one byte, without `bv_decide` -/

theorem bitStep_xor (a b : BitVec 16) : bitStep (a ^^^ b) = bitStep a ^^^ bitStep b := by
  have both (p q r : BitVec 16) : p ^^^ q = (p ^^^ r) ^^^ (q ^^^ r) := by
    rw [show (p ^^^ r) ^^^ (q ^^^ r) = (p ^^^ q) ^^^ (r ^^^ r) by ac_rfl, BitVec.xor_self,
      BitVec.xor_zero]
  simp only [bitStep, BitVec.msb_xor, BitVec.shiftLeft_xor_distrib]
  cases a.msb <;> cases b.msb
  · rfl
  · exact BitVec.xor_assoc ..
  · show (a <<< 1 ^^^ b <<< 1) ^^^ 0x1021 = (a <<< 1 ^^^ 0x1021) ^^^ b <<< 1
    ac_rfl
  · exact both ..

theorem bitSteps_xor : ∀ (n : Nat) (a b : BitVec 16),
    bitSteps n (a ^^^ b) = bitSteps n a ^^^ bitSteps n b
  | 0, _, _ => rfl
  | n + 1, a, b => by simp only [bitSteps, bitStep_xor, bitSteps_xor n]

theorem stepU32_xor (a b p q : BitVec 32) :
    stepU32 (a ^^^ b) (p ^^^ q) = stepU32 a p ^^^ stepU32 b q := by
  simp only [stepU32, xU32, BitVec.shiftLeft_xor_distrib, BitVec.ushiftRight_xor_distrib]
  ac_rfl

/-- The two updates agree on a register whose low byte is zero. By evaluation in Lean's
kernel. -/
theorem bitSteps_high : ∀ a : BitVec 8, (bitSteps 8 (a.setWidth 16 <<< 8)).setWidth 32 =
    stepU32 ((a.setWidth 16 <<< 8).setWidth 32) 0 := by decide +kernel

/-- The two updates agree on a register whose high byte is zero. By evaluation in Lean's
kernel. -/
theorem bitSteps_low : ∀ a : BitVec 8, (bitSteps 8 (a.setWidth 16)).setWidth 32 =
    stepU32 ((a.setWidth 16).setWidth 32) 0 := by decide +kernel

theorem high_xor_low (z : BitVec 16) :
    z = ((z.extractLsb' 8 8).setWidth 16 <<< 8) ^^^ (z.extractLsb' 0 8).setWidth 16 := by
  ext i hi
  simp
  rcases Nat.lt_or_ge i 8 with h | h
  · simp [h, BitVec.getLsbD_eq_getElem hi]
  · simp [Nat.not_lt.2 h, show i - 8 < 8 by omega, show 8 + (i - 8) = i by omega,
      BitVec.getLsbD_eq_getElem hi]

/-- The two updates agree on every register, with the byte already in it. -/
theorem bitSteps_eq_stepU32 (z : BitVec 16) :
    (bitSteps 8 z).setWidth 32 = stepU32 (z.setWidth 32) 0 := by
  rw [high_xor_low z, bitSteps_xor, BitVec.setWidth_xor, bitSteps_high, bitSteps_low,
    BitVec.setWidth_xor]
  exact (stepU32_xor _ _ 0 0).symm

/-- `stepU32` with the byte xored into the high byte of the register first. -/
theorem stepU32_byte (c : BitVec 16) (b : BitVec 8) :
    stepU32 (c.setWidth 32) (b.setWidth 32) =
      stepU32 ((c ^^^ (b.setWidth 16 <<< 8)).setWidth 32) 0 := by
  have h1 : ((c.setWidth 32) >>> 8) ^^^ (b.setWidth 32) =
      (((c ^^^ (b.setWidth 16 <<< 8)).setWidth 32) >>> 8) ^^^ (0 : BitVec 32) := by
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    simp
    rcases Nat.lt_or_ge i 8 with h | h
    · simp [show 8 + i < 32 by omega, show 8 + i < 16 by omega, show i < 16 by omega,
        show ¬ 8 + i < 8 by omega]
      intro; omega
    · simp [show ¬ 8 + i < 16 by omega, BitVec.getLsbD_of_ge b i h]
  have h2 : (c.setWidth 32) <<< 24 =
      ((c ^^^ (b.setWidth 16 <<< 8)).setWidth 32) <<< 24 := by
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    rcases Nat.lt_or_ge i 24 with h | h
    · simp [h]
    · simp [show i - 24 < 8 by omega]
  simp only [stepU32, xU32, h1, h2]

/-- The statement of `Crc16.stepU32_eq`: the branch-free update equals the bitwise one on
every register and byte. -/
theorem byteStep_eq_stepU32 (crc : BitVec 16) (b : BitVec 8) :
    (byteStep crc b).setWidth 32 = stepU32 (crc.setWidth 32) (b.setWidth 32) := by
  rw [stepU32_byte]
  exact bitSteps_eq_stepU32 _

/-- The statement of `Crc16.bytes_eq`: the bytes, as the shifts of the program. -/
theorem bytes_eq_shifts (x : BitVec 32) :
    (x.extractLsb' 0 8).setWidth 32 = (x <<< 24) >>> 24 ∧
    (x.extractLsb' 8 8).setWidth 32 = (x <<< 16) >>> 24 ∧
    (x.extractLsb' 16 8).setWidth 32 = (x <<< 8) >>> 24 ∧
    (x.extractLsb' 24 8).setWidth 32 = x >>> 24 := by
  refine ⟨?_, ?_, ?_, ?_⟩ <;> apply BitVec.eq_of_toNat_eq <;>
    simp [Nat.shiftLeft_eq, Nat.shiftRight_eq_div_pow] <;> omega

/-! ## The program and the two ASTs -/

/-- The straight-line program returns the reference CRC on every input. -/
theorem crcProgram_eval_crcMagicId (magic id : BitVec 32) :
    crcProgram.eval [magic, id] = some (crcMagicId magic id) := by
  rw [crcProgram_eval_stepU32]
  simp only [byteOf, ite_eq_left, Nat.reduceEqDiff, ite_false]
  obtain ⟨m0, m1, -, -⟩ := bytes_eq_shifts magic
  obtain ⟨i0, i1, i2, i3⟩ := bytes_eq_shifts id
  simp only [crcMagicId, crc16, magicIdBytes, List.foldl, byteStep_eq_stepU32, m0, m1, i0, i1,
    i2, i3]
  rfl

/-- The Rust AST of the kernel returns the reference CRC on every input. -/
theorem crcRust_eval_crcMagicId (magic id : BitVec 32) :
    crcRust.eval [magic, id] = some (crcMagicId magic id) := by
  rw [crcProgram.toRust?_eval crcFnName crcRust crcProgram_toRust?, crcProgram_eval_crcMagicId]

/-- The WGSL AST of the kernel returns the reference CRC on every input. -/
theorem crcWgsl_eval_crcMagicId (magic id : BitVec 32) :
    crcWgsl.eval [magic, id] = some (crcMagicId magic id) := by
  rw [crcProgram.toWgsl?_eval crcFnName crcWgsl crcProgram_toWgsl?, crcProgram_eval_crcMagicId]

/-- For every 16-bit magic, widened to 32 bits, and every id, the Rust AST returns a value
below `2 ^ 16` whose low 16 bits are the CRC-16/CCITT-FALSE of the two bytes of the magic and
the four bytes of the id, each big-endian. -/
theorem crcRust_payload (magic : BitVec 16) (id : BitVec 32) :
    ∃ r, crcRust.eval [magic.setWidth 32, id] = some r ∧ r.toNat < 2 ^ 16 ∧
      r.setWidth 16 = crc16
        [magic.extractLsb' 8 8, magic.extractLsb' 0 8,
         id.extractLsb' 24 8, id.extractLsb' 16 8, id.extractLsb' 8 8, id.extractLsb' 0 8] := by
  refine ⟨_, crcRust_eval_crcMagicId _ _, crcMagicId_lt _ _, ?_⟩
  have hi : (magic.setWidth 32).extractLsb' 8 8 = magic.extractLsb' 8 8 := by
    ext i h; simp; omega
  have lo : (magic.setWidth 32).extractLsb' 0 8 = magic.extractLsb' 0 8 := by
    ext i h; simp; omega
  rw [crcMagicId_low, magicIdBytes, hi, lo]

end PayloadCrc
