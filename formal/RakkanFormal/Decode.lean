import RakkanFormal.Packet

/-!
# Correction of up to `t` wrong bits

`Within c t r id` is the definition: the packet of `id` is at most `t` bits from the read word
`r`. `decode` is a procedure for it, and `decode_eq_some` and `decode_eq_none` say that it
answers with an ID exactly when that ID is the only one within `t` bits.

`decode` is deliberately not the decoder of `rakkan-detect`, which looks up syndromes in a table
of the error patterns of all 64 bits. It tries the IDs that differ from the read ID bits in at
most `t` bits and measures the distance of each packet. It has no reliabilities `|z_k|`, so it
answers `none` where two IDs are possible, and the Rust decoder may choose one of them. With
`2 * t` below the minimum distance there is at most one (`within_unique`).
-/

namespace RakkanFormal

/-- The packet of `id` is at most `t` bits from `r`. -/
def Within (c : Code) (t : Nat) (r : BitVec 64) (id : BitVec 32) : Prop :=
  dist r (packet c id) ≤ t

instance (c : Code) (t : Nat) (r : BitVec 64) (id : BitVec 32) : Decidable (Within c t r id) :=
  inferInstanceAs (Decidable (_ ≤ _))

/-- Two different packets differ in at least `d` bits. -/
def MinDist (c : Code) (d : Nat) : Prop :=
  ∀ a b, a ≠ b → d ≤ dist (packet c a) (packet c b)

/-- The IDs whose packet is at most `t` bits from `r`. -/
def candidates (c : Code) (t : Nat) (r : BitVec 64) : List (BitVec 32) :=
  ((patterns 32 t).map (idOf r ^^^ ·)).filter fun id => Within c t r id

/-- The ID within `t` bits of `r`, if there is exactly one. -/
def decode (c : Code) (t : Nat) (r : BitVec 64) : Option (BitVec 32) :=
  match candidates c t r with
  | [] => none
  | id :: rest => if rest.all (· == id) then some id else none

/-! ## The procedure and the definition -/

