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

theorem claim1_part1 : ∀ n ∈ Set.Icc (3 : ℕ) 34, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (3) (34) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (34 : ℕ) 65, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (34) (65) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (65 : ℕ) 96, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (65) (96) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part4 : ∀ n ∈ Set.Icc (96 : ℕ) 127, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (96) (127) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part5 : ∀ n ∈ Set.Icc (127 : ℕ) 158, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (127) (158) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part6 : ∀ n ∈ Set.Icc (158 : ℕ) 189, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (158) (189) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part7 : ∀ n ∈ Set.Icc (189 : ℕ) 220, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (189) (220) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part8 : ∀ n ∈ Set.Icc (220 : ℕ) 252, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (220) (252) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part9 : ∀ n ∈ Set.Icc (252 : ℕ) 283, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (252) (283) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part10 : ∀ n ∈ Set.Icc (283 : ℕ) 314, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (283) (314) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part11 : ∀ n ∈ Set.Icc (314 : ℕ) 345, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (314) (345) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part12 : ∀ n ∈ Set.Icc (345 : ℕ) 376, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (345) (376) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part13 : ∀ n ∈ Set.Icc (376 : ℕ) 407, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (376) (407) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part14 : ∀ n ∈ Set.Icc (407 : ℕ) 438, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (407) (438) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part15 : ∀ n ∈ Set.Icc (438 : ℕ) 469, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (438) (469) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part16 : ∀ n ∈ Set.Icc (469 : ℕ) 501, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (469) (501) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part17 : ∀ n ∈ Set.Icc (501 : ℕ) 532, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (501) (532) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part18 : ∀ n ∈ Set.Icc (532 : ℕ) 563, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (532) (563) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part19 : ∀ n ∈ Set.Icc (563 : ℕ) 594, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (563) (594) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part20 : ∀ n ∈ Set.Icc (594 : ℕ) 625, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (594) (625) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part21 : ∀ n ∈ Set.Icc (625 : ℕ) 656, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (625) (656) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part22 : ∀ n ∈ Set.Icc (656 : ℕ) 687, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (656) (687) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part23 : ∀ n ∈ Set.Icc (687 : ℕ) 718, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (687) (718) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part24 : ∀ n ∈ Set.Icc (718 : ℕ) 750, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (718) (750) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part25 : ∀ n ∈ Set.Icc (750 : ℕ) 781, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (750) (781) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part26 : ∀ n ∈ Set.Icc (781 : ℕ) 812, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (781) (812) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part27 : ∀ n ∈ Set.Icc (812 : ℕ) 843, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (812) (843) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part28 : ∀ n ∈ Set.Icc (843 : ℕ) 875, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (843) (875) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part29 : ∀ n ∈ Set.Icc (875 : ℕ) 906, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (875) (906) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part30 : ∀ n ∈ Set.Icc (906 : ℕ) 937, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (906) (937) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part31 : ∀ n ∈ Set.Icc (937 : ℕ) 968, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 5 (box := [side (937) (968) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part32 : ∀ n ∈ Set.Icc (968 : ℕ) 1000, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 6 (box := [side (968) (1000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule1 n := by
  intro n h0
  rcases le_total n 34 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 65 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  rcases le_total n 96 with k3 | k3
  · exact claim1_part3 n ⟨k2, k3⟩
  rcases le_total n 127 with k4 | k4
  · exact claim1_part4 n ⟨k3, k4⟩
  rcases le_total n 158 with k5 | k5
  · exact claim1_part5 n ⟨k4, k5⟩
  rcases le_total n 189 with k6 | k6
  · exact claim1_part6 n ⟨k5, k6⟩
  rcases le_total n 220 with k7 | k7
  · exact claim1_part7 n ⟨k6, k7⟩
  rcases le_total n 252 with k8 | k8
  · exact claim1_part8 n ⟨k7, k8⟩
  rcases le_total n 283 with k9 | k9
  · exact claim1_part9 n ⟨k8, k9⟩
  rcases le_total n 314 with k10 | k10
  · exact claim1_part10 n ⟨k9, k10⟩
  rcases le_total n 345 with k11 | k11
  · exact claim1_part11 n ⟨k10, k11⟩
  rcases le_total n 376 with k12 | k12
  · exact claim1_part12 n ⟨k11, k12⟩
  rcases le_total n 407 with k13 | k13
  · exact claim1_part13 n ⟨k12, k13⟩
  rcases le_total n 438 with k14 | k14
  · exact claim1_part14 n ⟨k13, k14⟩
  rcases le_total n 469 with k15 | k15
  · exact claim1_part15 n ⟨k14, k15⟩
  rcases le_total n 501 with k16 | k16
  · exact claim1_part16 n ⟨k15, k16⟩
  rcases le_total n 532 with k17 | k17
  · exact claim1_part17 n ⟨k16, k17⟩
  rcases le_total n 563 with k18 | k18
  · exact claim1_part18 n ⟨k17, k18⟩
  rcases le_total n 594 with k19 | k19
  · exact claim1_part19 n ⟨k18, k19⟩
  rcases le_total n 625 with k20 | k20
  · exact claim1_part20 n ⟨k19, k20⟩
  rcases le_total n 656 with k21 | k21
  · exact claim1_part21 n ⟨k20, k21⟩
  rcases le_total n 687 with k22 | k22
  · exact claim1_part22 n ⟨k21, k22⟩
  rcases le_total n 718 with k23 | k23
  · exact claim1_part23 n ⟨k22, k23⟩
  rcases le_total n 750 with k24 | k24
  · exact claim1_part24 n ⟨k23, k24⟩
  rcases le_total n 781 with k25 | k25
  · exact claim1_part25 n ⟨k24, k25⟩
  rcases le_total n 812 with k26 | k26
  · exact claim1_part26 n ⟨k25, k26⟩
  rcases le_total n 843 with k27 | k27
  · exact claim1_part27 n ⟨k26, k27⟩
  rcases le_total n 875 with k28 | k28
  · exact claim1_part28 n ⟨k27, k28⟩
  rcases le_total n 906 with k29 | k29
  · exact claim1_part29 n ⟨k28, k29⟩
  rcases le_total n 937 with k30 | k30
  · exact claim1_part30 n ⟨k29, k30⟩
  rcases le_total n 968 with k31 | k31
  · exact claim1_part31 n ⟨k30, k31⟩
  exact claim1_part32 n ⟨k31, h0.2⟩

/-- `around > pi` -/
def Rule2 (n : ℕ) : Prop :=
  (n : ℝ) ≠ 0 ∧
  Real.cos (Real.pi / (n : ℝ)) ≠ 0 ∧
  let around : ℝ := (n : ℝ) * Real.tan (Real.pi / (n : ℝ))
  around > Real.pi

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule2 n

end Aporia.ArchimedesPi
