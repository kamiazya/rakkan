/-!
# Remainders of polynomials over GF(2)

A polynomial over GF(2) is a natural number whose bit `i` is the coefficient of `x^i`. Its
addition is `^^^`, and its multiplication by `x^i` is `<<< i`.

`IsRem` says what the remainder of a division by a polynomial of degree 16 is, and `rem`
computes it by long division. `rem_isRem` and `IsRem.unique` say that `rem` returns that
remainder and that there is only one.
-/

namespace RakkanFormal

/-- The product of `g` and the `n` lowest terms of `q`: the sum of `x^i * g` over the terms
`x^i` of `q` with `i < n`. -/
def mul (g : Nat) : Nat → Nat → Nat
  | 0, _ => 0
  | n + 1, q => mul g n q ^^^ (if q.testBit n then g <<< n else 0)

/-- `r` is the remainder of `a` divided by `g`, a polynomial of degree 16, with a quotient of
at most `n` terms: `a = q * g + r`, and `r` has degree below 16. -/
def IsRem (g n a r : Nat) : Prop := r < 2 ^ 16 ∧ ∃ q, a = mul g n q ^^^ r

/-- Long division of `a` by `g`, a polynomial of degree 16: from the top term down, subtract
the multiple `x^i * g` that cancels the term `x^(i+16)`. The dividend has at most `n + 16`
terms. -/
def rem (g : Nat) : Nat → Nat → Nat
  | 0, a => a
  | i + 1, a => rem g i (if a.testBit (i + 16) then a ^^^ (g <<< i) else a)

/-- `g` has degree 16. -/
def Degree16 (g : Nat) : Prop := g < 2 ^ 17 ∧ g.testBit 16 = true

theorem xor_cancel (a b : Nat) : (a ^^^ b) ^^^ b = a := by
  rw [Nat.xor_assoc, Nat.xor_self, Nat.xor_zero]

theorem ite_xor_bool (a b : Bool) (s : Nat) :
    (if (a ^^ b) = true then s else 0) =
      (if a = true then s else 0) ^^^ (if b = true then s else 0) := by
  cases a <;> cases b <;> simp

theorem ite_xor_left (b : Bool) (a s : Nat) :
    (if b = true then a ^^^ s else a) = a ^^^ (if b = true then s else 0) := by
  cases b <;> simp

theorem shift_testBit_high {g : Nat} (hg : g < 2 ^ 17) {i j : Nat} (h : i + 16 < j) :
    (g <<< i).testBit j = false := by
  rw [Nat.testBit_shiftLeft, Nat.testBit_lt_two_pow
    (Nat.lt_of_lt_of_le hg (Nat.pow_le_pow_right (by decide) (by omega)))]
  simp

theorem shift_testBit_top {g : Nat} (hg : Degree16 g) (i : Nat) :
    (g <<< i).testBit (i + 16) = true := by
  rw [Nat.testBit_shiftLeft, show i + 16 - i = 16 by omega, hg.2]
  simp

theorem lt_of_high_bits {x n : Nat} (h : ∀ j, n ≤ j → x.testBit j = false) : x < 2 ^ n :=
  Nat.lt_pow_two_of_testBit x h

theorem mul_testBit_high {g : Nat} (hg : Degree16 g) (q : Nat) :
    ∀ n j, n + 16 ≤ j → (mul g n q).testBit j = false
  | 0, _, _ => by simp [mul]
  | n + 1, j, h => by
    rw [mul, Nat.testBit_xor, mul_testBit_high hg q n j (by omega)]
    split
    · rw [shift_testBit_high hg.1 (by omega)]; rfl
    · simp

/-- A multiple of `g` of degree below 16 is 0. -/
theorem mul_eq_zero {g : Nat} (hg : Degree16 g) (q : Nat) :
    ∀ n, mul g n q < 2 ^ 16 → mul g n q = 0
  | 0, _ => rfl
  | n + 1, h => by
    by_cases hb : q.testBit n = true
    · have top : (mul g (n + 1) q).testBit (n + 16) = true := by
        rw [mul, ite_eq_left hb, Nat.testBit_xor, mul_testBit_high hg q n _ (Nat.le_refl _),
          shift_testBit_top hg]
        rfl
      have : (mul g (n + 1) q).testBit (n + 16) = false := Nat.testBit_lt_two_pow
        (Nat.lt_of_lt_of_le h (Nat.pow_le_pow_right (by decide) (by omega)))
      rw [top] at this
      cases this
    · have e : mul g (n + 1) q = mul g n q := by rw [mul, ite_eq_right hb, Nat.xor_zero]
      rw [e] at h ⊢
      exact mul_eq_zero hg q n h

