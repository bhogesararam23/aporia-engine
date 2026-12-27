/-
Archimedes' bounds for π: π lies between half the circumferences of the regular n-gons inside and around the unit circle

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ArchimedesPi

/-- `inside < pi` -/
def Rule1 (n : ℕ) : Prop :=
  (n : ℝ) ≠ 0 ∧
  let inside : ℝ := (n : ℝ) * Real.sin (Real.pi / (n : ℝ))
  inside < Real.pi

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule1 n

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.mul (.var 0) (.sin (.div .pi (.var 0))))
      .pi

theorem meaning1 (n : ℕ)
    (h : Checked1.Holds (values [(n : ℝ)])) : Rule1 n :=
  ⟨h.1.2.2.2, h.2.2⟩

theorem claim1_part1 : ∀ n ∈ Set.Icc (3 : ℕ) 65, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (3) (65) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (65 : ℕ) 127, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (65) (127) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (127 : ℕ) 189, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (127) (189) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part4 : ∀ n ∈ Set.Icc (189 : ℕ) 252, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (189) (252) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part5 : ∀ n ∈ Set.Icc (252 : ℕ) 314, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (252) (314) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part6 : ∀ n ∈ Set.Icc (314 : ℕ) 376, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (314) (376) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part7 : ∀ n ∈ Set.Icc (376 : ℕ) 438, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (376) (438) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part8 : ∀ n ∈ Set.Icc (438 : ℕ) 501, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (438) (501) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part9 : ∀ n ∈ Set.Icc (501 : ℕ) 563, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (501) (563) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part10 : ∀ n ∈ Set.Icc (563 : ℕ) 625, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (563) (625) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part11 : ∀ n ∈ Set.Icc (625 : ℕ) 687, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (625) (687) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part12 : ∀ n ∈ Set.Icc (687 : ℕ) 750, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (687) (750) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part13 : ∀ n ∈ Set.Icc (750 : ℕ) 812, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (750) (812) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part14 : ∀ n ∈ Set.Icc (812 : ℕ) 875, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (812) (875) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part15 : ∀ n ∈ Set.Icc (875 : ℕ) 937, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (875) (937) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part16 : ∀ n ∈ Set.Icc (937 : ℕ) 1000, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (937) (1000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule1 n := by
  intro n h0
  rcases le_total n 65 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 127 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  rcases le_total n 189 with k3 | k3
  · exact claim1_part3 n ⟨k2, k3⟩
  rcases le_total n 252 with k4 | k4
  · exact claim1_part4 n ⟨k3, k4⟩
  rcases le_total n 314 with k5 | k5
  · exact claim1_part5 n ⟨k4, k5⟩
  rcases le_total n 376 with k6 | k6
  · exact claim1_part6 n ⟨k5, k6⟩
  rcases le_total n 438 with k7 | k7
  · exact claim1_part7 n ⟨k6, k7⟩
  rcases le_total n 501 with k8 | k8
  · exact claim1_part8 n ⟨k7, k8⟩
  rcases le_total n 563 with k9 | k9
  · exact claim1_part9 n ⟨k8, k9⟩
  rcases le_total n 625 with k10 | k10
  · exact claim1_part10 n ⟨k9, k10⟩
  rcases le_total n 687 with k11 | k11
  · exact claim1_part11 n ⟨k10, k11⟩
  rcases le_total n 750 with k12 | k12
  · exact claim1_part12 n ⟨k11, k12⟩
  rcases le_total n 812 with k13 | k13
  · exact claim1_part13 n ⟨k12, k13⟩
  rcases le_total n 875 with k14 | k14
  · exact claim1_part14 n ⟨k13, k14⟩
  rcases le_total n 937 with k15 | k15
  · exact claim1_part15 n ⟨k14, k15⟩
  exact claim1_part16 n ⟨k15, h0.2⟩

/-- `around > pi` -/
def Rule2 (n : ℕ) : Prop :=
  (n : ℝ) ≠ 0 ∧
  Real.cos (Real.pi / (n : ℝ)) ≠ 0 ∧
  let around : ℝ := (n : ℝ) * Real.tan (Real.pi / (n : ℝ))
  around > Real.pi

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule2 n

/-- The rule, for the checker. -/
noncomputable abbrev Checked2 : Rule := Rule.lt
      .pi
      (.mul (.var 0) (.tan (.div .pi (.var 0))))

theorem meaning2 (n : ℕ)
    (h : Checked2.Holds (values [(n : ℝ)])) : Rule2 n :=
  ⟨h.2.1.2.1.2.2, h.2.1.2.2, h.2.2⟩

theorem claim2_part1 : ∀ n ∈ Set.Icc (3 : ℕ) 65, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (3) (65) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part2 : ∀ n ∈ Set.Icc (65 : ℕ) 127, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (65) (127) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part3 : ∀ n ∈ Set.Icc (127 : ℕ) 189, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (127) (189) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part4 : ∀ n ∈ Set.Icc (189 : ℕ) 252, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (189) (252) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part5 : ∀ n ∈ Set.Icc (252 : ℕ) 314, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (252) (314) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part6 : ∀ n ∈ Set.Icc (314 : ℕ) 376, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (314) (376) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part7 : ∀ n ∈ Set.Icc (376 : ℕ) 438, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (376) (438) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part8 : ∀ n ∈ Set.Icc (438 : ℕ) 501, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (438) (501) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part9 : ∀ n ∈ Set.Icc (501 : ℕ) 563, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (501) (563) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part10 : ∀ n ∈ Set.Icc (563 : ℕ) 625, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (563) (625) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part11 : ∀ n ∈ Set.Icc (625 : ℕ) 687, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (625) (687) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part12 : ∀ n ∈ Set.Icc (687 : ℕ) 750, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (687) (750) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part13 : ∀ n ∈ Set.Icc (750 : ℕ) 812, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (750) (812) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part14 : ∀ n ∈ Set.Icc (812 : ℕ) 875, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (812) (875) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part15 : ∀ n ∈ Set.Icc (875 : ℕ) 937, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (875) (937) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2_part16 : ∀ n ∈ Set.Icc (937 : ℕ) 1000, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Checked2.bySearch 6 (box := [side (937) (1000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim2 : ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule2 n := by
  intro n h0
  rcases le_total n 65 with k1 | k1
  · exact claim2_part1 n ⟨h0.1, k1⟩
  rcases le_total n 127 with k2 | k2
  · exact claim2_part2 n ⟨k1, k2⟩
  rcases le_total n 189 with k3 | k3
  · exact claim2_part3 n ⟨k2, k3⟩
  rcases le_total n 252 with k4 | k4
  · exact claim2_part4 n ⟨k3, k4⟩
  rcases le_total n 314 with k5 | k5
  · exact claim2_part5 n ⟨k4, k5⟩
  rcases le_total n 376 with k6 | k6
  · exact claim2_part6 n ⟨k5, k6⟩
  rcases le_total n 438 with k7 | k7
  · exact claim2_part7 n ⟨k6, k7⟩
  rcases le_total n 501 with k8 | k8
  · exact claim2_part8 n ⟨k7, k8⟩
  rcases le_total n 563 with k9 | k9
  · exact claim2_part9 n ⟨k8, k9⟩
  rcases le_total n 625 with k10 | k10
  · exact claim2_part10 n ⟨k9, k10⟩
  rcases le_total n 687 with k11 | k11
  · exact claim2_part11 n ⟨k10, k11⟩
  rcases le_total n 750 with k12 | k12
  · exact claim2_part12 n ⟨k11, k12⟩
  rcases le_total n 812 with k13 | k13
  · exact claim2_part13 n ⟨k12, k13⟩
  rcases le_total n 875 with k14 | k14
  · exact claim2_part14 n ⟨k13, k14⟩
  rcases le_total n 937 with k15 | k15
  · exact claim2_part15 n ⟨k14, k15⟩
  exact claim2_part16 n ⟨k15, h0.2⟩

end Aporia.ArchimedesPi
