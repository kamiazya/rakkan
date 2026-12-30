import RakkanFormal.Poly
import RakkanFormal.Weight

/-!
# The packet

Section 3 (plain packet) and section 14 (parity packet) of `docs/reference/specification.md`.
The CRC and the parity are remainders of polynomials over GF(2), as the specification and the
definition of a CRC state them; there is no shift register here, neither by bits nor by words.
-/

namespace RakkanFormal

/-- `x^16 + x^12 + x^5 + 1`, the polynomial of CRC-16/CCITT-FALSE. -/
def crcPoly : Nat := 0x11021

/-- `x^16 + x^13 + x^12 + x^11 + x^10 + x^8 + x^6 + x^5 + x^2 + 1`. -/
def parityPoly : Nat := 0x13D65

/-- What CRC-16/CCITT-FALSE divides, for a message `m` of `n` bits, most significant bit
first: `m(x) * x^16`, plus the initial value `0xFFFF` on the 16 highest terms. -/
def crcDividend (n m : Nat) : Nat := (m <<< 16) ^^^ (0xFFFF <<< n)

/-- CRC-16/CCITT-FALSE of a message `m` of `n` bits. -/
def crc16 (n m : Nat) : Nat := rem crcPoly n (crcDividend n m)

/-- The check value of the catalogue: the CRC of the ASCII bytes `123456789`. -/
theorem crc16_check : crc16 72 0x313233343536373839 = 0x29B1 := by decide +kernel

/-- How the 16 head bits of a packet are chosen. -/
inductive Code where
  | plain
  | parity
  deriving DecidableEq, Repr

/-- The fixed value `RK`. -/
def magic : BitVec 16 := 0x524B

/-- The CRC of the 48 bits `magic || id`. -/
def crc (id : BitVec 32) : BitVec 16 := BitVec.ofNat 16 (crc16 48 (magic ++ id).toNat)

/-- The remainder of `m(x) * x^16` by `parityPoly`, for the 48 bits `m`. -/
def parity (m : BitVec 48) : BitVec 16 := BitVec.ofNat 16 (rem parityPoly 48 (m.toNat <<< 16))

/-- The 16 head bits. -/
def head : Code → BitVec 32 → BitVec 16
  | .plain, _ => magic
  | .parity, id => parity (id ++ crc id)

/-- The packet: head, ID and CRC, from the most significant bit down. -/
def packet (c : Code) (id : BitVec 32) : BitVec 64 := head c id ++ id ++ crc id

/-- The ID bits of a word. -/
def idOf (w : BitVec 64) : BitVec 32 := w.extractLsb' 16 32

/-- The definition of the CRC does not depend on how `rem` computes: `crc id` is the only
remainder of its dividend. -/
theorem crc_isRem (id : BitVec 32) (r : Nat) :
    IsRem crcPoly 48 (crcDividend 48 (magic ++ id).toNat) r ↔ r = (crc id).toNat := by
  have hg : Degree16 crcPoly := by constructor <;> decide
  have lt : crcDividend 48 (magic ++ id).toNat < 2 ^ (48 + 16) := by
    apply Nat.xor_lt_two_pow
    · have := (magic ++ id).isLt
      rw [Nat.shiftLeft_eq]
      omega
    · decide
  have h := rem_isRem hg 48 _ lt
  have e : (crc id).toNat = rem crcPoly 48 (crcDividend 48 (magic ++ id).toNat) := by
    rw [crc, BitVec.toNat_ofNat]
    exact Nat.mod_eq_of_lt h.1
  rw [e]
  exact ⟨fun hr => hr.unique hg h, fun hr => hr ▸ h⟩

