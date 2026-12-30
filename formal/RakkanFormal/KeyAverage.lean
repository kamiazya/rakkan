import RakkanFormal.Chips

/-!
# How many keys read an unmarked word as a mark

Section 16 of `docs/reference/specification.md`, "The fair-coin bound is an average over keys". On
an unmarked image a hypothesis reads `w ^^^ g`: the word `w` of the image content, which does not
depend on the key, and the 64 chips `g` of the key. It passes when a packet is at most `t` bits
away (`Passes`). The theorems fix `w` and count the keys that pass, for two sets of keys:

- all `2^64` chip words: `uniform_passes`, exactly `2^32` (`t = 0`) and `65 * 2^32` (`t = 1`),
  whatever `w` is;
- the chips of the `2^32` seeds: `parity_seeds`, where the number depends on `w`: 0 or 2 (`t = 0`),
  62 or 68 (`t = 1`); `plain_seeds`, always 1 and 65.

`Count P n` says that exactly `n` values satisfy `P`. An average over keys is such a number divided
by that of all keys; the theorems compare the numbers. No theorem says which words `w` real
images have, and for one key there is no bound (`every_key_passes`).
-/

namespace RakkanFormal

/-! ## Counting -/

/-- Exactly `n` values satisfy `P`: there is a list of them, complete, without repetition and of
length `n`. -/
def Count (P : α → Prop) (n : Nat) : Prop :=
  ∃ l : List α, l.Nodup ∧ (∀ x, x ∈ l ↔ P x) ∧ l.length = n

/-- At most `n` values satisfy `P`. -/
def CountLe (P : α → Prop) (n : Nat) : Prop := ∃ m, m ≤ n ∧ Count P m

/-- There is only one such number. -/
theorem Count.unique {P : α → Prop} {m n : Nat} (hm : Count P m) (hn : Count P n) : m = n := by
  obtain ⟨k, dk, hk, rfl⟩ := hm
  obtain ⟨l, dl, hl, rfl⟩ := hn
  exact Nat.le_antisymm
    (List.Nodup.length_le_of_subset dk fun x hx => (hl x).2 ((hk x).1 hx))
    (List.Nodup.length_le_of_subset dl fun x hx => (hk x).2 ((hl x).1 hx))

/-- Values that satisfy `P` and another condition are not more. -/
theorem Count.and {P : α → Prop} {n : Nat} (h : Count P n) (Q : α → Prop) :
    CountLe (fun x => Q x ∧ P x) n := by
  classical
  obtain ⟨l, d, hl, rfl⟩ := h
  exact ⟨_, List.length_filter_le (fun x => decide (Q x)) l, _, d.filter _,
    fun x => by simp [hl, and_comm], rfl⟩

/-- The union bound: if each `P i` holds for at most `n` values, some `P i` with `i` in `is` holds
for at most `is.length * n`, however the `P i` are related. -/
theorem countLe_exists {P : ι → α → Prop} {n : Nat} (h : ∀ i, CountLe (P i) n) :
    ∀ is : List ι, CountLe (fun x => ∃ i, i ∈ is ∧ P i x) (is.length * n)
  | [] => ⟨0, Nat.zero_le _, [], List.nodup_nil, by simp, rfl⟩
  | i :: is => by
    classical
    obtain ⟨_, hk, k, dk, mk, rfl⟩ := h i
    obtain ⟨_, hl, l, dl, ml, rfl⟩ := countLe_exists h is
    refine ⟨_, ?_, k ++ l.filter (fun x => decide (x ∉ k)), ?_, ?_, rfl⟩
    · have := List.length_filter_le (fun x => decide (x ∉ k)) l
      rw [List.length_append, List.length_cons, Nat.succ_mul]
      omega
    · refine List.nodup_append.2 ⟨dk, dl.filter _, fun a ha b hb e => ?_⟩
      subst e
      simp [ha] at hb
    · intro x
      by_cases hx : x ∈ k
      · exact ⟨fun _ => ⟨i, List.mem_cons_self, (mk x).1 hx⟩, fun _ => List.mem_append_left _ hx⟩
      · have : ¬ P i x := fun hp => hx ((mk x).2 hp)
        simp [hx, ml, this]

