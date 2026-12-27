/-
Compound interest and the rule of 72: 72 divided by the interest rate in percent gives the doubling time to within 4% between 4% and 15% a year

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RuleOf72

/-- `error <= 0.04` -/
def Rule1 (percentage : ℝ) : Prop :=
  0 < 1 + percentage / 100 ∧
  Real.log (1 + percentage / 100) ≠ 0 ∧
  let years : ℝ := Real.log 2 / Real.log (1 + percentage / 100)
  percentage ≠ 0 ∧
  let rule : ℝ := 72 / percentage
  years ≠ 0 ∧
  let error : ℝ := |rule - years| / years
  error ≤ 0.04

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ percentage ∈ Set.Icc (4 : ℝ) 15, Rule1 percentage

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.abs (.sub (.div (.num 72 72 1 (by norm_num)) (.var 0)) (.div (.log (.num 2 2 1 (by norm_num))) (.log (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 100 100 1 (by norm_num)))))))) (.div (.log (.num 2 2 1 (by norm_num))) (.log (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 100 100 1 (by norm_num)))))))
      (.num 0.04 4 100 (by norm_num))

theorem meaning1 (percentage : ℝ)
    (h : Checked1.Holds (values [percentage])) : Rule1 percentage :=
  ⟨h.1.1.2.2.1.2, h.1.1.2.2.2, h.1.1.1.2.2, h.1.2.2, h.2.2⟩

