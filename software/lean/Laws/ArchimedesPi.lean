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

theorem claim1_part1 : ∀ n ∈ Set.Icc (3 : ℕ) 10, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (3) (10) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (10 : ℕ) 18, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (10) (18) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (18 : ℕ) 26, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (18) (26) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part4 : ∀ n ∈ Set.Icc (26 : ℕ) 34, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (26) (34) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part5 : ∀ n ∈ Set.Icc (34 : ℕ) 41, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (34) (41) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part6 : ∀ n ∈ Set.Icc (41 : ℕ) 49, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (41) (49) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part7 : ∀ n ∈ Set.Icc (49 : ℕ) 57, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (49) (57) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part8 : ∀ n ∈ Set.Icc (57 : ℕ) 65, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (57) (65) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part9 : ∀ n ∈ Set.Icc (65 : ℕ) 72, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (65) (72) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part10 : ∀ n ∈ Set.Icc (72 : ℕ) 80, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (72) (80) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part11 : ∀ n ∈ Set.Icc (80 : ℕ) 88, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (80) (88) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part12 : ∀ n ∈ Set.Icc (88 : ℕ) 96, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (88) (96) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part13 : ∀ n ∈ Set.Icc (96 : ℕ) 103, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (96) (103) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part14 : ∀ n ∈ Set.Icc (103 : ℕ) 111, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (103) (111) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part15 : ∀ n ∈ Set.Icc (111 : ℕ) 119, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (111) (119) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part16 : ∀ n ∈ Set.Icc (119 : ℕ) 127, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (119) (127) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part17 : ∀ n ∈ Set.Icc (127 : ℕ) 134, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (127) (134) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part18 : ∀ n ∈ Set.Icc (134 : ℕ) 142, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (134) (142) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part19 : ∀ n ∈ Set.Icc (142 : ℕ) 150, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (142) (150) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part20 : ∀ n ∈ Set.Icc (150 : ℕ) 158, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (150) (158) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part21 : ∀ n ∈ Set.Icc (158 : ℕ) 165, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (158) (165) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part22 : ∀ n ∈ Set.Icc (165 : ℕ) 173, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (165) (173) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part23 : ∀ n ∈ Set.Icc (173 : ℕ) 181, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (173) (181) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part24 : ∀ n ∈ Set.Icc (181 : ℕ) 189, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (181) (189) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part25 : ∀ n ∈ Set.Icc (189 : ℕ) 196, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (189) (196) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part26 : ∀ n ∈ Set.Icc (196 : ℕ) 204, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (196) (204) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part27 : ∀ n ∈ Set.Icc (204 : ℕ) 212, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (204) (212) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part28 : ∀ n ∈ Set.Icc (212 : ℕ) 220, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (212) (220) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part29 : ∀ n ∈ Set.Icc (220 : ℕ) 228, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (220) (228) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part30 : ∀ n ∈ Set.Icc (228 : ℕ) 236, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (228) (236) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part31 : ∀ n ∈ Set.Icc (236 : ℕ) 244, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (236) (244) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part32 : ∀ n ∈ Set.Icc (244 : ℕ) 252, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (244) (252) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part33 : ∀ n ∈ Set.Icc (252 : ℕ) 259, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (252) (259) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part34 : ∀ n ∈ Set.Icc (259 : ℕ) 267, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (259) (267) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part35 : ∀ n ∈ Set.Icc (267 : ℕ) 275, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (267) (275) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part36 : ∀ n ∈ Set.Icc (275 : ℕ) 283, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (275) (283) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part37 : ∀ n ∈ Set.Icc (283 : ℕ) 290, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (283) (290) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part38 : ∀ n ∈ Set.Icc (290 : ℕ) 298, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (290) (298) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part39 : ∀ n ∈ Set.Icc (298 : ℕ) 306, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (298) (306) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part40 : ∀ n ∈ Set.Icc (306 : ℕ) 314, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (306) (314) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part41 : ∀ n ∈ Set.Icc (314 : ℕ) 321, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (314) (321) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part42 : ∀ n ∈ Set.Icc (321 : ℕ) 329, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (321) (329) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part43 : ∀ n ∈ Set.Icc (329 : ℕ) 337, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (329) (337) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part44 : ∀ n ∈ Set.Icc (337 : ℕ) 345, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (337) (345) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part45 : ∀ n ∈ Set.Icc (345 : ℕ) 352, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (345) (352) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part46 : ∀ n ∈ Set.Icc (352 : ℕ) 360, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (352) (360) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part47 : ∀ n ∈ Set.Icc (360 : ℕ) 368, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (360) (368) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part48 : ∀ n ∈ Set.Icc (368 : ℕ) 376, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (368) (376) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part49 : ∀ n ∈ Set.Icc (376 : ℕ) 383, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (376) (383) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part50 : ∀ n ∈ Set.Icc (383 : ℕ) 391, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (383) (391) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part51 : ∀ n ∈ Set.Icc (391 : ℕ) 399, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (391) (399) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part52 : ∀ n ∈ Set.Icc (399 : ℕ) 407, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (399) (407) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part53 : ∀ n ∈ Set.Icc (407 : ℕ) 414, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (407) (414) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part54 : ∀ n ∈ Set.Icc (414 : ℕ) 422, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (414) (422) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part55 : ∀ n ∈ Set.Icc (422 : ℕ) 430, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (422) (430) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part56 : ∀ n ∈ Set.Icc (430 : ℕ) 438, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (430) (438) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part57 : ∀ n ∈ Set.Icc (438 : ℕ) 445, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (438) (445) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part58 : ∀ n ∈ Set.Icc (445 : ℕ) 453, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (445) (453) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part59 : ∀ n ∈ Set.Icc (453 : ℕ) 461, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (453) (461) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part60 : ∀ n ∈ Set.Icc (461 : ℕ) 469, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (461) (469) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part61 : ∀ n ∈ Set.Icc (469 : ℕ) 477, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (469) (477) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part62 : ∀ n ∈ Set.Icc (477 : ℕ) 485, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (477) (485) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part63 : ∀ n ∈ Set.Icc (485 : ℕ) 493, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (485) (493) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part64 : ∀ n ∈ Set.Icc (493 : ℕ) 501, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (493) (501) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part65 : ∀ n ∈ Set.Icc (501 : ℕ) 508, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (501) (508) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part66 : ∀ n ∈ Set.Icc (508 : ℕ) 516, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (508) (516) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part67 : ∀ n ∈ Set.Icc (516 : ℕ) 524, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (516) (524) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part68 : ∀ n ∈ Set.Icc (524 : ℕ) 532, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (524) (532) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part69 : ∀ n ∈ Set.Icc (532 : ℕ) 539, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (532) (539) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part70 : ∀ n ∈ Set.Icc (539 : ℕ) 547, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (539) (547) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part71 : ∀ n ∈ Set.Icc (547 : ℕ) 555, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (547) (555) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part72 : ∀ n ∈ Set.Icc (555 : ℕ) 563, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (555) (563) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part73 : ∀ n ∈ Set.Icc (563 : ℕ) 570, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (563) (570) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part74 : ∀ n ∈ Set.Icc (570 : ℕ) 578, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (570) (578) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part75 : ∀ n ∈ Set.Icc (578 : ℕ) 586, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (578) (586) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part76 : ∀ n ∈ Set.Icc (586 : ℕ) 594, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (586) (594) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part77 : ∀ n ∈ Set.Icc (594 : ℕ) 601, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (594) (601) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part78 : ∀ n ∈ Set.Icc (601 : ℕ) 609, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (601) (609) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part79 : ∀ n ∈ Set.Icc (609 : ℕ) 617, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (609) (617) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part80 : ∀ n ∈ Set.Icc (617 : ℕ) 625, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (617) (625) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part81 : ∀ n ∈ Set.Icc (625 : ℕ) 632, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (625) (632) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part82 : ∀ n ∈ Set.Icc (632 : ℕ) 640, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (632) (640) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part83 : ∀ n ∈ Set.Icc (640 : ℕ) 648, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (640) (648) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part84 : ∀ n ∈ Set.Icc (648 : ℕ) 656, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (648) (656) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part85 : ∀ n ∈ Set.Icc (656 : ℕ) 663, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (656) (663) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part86 : ∀ n ∈ Set.Icc (663 : ℕ) 671, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (663) (671) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part87 : ∀ n ∈ Set.Icc (671 : ℕ) 679, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (671) (679) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part88 : ∀ n ∈ Set.Icc (679 : ℕ) 687, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (679) (687) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part89 : ∀ n ∈ Set.Icc (687 : ℕ) 694, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (687) (694) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part90 : ∀ n ∈ Set.Icc (694 : ℕ) 702, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (694) (702) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part91 : ∀ n ∈ Set.Icc (702 : ℕ) 710, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (702) (710) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part92 : ∀ n ∈ Set.Icc (710 : ℕ) 718, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (710) (718) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part93 : ∀ n ∈ Set.Icc (718 : ℕ) 726, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (718) (726) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part94 : ∀ n ∈ Set.Icc (726 : ℕ) 734, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (726) (734) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part95 : ∀ n ∈ Set.Icc (734 : ℕ) 742, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (734) (742) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part96 : ∀ n ∈ Set.Icc (742 : ℕ) 750, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (742) (750) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part97 : ∀ n ∈ Set.Icc (750 : ℕ) 757, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (750) (757) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part98 : ∀ n ∈ Set.Icc (757 : ℕ) 765, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (757) (765) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part99 : ∀ n ∈ Set.Icc (765 : ℕ) 773, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (765) (773) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part100 : ∀ n ∈ Set.Icc (773 : ℕ) 781, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (773) (781) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part101 : ∀ n ∈ Set.Icc (781 : ℕ) 788, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (781) (788) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part102 : ∀ n ∈ Set.Icc (788 : ℕ) 796, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (788) (796) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part103 : ∀ n ∈ Set.Icc (796 : ℕ) 804, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (796) (804) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part104 : ∀ n ∈ Set.Icc (804 : ℕ) 812, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (804) (812) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part105 : ∀ n ∈ Set.Icc (812 : ℕ) 819, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (812) (819) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part106 : ∀ n ∈ Set.Icc (819 : ℕ) 827, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (819) (827) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part107 : ∀ n ∈ Set.Icc (827 : ℕ) 835, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (827) (835) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part108 : ∀ n ∈ Set.Icc (835 : ℕ) 843, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (835) (843) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part109 : ∀ n ∈ Set.Icc (843 : ℕ) 851, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (843) (851) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part110 : ∀ n ∈ Set.Icc (851 : ℕ) 859, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (851) (859) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part111 : ∀ n ∈ Set.Icc (859 : ℕ) 867, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (859) (867) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part112 : ∀ n ∈ Set.Icc (867 : ℕ) 875, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (867) (875) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part113 : ∀ n ∈ Set.Icc (875 : ℕ) 882, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (875) (882) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part114 : ∀ n ∈ Set.Icc (882 : ℕ) 890, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (882) (890) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part115 : ∀ n ∈ Set.Icc (890 : ℕ) 898, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (890) (898) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part116 : ∀ n ∈ Set.Icc (898 : ℕ) 906, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (898) (906) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part117 : ∀ n ∈ Set.Icc (906 : ℕ) 913, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (906) (913) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part118 : ∀ n ∈ Set.Icc (913 : ℕ) 921, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (913) (921) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part119 : ∀ n ∈ Set.Icc (921 : ℕ) 929, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (921) (929) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part120 : ∀ n ∈ Set.Icc (929 : ℕ) 937, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (929) (937) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part121 : ∀ n ∈ Set.Icc (937 : ℕ) 944, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 3 (box := [side (937) (944) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part122 : ∀ n ∈ Set.Icc (944 : ℕ) 952, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (944) (952) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part123 : ∀ n ∈ Set.Icc (952 : ℕ) 960, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (952) (960) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part124 : ∀ n ∈ Set.Icc (960 : ℕ) 968, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (960) (968) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part125 : ∀ n ∈ Set.Icc (968 : ℕ) 976, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (968) (976) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part126 : ∀ n ∈ Set.Icc (976 : ℕ) 984, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (976) (984) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part127 : ∀ n ∈ Set.Icc (984 : ℕ) 992, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (984) (992) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1_part128 : ∀ n ∈ Set.Icc (992 : ℕ) 1000, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Checked1.bySearch 4 (box := [side (992) (1000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat n whole_nil)
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule1 n := by
  intro n h0
  rcases le_total n 10 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 18 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  rcases le_total n 26 with k3 | k3
  · exact claim1_part3 n ⟨k2, k3⟩
  rcases le_total n 34 with k4 | k4
  · exact claim1_part4 n ⟨k3, k4⟩
  rcases le_total n 41 with k5 | k5
  · exact claim1_part5 n ⟨k4, k5⟩
  rcases le_total n 49 with k6 | k6
  · exact claim1_part6 n ⟨k5, k6⟩
  rcases le_total n 57 with k7 | k7
  · exact claim1_part7 n ⟨k6, k7⟩
  rcases le_total n 65 with k8 | k8
  · exact claim1_part8 n ⟨k7, k8⟩
  rcases le_total n 72 with k9 | k9
  · exact claim1_part9 n ⟨k8, k9⟩
  rcases le_total n 80 with k10 | k10
  · exact claim1_part10 n ⟨k9, k10⟩
  rcases le_total n 88 with k11 | k11
  · exact claim1_part11 n ⟨k10, k11⟩
  rcases le_total n 96 with k12 | k12
  · exact claim1_part12 n ⟨k11, k12⟩
  rcases le_total n 103 with k13 | k13
  · exact claim1_part13 n ⟨k12, k13⟩
  rcases le_total n 111 with k14 | k14
  · exact claim1_part14 n ⟨k13, k14⟩
  rcases le_total n 119 with k15 | k15
  · exact claim1_part15 n ⟨k14, k15⟩
  rcases le_total n 127 with k16 | k16
  · exact claim1_part16 n ⟨k15, k16⟩
  rcases le_total n 134 with k17 | k17
  · exact claim1_part17 n ⟨k16, k17⟩
  rcases le_total n 142 with k18 | k18
  · exact claim1_part18 n ⟨k17, k18⟩
  rcases le_total n 150 with k19 | k19
  · exact claim1_part19 n ⟨k18, k19⟩
  rcases le_total n 158 with k20 | k20
  · exact claim1_part20 n ⟨k19, k20⟩
  rcases le_total n 165 with k21 | k21
  · exact claim1_part21 n ⟨k20, k21⟩
  rcases le_total n 173 with k22 | k22
  · exact claim1_part22 n ⟨k21, k22⟩
  rcases le_total n 181 with k23 | k23
  · exact claim1_part23 n ⟨k22, k23⟩
  rcases le_total n 189 with k24 | k24
  · exact claim1_part24 n ⟨k23, k24⟩
  rcases le_total n 196 with k25 | k25
  · exact claim1_part25 n ⟨k24, k25⟩
  rcases le_total n 204 with k26 | k26
  · exact claim1_part26 n ⟨k25, k26⟩
  rcases le_total n 212 with k27 | k27
  · exact claim1_part27 n ⟨k26, k27⟩
  rcases le_total n 220 with k28 | k28
  · exact claim1_part28 n ⟨k27, k28⟩
  rcases le_total n 228 with k29 | k29
  · exact claim1_part29 n ⟨k28, k29⟩
  rcases le_total n 236 with k30 | k30
  · exact claim1_part30 n ⟨k29, k30⟩
  rcases le_total n 244 with k31 | k31
  · exact claim1_part31 n ⟨k30, k31⟩
  rcases le_total n 252 with k32 | k32
  · exact claim1_part32 n ⟨k31, k32⟩
  rcases le_total n 259 with k33 | k33
  · exact claim1_part33 n ⟨k32, k33⟩
  rcases le_total n 267 with k34 | k34
  · exact claim1_part34 n ⟨k33, k34⟩
  rcases le_total n 275 with k35 | k35
  · exact claim1_part35 n ⟨k34, k35⟩
  rcases le_total n 283 with k36 | k36
  · exact claim1_part36 n ⟨k35, k36⟩
  rcases le_total n 290 with k37 | k37
  · exact claim1_part37 n ⟨k36, k37⟩
  rcases le_total n 298 with k38 | k38
  · exact claim1_part38 n ⟨k37, k38⟩
  rcases le_total n 306 with k39 | k39
  · exact claim1_part39 n ⟨k38, k39⟩
  rcases le_total n 314 with k40 | k40
  · exact claim1_part40 n ⟨k39, k40⟩
  rcases le_total n 321 with k41 | k41
  · exact claim1_part41 n ⟨k40, k41⟩
  rcases le_total n 329 with k42 | k42
  · exact claim1_part42 n ⟨k41, k42⟩
  rcases le_total n 337 with k43 | k43
  · exact claim1_part43 n ⟨k42, k43⟩
  rcases le_total n 345 with k44 | k44
  · exact claim1_part44 n ⟨k43, k44⟩
  rcases le_total n 352 with k45 | k45
  · exact claim1_part45 n ⟨k44, k45⟩
  rcases le_total n 360 with k46 | k46
  · exact claim1_part46 n ⟨k45, k46⟩
  rcases le_total n 368 with k47 | k47
  · exact claim1_part47 n ⟨k46, k47⟩
  rcases le_total n 376 with k48 | k48
  · exact claim1_part48 n ⟨k47, k48⟩
  rcases le_total n 383 with k49 | k49
  · exact claim1_part49 n ⟨k48, k49⟩
  rcases le_total n 391 with k50 | k50
  · exact claim1_part50 n ⟨k49, k50⟩
  rcases le_total n 399 with k51 | k51
  · exact claim1_part51 n ⟨k50, k51⟩
  rcases le_total n 407 with k52 | k52
  · exact claim1_part52 n ⟨k51, k52⟩
  rcases le_total n 414 with k53 | k53
  · exact claim1_part53 n ⟨k52, k53⟩
  rcases le_total n 422 with k54 | k54
  · exact claim1_part54 n ⟨k53, k54⟩
  rcases le_total n 430 with k55 | k55
  · exact claim1_part55 n ⟨k54, k55⟩
  rcases le_total n 438 with k56 | k56
  · exact claim1_part56 n ⟨k55, k56⟩
  rcases le_total n 445 with k57 | k57
  · exact claim1_part57 n ⟨k56, k57⟩
  rcases le_total n 453 with k58 | k58
  · exact claim1_part58 n ⟨k57, k58⟩
  rcases le_total n 461 with k59 | k59
  · exact claim1_part59 n ⟨k58, k59⟩
  rcases le_total n 469 with k60 | k60
  · exact claim1_part60 n ⟨k59, k60⟩
  rcases le_total n 477 with k61 | k61
  · exact claim1_part61 n ⟨k60, k61⟩
  rcases le_total n 485 with k62 | k62
  · exact claim1_part62 n ⟨k61, k62⟩
  rcases le_total n 493 with k63 | k63
  · exact claim1_part63 n ⟨k62, k63⟩
  rcases le_total n 501 with k64 | k64
  · exact claim1_part64 n ⟨k63, k64⟩
  rcases le_total n 508 with k65 | k65
  · exact claim1_part65 n ⟨k64, k65⟩
  rcases le_total n 516 with k66 | k66
  · exact claim1_part66 n ⟨k65, k66⟩
  rcases le_total n 524 with k67 | k67
  · exact claim1_part67 n ⟨k66, k67⟩
  rcases le_total n 532 with k68 | k68
  · exact claim1_part68 n ⟨k67, k68⟩
  rcases le_total n 539 with k69 | k69
  · exact claim1_part69 n ⟨k68, k69⟩
  rcases le_total n 547 with k70 | k70
  · exact claim1_part70 n ⟨k69, k70⟩
  rcases le_total n 555 with k71 | k71
  · exact claim1_part71 n ⟨k70, k71⟩
  rcases le_total n 563 with k72 | k72
  · exact claim1_part72 n ⟨k71, k72⟩
  rcases le_total n 570 with k73 | k73
  · exact claim1_part73 n ⟨k72, k73⟩
  rcases le_total n 578 with k74 | k74
  · exact claim1_part74 n ⟨k73, k74⟩
  rcases le_total n 586 with k75 | k75
  · exact claim1_part75 n ⟨k74, k75⟩
  rcases le_total n 594 with k76 | k76
  · exact claim1_part76 n ⟨k75, k76⟩
  rcases le_total n 601 with k77 | k77
  · exact claim1_part77 n ⟨k76, k77⟩
  rcases le_total n 609 with k78 | k78
  · exact claim1_part78 n ⟨k77, k78⟩
  rcases le_total n 617 with k79 | k79
  · exact claim1_part79 n ⟨k78, k79⟩
  rcases le_total n 625 with k80 | k80
  · exact claim1_part80 n ⟨k79, k80⟩
  rcases le_total n 632 with k81 | k81
  · exact claim1_part81 n ⟨k80, k81⟩
  rcases le_total n 640 with k82 | k82
  · exact claim1_part82 n ⟨k81, k82⟩
  rcases le_total n 648 with k83 | k83
  · exact claim1_part83 n ⟨k82, k83⟩
  rcases le_total n 656 with k84 | k84
  · exact claim1_part84 n ⟨k83, k84⟩
  rcases le_total n 663 with k85 | k85
  · exact claim1_part85 n ⟨k84, k85⟩
  rcases le_total n 671 with k86 | k86
  · exact claim1_part86 n ⟨k85, k86⟩
  rcases le_total n 679 with k87 | k87
  · exact claim1_part87 n ⟨k86, k87⟩
  rcases le_total n 687 with k88 | k88
  · exact claim1_part88 n ⟨k87, k88⟩
  rcases le_total n 694 with k89 | k89
  · exact claim1_part89 n ⟨k88, k89⟩
  rcases le_total n 702 with k90 | k90
  · exact claim1_part90 n ⟨k89, k90⟩
  rcases le_total n 710 with k91 | k91
  · exact claim1_part91 n ⟨k90, k91⟩
  rcases le_total n 718 with k92 | k92
  · exact claim1_part92 n ⟨k91, k92⟩
  rcases le_total n 726 with k93 | k93
  · exact claim1_part93 n ⟨k92, k93⟩
  rcases le_total n 734 with k94 | k94
  · exact claim1_part94 n ⟨k93, k94⟩
  rcases le_total n 742 with k95 | k95
  · exact claim1_part95 n ⟨k94, k95⟩
  rcases le_total n 750 with k96 | k96
  · exact claim1_part96 n ⟨k95, k96⟩
  rcases le_total n 757 with k97 | k97
  · exact claim1_part97 n ⟨k96, k97⟩
  rcases le_total n 765 with k98 | k98
  · exact claim1_part98 n ⟨k97, k98⟩
  rcases le_total n 773 with k99 | k99
  · exact claim1_part99 n ⟨k98, k99⟩
  rcases le_total n 781 with k100 | k100
  · exact claim1_part100 n ⟨k99, k100⟩
  rcases le_total n 788 with k101 | k101
  · exact claim1_part101 n ⟨k100, k101⟩
  rcases le_total n 796 with k102 | k102
  · exact claim1_part102 n ⟨k101, k102⟩
  rcases le_total n 804 with k103 | k103
  · exact claim1_part103 n ⟨k102, k103⟩
  rcases le_total n 812 with k104 | k104
  · exact claim1_part104 n ⟨k103, k104⟩
  rcases le_total n 819 with k105 | k105
  · exact claim1_part105 n ⟨k104, k105⟩
  rcases le_total n 827 with k106 | k106
  · exact claim1_part106 n ⟨k105, k106⟩
  rcases le_total n 835 with k107 | k107
  · exact claim1_part107 n ⟨k106, k107⟩
  rcases le_total n 843 with k108 | k108
  · exact claim1_part108 n ⟨k107, k108⟩
  rcases le_total n 851 with k109 | k109
  · exact claim1_part109 n ⟨k108, k109⟩
  rcases le_total n 859 with k110 | k110
  · exact claim1_part110 n ⟨k109, k110⟩
  rcases le_total n 867 with k111 | k111
  · exact claim1_part111 n ⟨k110, k111⟩
  rcases le_total n 875 with k112 | k112
  · exact claim1_part112 n ⟨k111, k112⟩
  rcases le_total n 882 with k113 | k113
  · exact claim1_part113 n ⟨k112, k113⟩
  rcases le_total n 890 with k114 | k114
  · exact claim1_part114 n ⟨k113, k114⟩
  rcases le_total n 898 with k115 | k115
  · exact claim1_part115 n ⟨k114, k115⟩
  rcases le_total n 906 with k116 | k116
  · exact claim1_part116 n ⟨k115, k116⟩
  rcases le_total n 913 with k117 | k117
  · exact claim1_part117 n ⟨k116, k117⟩
  rcases le_total n 921 with k118 | k118
  · exact claim1_part118 n ⟨k117, k118⟩
  rcases le_total n 929 with k119 | k119
  · exact claim1_part119 n ⟨k118, k119⟩
  rcases le_total n 937 with k120 | k120
  · exact claim1_part120 n ⟨k119, k120⟩
  rcases le_total n 944 with k121 | k121
  · exact claim1_part121 n ⟨k120, k121⟩
  rcases le_total n 952 with k122 | k122
  · exact claim1_part122 n ⟨k121, k122⟩
  rcases le_total n 960 with k123 | k123
  · exact claim1_part123 n ⟨k122, k123⟩
  rcases le_total n 968 with k124 | k124
  · exact claim1_part124 n ⟨k123, k124⟩
  rcases le_total n 976 with k125 | k125
  · exact claim1_part125 n ⟨k124, k125⟩
  rcases le_total n 984 with k126 | k126
  · exact claim1_part126 n ⟨k125, k126⟩
  rcases le_total n 992 with k127 | k127
  · exact claim1_part127 n ⟨k126, k127⟩
  exact claim1_part128 n ⟨k127, h0.2⟩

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