/-- A list without repetition of all words of `n` bits. -/
theorem all_words (n : Nat) : Count (fun _ : BitVec n => True) (2 ^ n) :=
  ⟨(List.finRange (2 ^ n)).map BitVec.ofFin,
    List.pairwise_map.2 ((List.nodup_finRange _).imp fun ne e => ne (congrArg BitVec.toFin e)),
    fun x => by simp, by simp⟩

/-! ## Passing -/

/-- Under the chips `g`, a hypothesis whose content word is `w` passes: some packet is at most `t`
bits from the read word `w ^^^ g`. -/
def Passes (c : Code) (t : Nat) (w g : BitVec 64) : Prop := ∃ id, Within c t (w ^^^ g) id

/-- Below half the minimum distance, a hypothesis passes exactly when `decode` answers an ID. -/
theorem passes_iff_decode {c : Code} {d t : Nat} (hd : MinDist c d) (ht : 2 * t < d)
    {w g : BitVec 64} : Passes c t w g ↔ ∃ id, decode c t (w ^^^ g) = some id :=
  ⟨fun ⟨id, h⟩ => ⟨id, decode_corrects hd ht h⟩, fun ⟨id, h⟩ => ⟨id, (decode_eq_some.1 h).1⟩⟩

/-- No bound holds for a single key: whatever its chips, some content always passes, at every
radius and as any ID. -/
theorem every_key_passes (c : Code) (g : BitVec 64) (id : BitVec 32) :
    ∃ w, ∀ t, Within c t (w ^^^ g) id :=
  ⟨packet c id ^^^ g, fun t => by
    rw [xor_xor_self, Within, dist, BitVec.xor_self, show weight (0#64) = 0 by decide]
    exact Nat.zero_le t⟩

theorem weight_twoPow_le (n m : Nat) : weight (BitVec.twoPow n m) ≤ 1 := by
  refine Nat.le_trans (List.countP_mono_left (q := (· == m)) fun i _ h => ?_)
    (List.nodup_iff_count.1 List.nodup_range m)
  simp only [BitVec.getLsbD_twoPow, Bool.and_eq_true, decide_eq_true_eq] at h
  simp [h.2]

/-- `patterns n t` has only words of weight at most `t`; `mem_patterns` says that it has all. -/
theorem weight_le_of_mem_patterns {x : BitVec n} {t : Nat} (h : x ∈ patterns n t) :
    weight x ≤ t := by
  have zero {x : BitVec n} (h : x ∈ [(0 : BitVec n)]) (t : Nat) : weight x ≤ t := by
    rw [List.mem_singleton.1 h, weight, List.countP_eq_zero.2 (by simp)]
    exact Nat.zero_le t
  suffices ∀ m t (x : BitVec n), x ∈ patternsBelow n m t → weight x ≤ t from this n t x h
  intro m
  induction m with
  | zero => exact fun t x h => zero h t
  | succ m ih =>
    intro t x h
    cases t with
    | zero => exact zero h 0
    | succ t =>
      rcases List.mem_append.1 h with h | h
      · exact ih _ _ h
      · obtain ⟨y, hy, rfl⟩ := List.mem_map.1 h
        have := weight_xor_le y (BitVec.twoPow n m)
        have := ih _ _ hy
        have := weight_twoPow_le n m
        omega

/-- The error patterns of the levels, none (`t = 0`) or at most one wrong bit (`t = 1`): each
occurs once, and there are 1 and 65. -/
theorem patterns_exact : ∀ t, t ≤ 1 →
    (patterns 64 t).Nodup ∧ (patterns 64 t).length = 1 + 64 * t := by decide +kernel

theorem passes_iff_pattern {c : Code} {t : Nat} {w g : BitVec 64} :
    Passes c t w g ↔ ∃ e, e ∈ patterns 64 t ∧ ∃ id, w ^^^ g ^^^ e = packet c id := by
  constructor
  · intro ⟨id, h⟩
    exact ⟨_, mem_patterns h, id, by rw [← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor]⟩
  · intro ⟨e, he, id, h⟩
    refine ⟨id, ?_⟩
    have : w ^^^ g ^^^ packet c id = e := by
      rw [← h, ← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor]
    rw [Within, dist, this]
    exact weight_le_of_mem_patterns he

/-- Both codes have distance at least 4, so with `t ≤ 1` a read word determines the ID and the
error pattern. -/
theorem pattern_unique {c : Code} {t : Nat} (ht : t ≤ 1) {r e e' : BitVec 64} {a b : BitVec 32}
    (he : e ∈ patterns 64 t) (he' : e' ∈ patterns 64 t)
    (h : r ^^^ e = packet c a) (h' : r ^^^ e' = packet c b) : a = b ∧ e = e' := by
  have dist4 : MinDist c 4 := by
    cases c
    · exact plain_minDist
    · exact fun a b ne => Nat.le_trans (by decide) (parity_minDist a b ne)
  have near {e id} (he : e ∈ patterns 64 t) (h : r ^^^ e = packet c id) : Within c t r id := by
    rw [Within, dist, ← h, ← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor]
    exact weight_le_of_mem_patterns he
  have ab := within_unique dist4 (by omega) (near he h) (near he' h')
  exact ⟨ab, (BitVec.xor_right_inj _).1 (h.trans ((congrArg _ ab).trans h'.symm))⟩

/-! ## All chip words -/

/-- Of the `2^64` chip words, exactly `2^32 * (1 + 64 * t)` pass, for every content `w`: one for
each ID and each error pattern. For `t = 0` and `t = 1` this is `2^32` and `65 * 2^32`. -/
theorem uniform_passes (c : Code) {t : Nat} (ht : t ≤ 1) (w : BitVec 64) :
    Count (Passes c t w) (2 ^ 32 * (1 + 64 * t)) := by
  obtain ⟨ids, dids, mids, lids⟩ := all_words 32
  obtain ⟨dp, lp⟩ := patterns_exact t ht
  have back (x e : BitVec 64) : w ^^^ (w ^^^ x ^^^ e) ^^^ e = x := by
    calc w ^^^ (w ^^^ x ^^^ e) ^^^ e = (w ^^^ w) ^^^ x ^^^ (e ^^^ e) := by ac_rfl
      _ = x := by simp
  refine ⟨ids.flatMap fun id => (patterns 64 t).map fun e => w ^^^ packet c id ^^^ e, ?_, ?_, ?_⟩
  · refine List.pairwise_flatMap.2 ⟨fun id _ => List.pairwise_map.2 (dp.imp fun ne h => ?_),
      dids.imp fun {id id'} ne g hg g' hg' h => ?_⟩
    · exact ne ((BitVec.xor_right_inj _).1 h)
    · obtain ⟨e, he, rfl⟩ := List.mem_map.1 hg
      obtain ⟨e', he', rfl⟩ := List.mem_map.1 hg'
      have b := back (packet c id') e'
      rw [← h] at b
      exact ne (pattern_unique ht he he' (back (packet c id) e) b).1
  · intro g
    rw [passes_iff_pattern, List.mem_flatMap]
    constructor
    · intro ⟨id, _, h⟩
      obtain ⟨e, he, rfl⟩ := List.mem_map.1 h
      exact ⟨e, he, id, back (packet c id) e⟩
    · intro ⟨e, he, id, h⟩
      refine ⟨id, (mids id).2 trivial, List.mem_map.2 ⟨e, he, ?_⟩⟩
      rw [← h]
      calc w ^^^ (w ^^^ g ^^^ e) ^^^ e = (w ^^^ w) ^^^ g ^^^ (e ^^^ e) := by ac_rfl
        _ = g := by simp
  · rw [List.length_flatMap]
    simp only [List.length_map, List.map_const', List.sum_replicate_nat, lids, lp]

/-- For the content words `ws` of all hypotheses, the same whatever the key, some hypothesis passes
for at most `ws.length * (2^32 * (1 + 64 * t))` chip words, however the words are related. -/
theorem uniform_passes_any (c : Code) {t : Nat} (ht : t ≤ 1) (ws : List (BitVec 64)) :
    CountLe (fun g => ∃ w, w ∈ ws ∧ Passes c t w g) (ws.length * (2 ^ 32 * (1 + 64 * t))) :=
  countLe_exists (fun w => ⟨_, Nat.le_refl _, uniform_passes c ht w⟩) ws

/-! ## The syndrome -/

/-- The head and CRC bits in which `r` differs from the packet of its ID bits. -/
def syndrome (c : Code) (r : BitVec 64) : BitVec 32 :=
  let d := r ^^^ packet c (idOf r)
  d.extractLsb' 48 16 ++ d.extractLsb' 0 16

theorem idOf_xor (a b : BitVec 64) : idOf (a ^^^ b) = idOf a ^^^ idOf b := BitVec.extractLsb'_xor

/-- The syndrome is 0 exactly for the packets. -/
theorem syndrome_eq_zero {c : Code} {r : BitVec 64} :
    syndrome c r = 0 ↔ ∃ id, r = packet c id := by
  constructor
  · intro h
    refine ⟨idOf r, BitVec.xor_eq_zero_iff.1 (BitVec.eq_of_getLsbD_eq fun i hi => ?_)⟩
    have mid : idOf (r ^^^ packet c (idOf r)) = 0 := by
      rw [idOf_xor, idOf_packet, BitVec.xor_self]; rfl
    simp only [syndrome] at h
    generalize r ^^^ packet c (idOf r) = d at h mid ⊢
    have hs := fun j => congrArg (·.getLsbD j) h
    have hm := fun j => congrArg (·.getLsbD j) mid
    simp only [idOf, BitVec.getLsbD_append, BitVec.getLsbD_extractLsb'] at hs hm
    by_cases h1 : i < 16
    · simpa [h1] using hs i
    · by_cases h2 : i < 48
      · simpa [show i - 16 < 32 by omega, show 16 + (i - 16) = i by omega] using hm (i - 16)
      · simpa [show ¬ i - 32 < 16 by omega, show i - 32 - 16 < 16 by omega,
          show 48 + (i - 32 - 16) = i by omega] using hs (i - 32)
  · rintro ⟨id, rfl⟩
    simp [syndrome, idOf_packet]

/-- The linear part of the syndrome. -/
def synLin (c : Code) (x : BitVec 64) : BitVec 32 := syndrome c x ^^^ syndrome c 0

theorem syndrome_xor (c : Code) (a b : BitVec 64) :
    syndrome c (a ^^^ b) = syndrome c a ^^^ synLin c b := by
  have e : a ^^^ b ^^^ packet c (idOf (a ^^^ b)) = (a ^^^ packet c (idOf a)) ^^^
      ((b ^^^ packet c (idOf b)) ^^^ (0 ^^^ packet c (idOf 0))) := by
    rw [idOf_xor, packet_xor, show idOf 0 = 0 from rfl, zero_xor_left]
    ac_rfl
  simp only [synLin, syndrome, e, BitVec.extractLsb'_xor, append_xor]

theorem synLin_xor (c : Code) (a b : BitVec 64) :
    synLin c (a ^^^ b) = synLin c a ^^^ synLin c b := by
  rw [synLin, syndrome_xor]
  show _ = (syndrome c a ^^^ syndrome c 0) ^^^ synLin c b
  ac_rfl

/-- The linear part of the syndrome of a seed's chips. -/
def seedSyndrome (c : Code) (s : BitVec 32) : BitVec 32 := synLin c (chips s)

theorem seedSyndrome_xor (c : Code) (a b : BitVec 32) :
    seedSyndrome c (a ^^^ b) = seedSyndrome c a ^^^ seedSyndrome c b := by
  rw [seedSyndrome, chips_xor, synLin_xor]; rfl

/-- A seed passes for `w` exactly when it cancels the syndrome of `w` with some error pattern. -/
theorem seed_passes_iff {c : Code} {t : Nat} {w : BitVec 64} {s : BitVec 32} :
    Passes c t w (chips s) ↔
      ∃ e, e ∈ patterns 64 t ∧ seedSyndrome c s = syndrome c (w ^^^ e) := by
  rw [passes_iff_pattern]
  have (e : BitVec 64) : (∃ id, w ^^^ chips s ^^^ e = packet c id) ↔
      seedSyndrome c s = syndrome c (w ^^^ e) := by
    rw [← syndrome_eq_zero, show w ^^^ chips s ^^^ e = w ^^^ e ^^^ chips s by ac_rfl,
      syndrome_xor]
    exact BitVec.xor_eq_zero_iff.trans eq_comm
  simp only [this]

/-- If `sols y` lists the seeds of syndrome `y`, the passing seeds are those of all patterns. -/
theorem count_seeds {c : Code} {t : Nat} (ht : t ≤ 1) (w : BitVec 64)
    {sols : BitVec 32 → List (BitVec 32)} (nodup : ∀ y, (sols y).Nodup)
    (mem : ∀ y s, s ∈ sols y ↔ seedSyndrome c s = y) :
    Count (fun s => Passes c t w (chips s))
      ((patterns 64 t).map fun e => (sols (syndrome c (w ^^^ e))).length).sum := by
  refine ⟨(patterns 64 t).flatMap fun e => sols (syndrome c (w ^^^ e)), ?_, fun s => ?_,
    List.length_flatMap⟩
  · refine List.pairwise_flatMap.2 ⟨fun _ _ => nodup _, ?_⟩
    refine (patterns_exact t ht).1.imp_of_mem fun {e e'} he he' ne s hs s' hs' h => ?_
    subst h
    have p {e} (hs : s ∈ sols (syndrome c (w ^^^ e))) :
        ∃ id, w ^^^ chips s ^^^ e = packet c id := by
      rw [← syndrome_eq_zero, show w ^^^ chips s ^^^ e = w ^^^ e ^^^ chips s by ac_rfl,
        syndrome_xor]
      exact BitVec.xor_eq_zero_iff.2 ((mem _ _).1 hs).symm
    obtain ⟨a, ha⟩ := p hs
    obtain ⟨b, hb⟩ := p hs'
    exact ne (pattern_unique ht he he' ha hb).2
  · simp only [List.mem_flatMap, mem, seed_passes_iff]

/-! ## The seeds, plain packets

`seedSyndrome .plain` has rank 32: each syndrome belongs to one seed. The table of the inverse was
computed outside Lean; the proof only uses that it passes the checks on the one-bit words. -/

def plainInverse : List (BitVec 32) :=
  [0x2ef602d0, 0xc9eaead3, 0x02a8d1eb, 0x24d40b51, 0x3c874a9e, 0xb376c3b1,
   0x25ec12c1, 0x7fce40ab, 0x908a3ec3, 0xcfdcb7bf, 0x52b21cba, 0x1b79d3f8,
   0x2f28aecb, 0x64cba5d3, 0xc2765dce, 0xc2f4939c, 0xb7cf2712, 0x18729cd4,
   0xc42732b5, 0x9e89ddb8, 0xf0274452, 0x0d0c0884, 0x21731d1a, 0xc4e1df77,
   0xec2f7165, 0x6c8fde34, 0x8ca38805, 0x673f8e84, 0xb9cfd406, 0x045f8351,
   0x728ef02b, 0xcf3b243b]

theorem plain_inverse_rows : ∀ i, i < 32 →
    sumAt plainInverse 0 (seedSyndrome .plain (BitVec.twoPow 32 i)) = BitVec.twoPow 32 i ∧
    seedSyndrome .plain (sumAt plainInverse 0 (BitVec.twoPow 32 i)) = BitVec.twoPow 32 i := by
  decide +kernel

theorem mem_plain_seeds (y s : BitVec 32) :
    s ∈ [sumAt plainInverse 0 y] ↔ seedSyndrome .plain s = y := by
  have left := additive_ext (f := fun s => sumAt plainInverse 0 (seedSyndrome .plain s))
    (g := fun s => s) (fun a b => by simp only [seedSyndrome_xor, sumAt_xor]) (fun _ _ => rfl)
    fun i hi => (plain_inverse_rows i hi).1
  have right := additive_ext (f := fun y => seedSyndrome .plain (sumAt plainInverse 0 y))
    (g := fun y => y) (fun a b => by simp only [seedSyndrome_xor, sumAt_xor]) (fun _ _ => rfl)
    fun i hi => (plain_inverse_rows i hi).2
  rw [List.mem_singleton]
  exact ⟨fun h => h ▸ right y, fun h => h ▸ (left s).symm⟩

/-- Plain packets: for every content `w`, exactly 1 (`t = 0`) or 65 (`t = 1`) of the `2^32` seeds
pass, the same share as of all chip words. -/
theorem plain_seeds {t : Nat} (ht : t ≤ 1) (w : BitVec 64) :
    Count (fun s => Passes .plain t w (chips s)) (1 + 64 * t) := by
  have := count_seeds (c := .plain) ht w (fun _ => List.pairwise_singleton _ _) mem_plain_seeds
  simpa [List.map_const', List.sum_replicate_nat, (patterns_exact t ht).2] using this

/-! ## The seeds, parity packets

`seedSyndrome .parity` has rank 31. Its kernel is `twin`, so the seeds of a syndrome are none or
two, `s` and `s ^^^ twin`. `parityInverse` finds one of them, the one whose bit 1 is 0, and
`gap y` is 0 exactly when there are any. As above, the proofs only use the checks. -/

def parityInverse : List (BitVec 32) :=
  [0x13001714, 0x2db16345, 0x00000000, 0x87a69575, 0xaa79d4d0, 0x4644bfe1,
   0x16931174, 0x61459921, 0x548f6551, 0xb96df31d, 0xe32f81e4, 0xf6d490b8,
   0xa2c5ccf8, 0xe4a46994, 0xbd93a27c, 0xde5ef771, 0xe7f121f5, 0xbfd8206c,
   0xd781986c, 0x3d98cf41, 0xcefcd1d1, 0x67b15b24, 0x542703c5, 0x64393395,
   0x0b3de4b0, 0x42dc53c5, 0x5e7b323c, 0x64309d5d, 0xda89e191, 0xb66b7e39,
   0x478699d9, 0xf6dd40b0]

/-- What is missing from `y` to the syndrome of a seed. -/
def gap (y : BitVec 32) : BitVec 32 := seedSyndrome .parity (sumAt parityInverse 0 y) ^^^ y

theorem gap_xor (a b : BitVec 32) : gap (a ^^^ b) = gap a ^^^ gap b := by
  simp only [gap, sumAt_xor, seedSyndrome_xor]
  ac_rfl

theorem parity_inverse_rows : ∀ i, i < 32 →
    sumAt parityInverse 0 (seedSyndrome .parity (BitVec.twoPow 32 i)) = BitVec.twoPow 32 i ^^^
      (if (BitVec.twoPow 32 i).getLsbD 1 then twin else 0) ∧
    gap (BitVec.twoPow 32 i) = if (gap (BitVec.twoPow 32 i)).getLsbD 2 then 4 else 0 := by
  decide +kernel

theorem seedSyndrome_zero : seedSyndrome .parity 0 = 0 := by decide +kernel

theorem seedSyndrome_twin : seedSyndrome .parity twin = 0 := by decide +kernel

theorem parity_inverse (s : BitVec 32) : sumAt parityInverse 0 (seedSyndrome .parity s) =
    s ^^^ (if s.getLsbD 1 then twin else 0) :=
  additive_ext (f := fun s => sumAt parityInverse 0 (seedSyndrome .parity s))
    (g := fun s => s ^^^ (if s.getLsbD 1 then twin else 0))
    (fun a b => by simp only [seedSyndrome_xor, sumAt_xor])
    (fun a b => by simp only [BitVec.getLsbD_xor, ite_xor_word]; ac_rfl)
    (fun i hi => (parity_inverse_rows i hi).1) s

/-- The gap has only two values. -/
theorem gap_values (y : BitVec 32) : gap y = 0 ∨ gap y = 4 := by
  have := additive_ext (f := gap) (g := fun y => if (gap y).getLsbD 2 then 4 else 0) gap_xor
    (fun a b => by simp only [gap_xor, BitVec.getLsbD_xor, ite_xor_word])
    (fun i hi => (parity_inverse_rows i hi).2) y
  rw [this]
  split <;> simp

/-- The seeds of syndrome `y`. -/
def paritySeeds (y : BitVec 32) : List (BitVec 32) :=
  if gap y = 0 then [sumAt parityInverse 0 y, sumAt parityInverse 0 y ^^^ twin] else []

theorem mem_parity_seeds (y s : BitVec 32) : s ∈ paritySeeds y ↔ seedSyndrome .parity s = y := by
  constructor
  · intro h
    rw [paritySeeds] at h
    split at h
    · next g =>
      have g := BitVec.xor_eq_zero_iff.1 g
      rcases List.mem_cons.1 h with rfl | h
      · exact g
      · rw [List.mem_singleton.1 h, seedSyndrome_xor, seedSyndrome_twin, xor_zero_right, g]
    · cases h
  · rintro rfl
    have inv := parity_inverse s
    have g : gap (seedSyndrome .parity s) = 0 := by
      rw [gap, inv, seedSyndrome_xor]
      split
      · rw [seedSyndrome_twin, xor_zero_right, BitVec.xor_self]; rfl
      · rw [seedSyndrome_zero, xor_zero_right, BitVec.xor_self]; rfl
    rw [paritySeeds, ite_eq_left g, inv]
    split
    · simp [xor_xor_self]
    · simp

theorem paritySeeds_nodup (y : BitVec 32) : (paritySeeds y).Nodup := by
  rw [paritySeeds]
  split
  · refine List.nodup_cons.2 ⟨fun h => ?_, List.pairwise_singleton _ _⟩
    have h := congrArg (sumAt parityInverse 0 y ^^^ ·) (List.mem_singleton.1 h)
    simp only [← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor] at h
    exact absurd h (by decide)
  · exact List.nodup_nil

/-- How many error patterns of weight at most 1 have each value of the gap. -/
theorem pattern_gaps :
    ((patterns 64 0).map fun e => (if gap (synLin .parity e) = 0 then 2 else 0)).sum = 2 ∧
    ((patterns 64 0).map fun e => (if 4 ^^^ gap (synLin .parity e) = 0 then 2 else 0)).sum = 0 ∧
    ((patterns 64 1).map fun e => (if gap (synLin .parity e) = 0 then 2 else 0)).sum = 68 ∧
    ((patterns 64 1).map fun e => (if 4 ^^^ gap (synLin .parity e) = 0 then 2 else 0)).sum = 62 := by
  decide +kernel

/-- Parity packets: how many of the `2^32` seeds pass for the content `w`, at `t = 0` and at
`t = 1`. The gap of the syndrome of `w` decides between two cases. -/
theorem parity_seeds_by_gap (w : BitVec 64) :
    (gap (syndrome .parity w) = 0 → Count (fun s => Passes .parity 0 w (chips s)) 2 ∧
      Count (fun s => Passes .parity 1 w (chips s)) 68) ∧
    (gap (syndrome .parity w) ≠ 0 → Count (fun s => Passes .parity 0 w (chips s)) 0 ∧
      Count (fun s => Passes .parity 1 w (chips s)) 62) := by
  have count {t : Nat} (ht : t ≤ 1) := count_seeds ht w paritySeeds_nodup mem_parity_seeds
  have len (e : BitVec 64) : (paritySeeds (syndrome .parity (w ^^^ e))).length =
      if gap (syndrome .parity w) ^^^ gap (synLin .parity e) = 0 then 2 else 0 := by
    rw [syndrome_xor, paritySeeds, gap_xor]
    split <;> rfl
  simp only [len] at count
  obtain ⟨a, b, c, d⟩ := pattern_gaps
  constructor
  · intro g
    simp only [g, zero_xor_left] at count
    exact ⟨(congrArg (Count _) a).mp (count (Nat.zero_le 1)),
      (congrArg (Count _) c).mp (count (Nat.le_refl 1))⟩
  · intro g
    simp only [(gap_values _).resolve_left g] at count
    exact ⟨(congrArg (Count _) b).mp (count (Nat.zero_le 1)),
      (congrArg (Count _) d).mp (count (Nat.le_refl 1))⟩

/-- Parity packets: for every content `w`, either 2 seeds pass at `t = 0` and 68 at `t = 1`, or none
and 62. -/
theorem parity_seeds (w : BitVec 64) :
    (Count (fun s => Passes .parity 0 w (chips s)) 2 ∧
      Count (fun s => Passes .parity 1 w (chips s)) 68) ∨
    (Count (fun s => Passes .parity 0 w (chips s)) 0 ∧
      Count (fun s => Passes .parity 1 w (chips s)) 62) := by
  by_cases g : gap (syndrome .parity w) = 0
  · exact .inl ((parity_seeds_by_gap w).1 g)
  · exact .inr ((parity_seeds_by_gap w).2 g)

/-- The first case occurs: the content 0. -/
theorem parity_seeds_high : Count (fun s => Passes .parity 0 0 (chips s)) 2 ∧
    Count (fun s => Passes .parity 1 0 (chips s)) 68 :=
  (parity_seeds_by_gap 0).1 (by decide +kernel)

/-- The second case occurs: the content whose only bit is payload bit 61. -/
theorem parity_seeds_low : Count (fun s => Passes .parity 0 4 (chips s)) 0 ∧
    Count (fun s => Passes .parity 1 4 (chips s)) 62 :=
  (parity_seeds_by_gap 4).2 (by decide +kernel)

/-! ## The usable seeds

xorshift32 cannot use the seed 0, so there are `2^32 - 1` keys. -/

theorem usable_seeds : Count (fun s : BitVec 32 => s ≠ 0) (2 ^ 32 - 1) := by
  obtain ⟨l, d, h, n⟩ := all_words 32
  exact ⟨l.erase 0, d.erase 0, fun x => by simp [d.mem_erase_iff, h],
    by rw [List.length_erase_of_mem ((h 0).2 trivial), n]⟩

/-- Parity packets: for every content `w`, at most 2 (`t = 0`) or 68 (`t = 1`) of the usable seeds
pass. -/
theorem parity_usable_seeds {t : Nat} (ht : t ≤ 1) (w : BitVec 64) :
    CountLe (fun s => s ≠ 0 ∧ Passes .parity t w (chips s)) (2 + 66 * t) := by
  have le {P : BitVec 32 → Prop} {m n : Nat} (h : Count P m) (hm : m ≤ n) :
      CountLe (fun s => s ≠ 0 ∧ P s) n :=
    let ⟨k, hk, hc⟩ := h.and (· ≠ 0)
    ⟨k, Nat.le_trans hk hm, hc⟩
  rcases parity_seeds w with ⟨h0, h1⟩ | ⟨h0, h1⟩ <;>
    rcases (by omega : t = 0 ∨ t = 1) with rfl | rfl
  · exact le h0 (by decide)
  · exact le h1 (by decide)
  · exact le h0 (by decide)
  · exact le h1 (by decide)

/-- For the content words `ws` of all hypotheses, the same whatever the key, some hypothesis passes
for at most `ws.length * 2` (`t = 0`) or `ws.length * 68` (`t = 1`) of the usable seeds. -/
theorem parity_usable_seeds_any {t : Nat} (ht : t ≤ 1) (ws : List (BitVec 64)) :
    CountLe (fun s => s ≠ 0 ∧ ∃ w, w ∈ ws ∧ Passes .parity t w (chips s))
      (ws.length * (2 + 66 * t)) := by
  obtain ⟨n, hn, h⟩ := countLe_exists (parity_usable_seeds ht) ws
  refine ⟨n, hn, ?_⟩
  obtain ⟨l, d, hl, len⟩ := h
  exact ⟨l, d, fun s => (hl s).trans
    ⟨fun ⟨w, hw, ne, p⟩ => ⟨ne, w, hw, p⟩, fun ⟨ne, w, hw, p⟩ => ⟨w, hw, ne, p⟩⟩, len⟩

/-- A content for which both passing seeds are usable: `m = 2` of the `2^32 - 1` usable seeds pass at
`t = 0`, and `n = 2^32` of the `2^64` chip words. As shares, `m / (2^32 - 1)` is more than twice
`n / 2^64`; the excess over twice is one part in `2^32 - 1`. -/
theorem parity_worst_content : ∃ w m n,
    Count (fun s => s ≠ 0 ∧ Passes .parity 0 w (chips s)) m ∧ Count (Passes .parity 0 w) n ∧
    m = 2 ∧ n = 2 ^ 32 ∧ m * 2 ^ 64 = 2 * (n * (2 ^ 32 - 1)) + 2 * n := by
  have g : gap (syndrome .parity (packet .parity 0 ^^^ chips 1)) = 0 := by decide +kernel
  have zero : syndrome .parity (packet .parity 0 ^^^ chips 1 ^^^ 0) ≠ 0 := by decide +kernel
  refine ⟨packet .parity 0 ^^^ chips 1, 2, 2 ^ 32 * (1 + 64 * 0), ?_,
    uniform_passes .parity (Nat.zero_le 1) _, rfl, by decide, by decide⟩
  generalize packet .parity 0 ^^^ chips 1 = w at g zero ⊢
  obtain ⟨l, d, hl, n⟩ := ((parity_seeds_by_gap w).1 g).1
  refine ⟨l, d, fun s => (hl s).trans ⟨fun p => ⟨?_, p⟩, (·.2)⟩, n⟩
  rintro rfl
  obtain ⟨e, he, h⟩ := seed_passes_iff.1 p
  rw [List.mem_singleton.1 (show e ∈ [0] from he), seedSyndrome_zero] at h
  exact zero h.symm

end RakkanFormal