theorem weight_idOf_le (w : BitVec 64) : weight (idOf w) ≤ weight w := by
  have e : w = (w.extractLsb' 48 16 ++ idOf w ++ w.extractLsb' 0 16 : BitVec 64) := by
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    simp only [idOf, BitVec.getLsbD_append, BitVec.getLsbD_extractLsb']
    split
    · simp [*]
    · split
      · simp [*, show 16 + (i - 16) = i by omega]
      · simp [show i - 16 - 32 < 16 by omega, show 48 + (i - 16 - 32) = i by omega]
  have : weight w = weight (w.extractLsb' 48 16) + weight (idOf w) +
      weight (w.extractLsb' 0 16) := by
    rw [← weight_append, ← weight_append, ← e]
  omega

theorem mem_candidates {c : Code} {t : Nat} {r : BitVec 64} {id : BitVec 32} :
    id ∈ candidates c t r ↔ Within c t r id := by
  constructor
  · intro h
    simpa using (List.mem_filter.1 h).2
  · intro h
    refine List.mem_filter.2 ⟨List.mem_map.2 ⟨idOf r ^^^ id, ?_, ?_⟩, by simpa using h⟩
    · apply mem_patterns
      refine Nat.le_trans ?_ h
      have : idOf r ^^^ id = idOf (r ^^^ packet c id) := by
        conv => lhs; rw [← idOf_packet c id]
        apply BitVec.eq_of_getLsbD_eq
        intro i hi
        simp [idOf, hi]
      rw [this]
      exact weight_idOf_le _
    · rw [← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor]

/-- `decode` answers `id` exactly when `id` is the only ID within `t` bits. -/
theorem decode_eq_some {c : Code} {t : Nat} {r : BitVec 64} {id : BitVec 32} :
    decode c t r = some id ↔ Within c t r id ∧ ∀ id', Within c t r id' → id' = id := by
  simp only [← mem_candidates, decode]
  cases candidates c t r with
  | nil => simp
  | cons a l =>
    dsimp only
    by_cases h : l.all (· == a) = true
    · rw [ite_eq_left h]
      simp only [List.all_eq_true, beq_iff_eq] at h
      constructor
      · rintro ⟨⟩
        exact ⟨List.mem_cons_self, fun x hx => (List.mem_cons.1 hx).elim (·) (h x)⟩
      · intro ⟨_, u⟩
        rw [u a List.mem_cons_self]
    · rw [ite_eq_right h]
      constructor
      · intro h; cases h
      · intro ⟨_, u⟩
        refine absurd ?_ h
        simp only [List.all_eq_true, beq_iff_eq]
        intro x hx
        rw [u x (List.mem_cons_of_mem _ hx), u a List.mem_cons_self]

/-- `decode` answers `none` exactly when no ID, or more than one, is within `t` bits. -/
theorem decode_eq_none {c : Code} {t : Nat} {r : BitVec 64} :
    decode c t r = none ↔
      (∀ id, ¬ Within c t r id) ∨ ∃ a b, a ≠ b ∧ Within c t r a ∧ Within c t r b := by
  constructor
  · intro h
    by_cases e : ∃ a, Within c t r a
    · obtain ⟨a, ha⟩ := e
      right
      refine Classical.byContradiction fun n => ?_
      have : decode c t r = some a := decode_eq_some.2 ⟨ha, fun b hb =>
        Classical.byContradiction fun ne => n ⟨b, a, ne, hb, ha⟩⟩
      rw [h] at this
      cases this
    · exact .inl fun a ha => e ⟨a, ha⟩
  · intro h
    cases e : decode c t r with
    | none => rfl
    | some id =>
      obtain ⟨hi, u⟩ := decode_eq_some.1 e
      rcases h with h | ⟨a, b, ne, ha, hb⟩
      · exact absurd hi (h id)
      · exact absurd ((u a ha).trans (u b hb).symm) ne

/-! ## The minimum distance and what it gives -/

theorem dist_packet (c : Code) (a b : BitVec 32) :
    dist (packet c a) (packet c b) = weight (packet c (a ^^^ b) ^^^ packet c 0) := by
  rw [packet_xor, xor_xor_self]; rfl

/-- The distances between two different packets are the weights of the differences between the
packet of a nonzero ID and that of 0. -/
theorem distances_eq_weights (c : Code) (d : Nat) :
    (∃ a b, a ≠ b ∧ dist (packet c a) (packet c b) = d) ↔
      ∃ e, e ≠ 0 ∧ weight (packet c e ^^^ packet c 0) = d := by
  constructor
  · rintro ⟨a, b, ne, h⟩
    exact ⟨a ^^^ b, fun z => ne (BitVec.xor_eq_zero_iff.1 z), by rw [← dist_packet, h]⟩
  · rintro ⟨e, ne, h⟩
    exact ⟨e, 0, ne, h⟩

/-- So the least distance is the least weight of a nonzero difference. -/
theorem minDist_iff (c : Code) (d : Nat) :
    MinDist c d ↔ ∀ e, e ≠ 0 → d ≤ weight (packet c e ^^^ packet c 0) := by
  constructor
  · intro h e ne
    exact h e 0 ne
  · intro h a b ne
    rw [dist_packet]
    exact h _ fun z => ne (BitVec.xor_eq_zero_iff.1 z)

/-- If the packets are at least `d` bits apart, two IDs cannot both be near `r`. -/
theorem MinDist.eq_of_near {c : Code} {d : Nat} (hd : MinDist c d) {r : BitVec 64}
    {a b : BitVec 32} (h : dist r (packet c a) + dist r (packet c b) < d) : a = b :=
  Classical.byContradiction fun ne => by
    have h1 := hd a b ne
    have h2 := dist_triangle (packet c a) r (packet c b)
    rw [dist_comm (packet c a) r] at h2
    omega

theorem within_unique {c : Code} {d t : Nat} (hd : MinDist c d) (ht : 2 * t < d)
    {r : BitVec 64} {a b : BitVec 32} (ha : Within c t r a) (hb : Within c t r b) : a = b :=
  hd.eq_of_near (r := r) (by unfold Within at ha hb; omega)

/-- At most `t` wrong bits, with `2 * t < d`: the embedded ID is read. -/
theorem decode_corrects {c : Code} {d t : Nat} (hd : MinDist c d) (ht : 2 * t < d)
    {r : BitVec 64} {id : BitVec 32} (h : dist r (packet c id) ≤ t) :
    decode c t r = some id :=
  decode_eq_some.2 ⟨h, fun _ h' => within_unique hd ht h' h⟩

/-- At most `d - 1 - t` wrong bits: no other ID is read. -/
theorem decode_never_another {c : Code} {d t : Nat} (hd : MinDist c d)
    {r : BitVec 64} {id id' : BitVec 32} (h : dist r (packet c id) + t < d)
    (h' : decode c t r = some id') : id' = id := by
  have w : dist r (packet c id') ≤ t := (decode_eq_some.1 h').1
  exact hd.eq_of_near (r := r) (by omega)

/-- More than `t` and at most `d - 1 - t` wrong bits: nothing is read. -/
theorem decode_rejects {c : Code} {d t : Nat} (hd : MinDist c d)
    {r : BitVec 64} {id : BitVec 32} (h1 : t < dist r (packet c id))
    (h2 : dist r (packet c id) + t < d) : decode c t r = none := by
  cases e : decode c t r with
  | none => rfl
  | some id' =>
    have w : dist r (packet c id') ≤ t := (decode_eq_some.1 e).1
    rw [decode_never_another hd h2 e] at w
    omega

end RakkanFormal
