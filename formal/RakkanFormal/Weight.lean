/-!
# Hamming weight and distance, and the words of small weight
-/

namespace RakkanFormal

/-- The number of bits of `x` that are 1. -/
def weight (x : BitVec n) : Nat := (List.range n).countP x.getLsbD

/-- The Hamming distance: the number of bits in which `x` and `y` differ. -/
def dist (x y : BitVec n) : Nat := weight (x ^^^ y)

theorem dist_comm (x y : BitVec n) : dist x y = dist y x := by
  rw [dist, dist, BitVec.xor_comm]

theorem countP_xor_le (p q : Nat → Bool) : ∀ l : List Nat,
    l.countP (fun i => p i ^^ q i) ≤ l.countP p + l.countP q
  | [] => by simp
  | i :: l => by
    have := countP_xor_le p q l
    simp only [List.countP_cons]
    cases p i <;> cases q i <;> simp <;> omega

theorem weight_xor_le (x y : BitVec n) : weight (x ^^^ y) ≤ weight x + weight y := by
  have : (x ^^^ y).getLsbD = fun i => x.getLsbD i ^^ y.getLsbD i := by
    funext i; exact BitVec.getLsbD_xor
  rw [weight, this]
  exact countP_xor_le ..

theorem dist_triangle (x y z : BitVec n) : dist x z ≤ dist x y + dist y z := by
  have : x ^^^ z = (x ^^^ y) ^^^ (y ^^^ z) := by
    rw [show (x ^^^ y) ^^^ (y ^^^ z) = (x ^^^ z) ^^^ (y ^^^ y) by ac_rfl, BitVec.xor_self,
      BitVec.xor_zero]
  rw [dist, this]
  exact weight_xor_le ..

theorem weight_append (x : BitVec m) (y : BitVec n) :
    weight (x ++ y) = weight x + weight y := by
  have r : List.range (m + n) = List.range n ++ (List.range m).map (n + ·) := by
    rw [Nat.add_comm, List.range_add]
  rw [weight, r, List.countP_append, List.countP_map, Nat.add_comm]
  congr 1
  · apply List.countP_congr
    intro i _
    simp [BitVec.getLsbD_append]
  · apply List.countP_congr
    intro i hi
    simp [BitVec.getLsbD_append, List.mem_range.1 hi]

/-- Removing the highest possible bit of a word. -/
theorem clear_top {x : BitVec n} {m : Nat} (hm : m < n) (hb : x.getLsbD m = true)
    (hx : ∀ i, m + 1 ≤ i → x.getLsbD i = false) :
    ∀ i, m ≤ i → (x ^^^ BitVec.twoPow n m).getLsbD i = false := by
  intro i hi
  rw [BitVec.getLsbD_xor, BitVec.getLsbD_twoPow]
  rcases Nat.eq_or_lt_of_le hi with rfl | h
  · simp [hb, hm]
  · simp [hx i h, show m ≠ i by omega]

/-- The words whose bits from `m` on are 0 and of which at most `t` bits are 1. -/
def patternsBelow (n : Nat) : Nat → Nat → List (BitVec n)
  | 0, _ => [0]
  | _ + 1, 0 => [0]
  | m + 1, t + 1 =>
    patternsBelow n m (t + 1) ++ (patternsBelow n m t).map (· ^^^ BitVec.twoPow n m)

/-- The words of weight at most `t`. -/
def patterns (n t : Nat) : List (BitVec n) := patternsBelow n n t

theorem xor_xor_self (x y : BitVec n) : (x ^^^ y) ^^^ y = x := by
  rw [BitVec.xor_assoc, BitVec.xor_self, BitVec.xor_zero]

theorem mem_patternsBelow {x : BitVec n} : ∀ m t, m ≤ n →
    (∀ i, m ≤ i → x.getLsbD i = false) → (List.range m).countP x.getLsbD ≤ t →
    x ∈ patternsBelow n m t
  | 0, _, _, h, _ => by
    have : x = 0 := BitVec.eq_of_getLsbD_eq fun i _ => by simp [h i (Nat.zero_le i)]
    simp [patternsBelow, this]
  | m + 1, 0, _, h, hc => by
    have : x = 0 := BitVec.eq_of_getLsbD_eq fun i _ => by
      rcases Nat.lt_or_ge i (m + 1) with hi | hi
      · have := List.countP_eq_zero.1 (Nat.le_zero.1 hc) i (List.mem_range.2 hi)
        simpa using this
      · simp [h i hi]
    simp [patternsBelow, this]
  | m + 1, t + 1, hm, h, hc => by
    rw [List.range_succ, List.countP_append] at hc
    rw [patternsBelow, List.mem_append]
    by_cases hb : x.getLsbD m = true
    · right
      refine List.mem_map.2 ⟨x ^^^ BitVec.twoPow n m, ?_, xor_xor_self ..⟩
      refine mem_patternsBelow m t (by omega) (clear_top (by omega) hb h) ?_
      have same : (List.range m).countP (x ^^^ BitVec.twoPow n m).getLsbD =
          (List.range m).countP x.getLsbD := by
        apply List.countP_congr
        intro i hi
        have := List.mem_range.1 hi
        rw [BitVec.getLsbD_xor, BitVec.getLsbD_twoPow]
        simp [show m ≠ i by omega]
      rw [same]
      simp [hb] at hc
      omega
    · left
      refine mem_patternsBelow m (t + 1) (by omega) (fun i hi => ?_) (by omega)
      rcases Nat.eq_or_lt_of_le hi with rfl | hi
      · simpa using hb
      · exact h i hi

/-- Every word of weight at most `t` is in `patterns n t`. -/
theorem mem_patterns {x : BitVec n} {t : Nat} (h : weight x ≤ t) : x ∈ patterns n t :=
  mem_patternsBelow n t (Nat.le_refl n) (fun i hi => BitVec.getLsbD_of_ge x i hi) h

/-- Two additive functions that agree on the words with one bit are equal. -/
theorem additive_ext {f g : BitVec n → BitVec k}
    (hf : ∀ a b, f (a ^^^ b) = f a ^^^ f b) (hg : ∀ a b, g (a ^^^ b) = g a ^^^ g b)
    (h : ∀ i, i < n → f (BitVec.twoPow n i) = g (BitVec.twoPow n i)) (x : BitVec n) :
    f x = g x := by
  have zero {f : BitVec n → BitVec k} (hf : ∀ a b, f (a ^^^ b) = f a ^^^ f b) : f 0 = 0 := by
    have := hf 0 0
    rwa [BitVec.xor_self, BitVec.xor_self] at this
  suffices ∀ m, m ≤ n → ∀ x : BitVec n, (∀ i, m ≤ i → x.getLsbD i = false) → f x = g x from
    this n (Nat.le_refl n) x fun i hi => BitVec.getLsbD_of_ge x i hi
  intro m
  induction m with
  | zero =>
    intro _ x hx
    have : x = 0 := BitVec.eq_of_getLsbD_eq fun i _ => by simp [hx i (Nat.zero_le i)]
    rw [this, zero hf, zero hg]
  | succ m ih =>
    intro hm x hx
    by_cases hb : x.getLsbD m = true
    · have := ih (by omega) _ (clear_top (by omega) hb hx)
      rw [← xor_xor_self x (BitVec.twoPow n m), hf, hg, this, h m (by omega)]
    · refine ih (by omega) x fun i hi => ?_
      rcases Nat.eq_or_lt_of_le hi with rfl | hi
      · simpa using hb
      · exact hx i hi

end RakkanFormal