theorem mul_xor (g p q : Nat) : ∀ n, mul g n (p ^^^ q) = mul g n p ^^^ mul g n q
  | 0 => by simp [mul]
  | n + 1 => by
    simp only [mul, mul_xor g p q n, Nat.testBit_xor, ite_xor_bool]
    ac_rfl

/-- There is at most one remainder. -/
theorem IsRem.unique {g n a r s : Nat} (hg : Degree16 g) (hr : IsRem g n a r)
    (hs : IsRem g n a s) : r = s := by
  obtain ⟨hr, p, rfl⟩ := hr
  obtain ⟨hs, q, e⟩ := hs
  have e' : mul g n (p ^^^ q) = r ^^^ s := by
    rw [mul_xor]
    apply Nat.eq_of_testBit_eq
    intro j
    have := congrArg (·.testBit j) e
    simp only [Nat.testBit_xor] at this ⊢
    revert this
    cases (mul g n p).testBit j <;> cases (mul g n q).testBit j <;> cases r.testBit j <;>
      cases s.testBit j <;> simp
  have z := mul_eq_zero hg (p ^^^ q) n (e' ▸ Nat.xor_lt_two_pow hr hs)
  rw [e'] at z
  calc r = (r ^^^ s) ^^^ s := (xor_cancel r s).symm
    _ = s := by rw [z, Nat.zero_xor]

theorem mul_congr (g : Nat) {p q : Nat} :
    ∀ n, (∀ i, i < n → p.testBit i = q.testBit i) → mul g n p = mul g n q
  | 0, _ => rfl
  | n + 1, h => by
    rw [mul, mul, mul_congr g n fun i hi => h i (by omega), h n (by omega)]

/-- `rem` returns the remainder. -/
theorem rem_isRem {g : Nat} (hg : Degree16 g) :
    ∀ n a, a < 2 ^ (n + 16) → IsRem g n a (rem g n a)
  | 0, a, h => ⟨by simpa [rem] using h, 0, by simp [mul, rem]⟩
  | n + 1, a, h => by
    have low : (if a.testBit (n + 16) then a ^^^ (g <<< n) else a) < 2 ^ (n + 16) := by
      apply lt_of_high_bits
      intro j hj
      rcases Nat.eq_or_lt_of_le hj with rfl | hj
      · split
        · next hb => rw [Nat.testBit_xor, hb, shift_testBit_top hg]; rfl
        · next hb => simpa using hb
      · have ha : a.testBit j = false := Nat.testBit_lt_two_pow
          (Nat.lt_of_lt_of_le h (Nat.pow_le_pow_right (by decide) (by omega)))
        split
        · rw [Nat.testBit_xor, ha, shift_testBit_high hg.1 hj]; rfl
        · exact ha
    obtain ⟨hr, q, hq⟩ := rem_isRem hg n _ low
    refine ⟨hr, q % 2 ^ n ^^^ (if a.testBit (n + 16) then 2 ^ n else 0), ?_⟩
    have top : (q % 2 ^ n ^^^ (if a.testBit (n + 16) then 2 ^ n else 0)).testBit n =
        a.testBit (n + 16) := by
      rw [Nat.testBit_xor, Nat.testBit_mod_two_pow]
      cases a.testBit (n + 16) <;> simp
    have below : mul g n (q % 2 ^ n ^^^ (if a.testBit (n + 16) then 2 ^ n else 0)) =
        mul g n q := by
      apply mul_congr
      intro i hi
      rw [Nat.testBit_xor, Nat.testBit_mod_two_pow]
      split <;> simp [hi, Nat.testBit_two_pow_of_ne (show n ≠ i by omega)]
    rw [mul, top, below, rem]
    generalize rem g n _ = r at hq ⊢
    split at hq
    · next hb =>
      rw [ite_eq_left hb, Nat.xor_assoc, Nat.xor_comm (g <<< n), ← Nat.xor_assoc, ← hq, xor_cancel]
    · next hb => rw [ite_eq_right hb, Nat.xor_zero, ← hq]

/-- The remainder of a sum is the sum of the remainders. -/
theorem rem_xor (g : Nat) : ∀ n a b, rem g n (a ^^^ b) = rem g n a ^^^ rem g n b
  | 0, _, _ => rfl
  | n + 1, a, b => by
    simp only [rem, ← rem_xor g n, ite_xor_left, Nat.testBit_xor, ite_xor_bool]
    congr 1
    ac_rfl

end RakkanFormal