theorem claim1_part1 : ∀ percentage ∈ Set.Icc (4 : ℝ) 4.34, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (400) (434) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part2 : ∀ percentage ∈ Set.Icc (4.34 : ℝ) 4.68, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (434) (468) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part3 : ∀ percentage ∈ Set.Icc (4.68 : ℝ) 5.025, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (4680) (5025) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part4 : ∀ percentage ∈ Set.Icc (5.025 : ℝ) 5.37, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (5025) (5370) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part5 : ∀ percentage ∈ Set.Icc (5.37 : ℝ) 5.715, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (5370) (5715) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part6 : ∀ percentage ∈ Set.Icc (5.715 : ℝ) 6.06, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 1 (box := [side (5715) (6060) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part7 : ∀ percentage ∈ Set.Icc (6.06 : ℝ) 6.75, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (606) (675) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part8 : ∀ percentage ∈ Set.Icc (6.75 : ℝ) 7.43, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (675) (743) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part9 : ∀ percentage ∈ Set.Icc (7.43 : ℝ) 8.12, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (743) (812) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part10 : ∀ percentage ∈ Set.Icc (8.12 : ℝ) 8.8, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (812) (880) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part11 : ∀ percentage ∈ Set.Icc (8.8 : ℝ) 9.5, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (88) (95) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part12 : ∀ percentage ∈ Set.Icc (9.5 : ℝ) 10.18, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (950) (1018) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part13 : ∀ percentage ∈ Set.Icc (10.18 : ℝ) 10.87, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (1018) (1087) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part14 : ∀ percentage ∈ Set.Icc (10.87 : ℝ) 11.55, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (1087) (1155) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part15 : ∀ percentage ∈ Set.Icc (11.55 : ℝ) 12.25, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (1155) (1225) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part16 : ∀ percentage ∈ Set.Icc (12.25 : ℝ) 12.93, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 2 (box := [side (1225) (1293) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part17 : ∀ percentage ∈ Set.Icc (12.93 : ℝ) 13.274, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 1 (box := [side (12930) (13274) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part18 : ∀ percentage ∈ Set.Icc (13.274 : ℝ) 13.62, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 1 (box := [side (13274) (13620) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part19 : ∀ percentage ∈ Set.Icc (13.62 : ℝ) 13.96, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 1 (box := [side (1362) (1396) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part20 : ∀ percentage ∈ Set.Icc (13.96 : ℝ) 14.13, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 0 (box := [side (1396) (1413) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part21 : ∀ percentage ∈ Set.Icc (14.13 : ℝ) 14.3, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 0 (box := [side (1413) (1430) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part22 : ∀ percentage ∈ Set.Icc (14.3 : ℝ) 14.475, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 0 (box := [side (14300) (14475) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part23 : ∀ percentage ∈ Set.Icc (14.475 : ℝ) 14.65, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 0 (box := [side (14475) (14650) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part24 : ∀ percentage ∈ Set.Icc (14.65 : ℝ) 14.824, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 0 (box := [side (14650) (14824) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1_part25 : ∀ percentage ∈ Set.Icc (14.824 : ℝ) 15, Rule1 percentage := by
  intro percentage h1
  exact meaning1 percentage <|
    Checked1.bySearch 0 (box := [side (14824) (15000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem claim1 : ∀ percentage ∈ Set.Icc (4 : ℝ) 15, Rule1 percentage := by
  intro percentage h0
  rcases le_total percentage 4.34 with k1 | k1
  · exact claim1_part1 percentage ⟨h0.1, k1⟩
  rcases le_total percentage 4.68 with k2 | k2
  · exact claim1_part2 percentage ⟨k1, k2⟩
  rcases le_total percentage 5.025 with k3 | k3
  · exact claim1_part3 percentage ⟨k2, k3⟩
  rcases le_total percentage 5.37 with k4 | k4
  · exact claim1_part4 percentage ⟨k3, k4⟩
  rcases le_total percentage 5.715 with k5 | k5
  · exact claim1_part5 percentage ⟨k4, k5⟩
  rcases le_total percentage 6.06 with k6 | k6
  · exact claim1_part6 percentage ⟨k5, k6⟩
  rcases le_total percentage 6.75 with k7 | k7
  · exact claim1_part7 percentage ⟨k6, k7⟩
  rcases le_total percentage 7.43 with k8 | k8
  · exact claim1_part8 percentage ⟨k7, k8⟩
  rcases le_total percentage 8.12 with k9 | k9
  · exact claim1_part9 percentage ⟨k8, k9⟩
  rcases le_total percentage 8.8 with k10 | k10
  · exact claim1_part10 percentage ⟨k9, k10⟩
  rcases le_total percentage 9.5 with k11 | k11
  · exact claim1_part11 percentage ⟨k10, k11⟩
  rcases le_total percentage 10.18 with k12 | k12
  · exact claim1_part12 percentage ⟨k11, k12⟩
  rcases le_total percentage 10.87 with k13 | k13
  · exact claim1_part13 percentage ⟨k12, k13⟩
  rcases le_total percentage 11.55 with k14 | k14
  · exact claim1_part14 percentage ⟨k13, k14⟩
  rcases le_total percentage 12.25 with k15 | k15
  · exact claim1_part15 percentage ⟨k14, k15⟩
  rcases le_total percentage 12.93 with k16 | k16
  · exact claim1_part16 percentage ⟨k15, k16⟩
  rcases le_total percentage 13.274 with k17 | k17
  · exact claim1_part17 percentage ⟨k16, k17⟩
  rcases le_total percentage 13.62 with k18 | k18
  · exact claim1_part18 percentage ⟨k17, k18⟩
  rcases le_total percentage 13.96 with k19 | k19
  · exact claim1_part19 percentage ⟨k18, k19⟩
  rcases le_total percentage 14.13 with k20 | k20
  · exact claim1_part20 percentage ⟨k19, k20⟩
  rcases le_total percentage 14.3 with k21 | k21
  · exact claim1_part21 percentage ⟨k20, k21⟩
  rcases le_total percentage 14.475 with k22 | k22
  · exact claim1_part22 percentage ⟨k21, k22⟩
  rcases le_total percentage 14.65 with k23 | k23
  · exact claim1_part23 percentage ⟨k22, k23⟩
  rcases le_total percentage 14.824 with k24 | k24
  · exact claim1_part24 percentage ⟨k23, k24⟩
  exact claim1_part25 percentage ⟨k24, h0.2⟩

end Aporia.RuleOf72
