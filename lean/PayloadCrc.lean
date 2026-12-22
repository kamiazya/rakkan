import Crc16

/-!
# What `payload_crc` relies on

`rakkan_format::payload_crc` takes a 16-bit magic, widens it to `u32`, calls the generated
`crc16_ccitt_false_magic_id`, and keeps the low 16 bits of the `u32` result. The theorems here
state why that is the CRC and why the narrowing loses nothing. They are rakkan's own: the
files of `Crc16/` are copies and stay unchanged, and no generated file depends on this one.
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

/-- For every 16-bit magic, widened to 32 bits, and every id, the Rust AST returns a value
below `2 ^ 16` whose low 16 bits are the CRC-16/CCITT-FALSE of the two bytes of the magic and
the four bytes of the id, each big-endian. -/
theorem crcRust_payload (magic : BitVec 16) (id : BitVec 32) :
    ∃ r, crcRust.eval [magic.setWidth 32, id] = some r ∧ r.toNat < 2 ^ 16 ∧
      r.setWidth 16 = crc16
        [magic.extractLsb' 8 8, magic.extractLsb' 0 8,
         id.extractLsb' 24 8, id.extractLsb' 16 8, id.extractLsb' 8 8, id.extractLsb' 0 8] := by
  refine ⟨_, crcRust_eval _ _, crcMagicId_lt _ _, ?_⟩
  have hi : (magic.setWidth 32).extractLsb' 8 8 = magic.extractLsb' 8 8 := by
    ext i h; simp; omega
  have lo : (magic.setWidth 32).extractLsb' 0 8 = magic.extractLsb' 0 8 := by
    ext i h; simp; omega
  rw [crcMagicId_low, magicIdBytes, hi, lo]

end PayloadCrc