/-- The same for the parity. -/
theorem parity_isRem (m : BitVec 48) (r : Nat) :
    IsRem parityPoly 48 (m.toNat <<< 16) r ↔ r = (parity m).toNat := by
  have hg : Degree16 parityPoly := by constructor <;> decide
  have lt : m.toNat <<< 16 < 2 ^ (48 + 16) := by
    have := m.isLt
    rw [Nat.shiftLeft_eq]
    omega
  have h := rem_isRem hg 48 _ lt
  have e : (parity m).toNat = rem parityPoly 48 (m.toNat <<< 16) := by
    rw [parity, BitVec.toNat_ofNat]
    exact Nat.mod_eq_of_lt h.1
  rw [e]
  exact ⟨fun hr => hr.unique hg h, fun hr => hr ▸ h⟩

/-- The ID can be read back from its packet. -/
theorem idOf_packet (c : Code) (id : BitVec 32) : idOf (packet c id) = id := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [idOf, packet, BitVec.getLsbD_extractLsb', BitVec.getLsbD_append]
  simp [hi, show ¬ 16 + i < 16 by omega]

theorem packet_injective {c : Code} {a b : BitVec 32} (h : packet c a = packet c b) : a = b := by
  rw [← idOf_packet c a, h, idOf_packet]

/-! ## Both codes are affine in the ID -/

theorem append_xor (a b : BitVec m) (x y : BitVec n) :
    (a ^^^ b) ++ (x ^^^ y) = (a ++ x) ^^^ (b ++ y) := by
  apply BitVec.eq_of_getLsbD_eq
  intro i _
  simp only [BitVec.getLsbD_append, BitVec.getLsbD_xor]
  split <;> rfl

theorem xor3_self (a : BitVec n) : a = a ^^^ a ^^^ a := by simp

theorem xor_zero_right (a : BitVec n) : a ^^^ 0 = a := BitVec.xor_zero

theorem crc_xor (a b : BitVec 32) : crc (a ^^^ b) = crc a ^^^ crc b ^^^ crc 0 := by
  have m : magic ++ (a ^^^ b) = (magic ++ a) ^^^ (magic ++ b) ^^^ (magic ++ (0 : BitVec 32)) := by
    rw [← append_xor, ← append_xor, ← xor3_self, xor_zero_right]
  have d : crcDividend 48 (magic ++ (a ^^^ b)).toNat = crcDividend 48 (magic ++ a).toNat ^^^
      crcDividend 48 (magic ++ b).toNat ^^^ crcDividend 48 (magic ++ (0 : BitVec 32)).toNat := by
    rw [m, BitVec.toNat_xor, BitVec.toNat_xor]
    simp only [crcDividend, Nat.shiftLeft_xor_distrib]
    generalize 0xFFFF <<< 48 = i
    generalize (magic ++ a).toNat <<< 16 = x
    generalize (magic ++ b).toNat <<< 16 = y
    generalize (magic ++ (0 : BitVec 32)).toNat <<< 16 = z
    calc x ^^^ y ^^^ z ^^^ i = ((x ^^^ y ^^^ z ^^^ i) ^^^ i) ^^^ i := (xor_cancel _ i).symm
      _ = _ := by ac_rfl
  simp only [crc, crc16, d, rem_xor, BitVec.ofNat_xor]

theorem parity_xor (a b : BitVec 48) : parity (a ^^^ b) = parity a ^^^ parity b := by
  simp only [parity, BitVec.toNat_xor, Nat.shiftLeft_xor_distrib, rem_xor, BitVec.ofNat_xor]

theorem head_xor (c : Code) (a b : BitVec 32) :
    head c (a ^^^ b) = head c a ^^^ head c b ^^^ head c 0 := by
  cases c
  · exact xor3_self magic
  · simp only [head]
    rw [← parity_xor, ← parity_xor, crc_xor, ← append_xor, ← append_xor, xor_zero_right]

/-- Both codes are affine: the packet of `a ^^^ b` follows from those of `a`, `b` and 0. -/
theorem packet_xor (c : Code) (a b : BitVec 32) :
    packet c (a ^^^ b) = packet c a ^^^ packet c b ^^^ packet c 0 := by
  simp only [packet]
  rw [← append_xor, ← append_xor, ← append_xor, ← append_xor, ← head_xor, ← crc_xor,
    xor_zero_right]

end RakkanFormal
