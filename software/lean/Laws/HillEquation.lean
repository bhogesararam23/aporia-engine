/-
Hill's equation: haemoglobin is at least 90% full of oxygen from a pressure of 60.5 mmHg on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HillEquation

/-- `filled >= 0.9` -/
def Rule1 (pressure : ℝ) : Prop :=
  0 < pressure / 26.8 ∧
  let part : ℝ := (pressure / 26.8) ^ (2.7 : ℝ)
  1 + part ≠ 0 ∧
  let filled : ℝ := part / (1 + part)
  filled ≥ 0.9

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ pressure ∈ Set.Icc (10 : ℝ) 110, Rule1 pressure

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0.9 9 10 (by norm_num))
      (.div (.rpow (.div (.var 0) (.num 26.8 268 10 (by norm_num))) (.num 2.7 27 10 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.rpow (.div (.var 0) (.num 26.8 268 10 (by norm_num))) (.num 2.7 27 10 (by norm_num)))))

theorem meaning1 (pressure : ℝ)
    (h : Checked1.Holds (values [pressure])) : Rule1 pressure :=
  ⟨h.2.1.1.2.2, h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.rpow (.div (.var 0) (.num 26.8 268 10 (by norm_num))) (.num 2.7 27 10 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.rpow (.div (.var 0) (.num 26.8 268 10 (by norm_num))) (.num 2.7 27 10 (by norm_num)))))
      (.num 0.9 9 10 (by norm_num))

theorem meaningOpposite1 (pressure : ℝ)
    (h : CheckedOpposite1.Holds (values [pressure])) : ¬ Rule1 pressure :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem broken1_1_part1 : ∀ pressure ∈ Set.Icc (10 : ℝ) 35.2, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 3 (box := [side (100) (352) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part2 : ∀ pressure ∈ Set.Icc (35.2 : ℝ) 47.8, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 3 (box := [side (352) (478) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part3 : ∀ pressure ∈ Set.Icc (47.8 : ℝ) 54.1, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 3 (box := [side (478) (541) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part4 : ∀ pressure ∈ Set.Icc (54.1 : ℝ) 57.28, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (5410) (5728) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part5 : ∀ pressure ∈ Set.Icc (57.28 : ℝ) 58.87, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (5728) (5887) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part6 : ∀ pressure ∈ Set.Icc (58.87 : ℝ) 59.67, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (5887) (5967) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part7 : ∀ pressure ∈ Set.Icc (59.67 : ℝ) 60.07, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (5967) (6007) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part8 : ∀ pressure ∈ Set.Icc (60.07 : ℝ) 60.269, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (60070) (60269) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part9 : ∀ pressure ∈ Set.Icc (60.269 : ℝ) 60.369, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (60269) (60369) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part10 : ∀ pressure ∈ Set.Icc (60.369 : ℝ) 60.419, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (60369) (60419) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part11 : ∀ pressure ∈ Set.Icc (60.419 : ℝ) 60.4445, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 4 (box := [side (604190) (604445) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part12 : ∀ pressure ∈ Set.Icc (60.4445 : ℝ) 60.4572, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 3 (box := [side (604445) (604572) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part13 : ∀ pressure ∈ Set.Icc (60.4572 : ℝ) 60.4636, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 3 (box := [side (604572) (604636) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part14 : ∀ pressure ∈ Set.Icc (60.4636 : ℝ) 60.47, ¬ Rule1 pressure := by
  intro pressure h1
  exact meaningOpposite1 pressure <|
    CheckedOpposite1.bySearch 5 (box := [side (604636) (604700) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1 : ∀ pressure ∈ Set.Icc (10 : ℝ) 60.47, ¬ Rule1 pressure := by
  intro pressure h0
  rcases le_total pressure 35.2 with k1 | k1
  · exact broken1_1_part1 pressure ⟨h0.1, k1⟩
  rcases le_total pressure 47.8 with k2 | k2
  · exact broken1_1_part2 pressure ⟨k1, k2⟩
  rcases le_total pressure 54.1 with k3 | k3
  · exact broken1_1_part3 pressure ⟨k2, k3⟩
  rcases le_total pressure 57.28 with k4 | k4
  · exact broken1_1_part4 pressure ⟨k3, k4⟩
  rcases le_total pressure 58.87 with k5 | k5
  · exact broken1_1_part5 pressure ⟨k4, k5⟩
  rcases le_total pressure 59.67 with k6 | k6
  · exact broken1_1_part6 pressure ⟨k5, k6⟩
  rcases le_total pressure 60.07 with k7 | k7
  · exact broken1_1_part7 pressure ⟨k6, k7⟩
  rcases le_total pressure 60.269 with k8 | k8
  · exact broken1_1_part8 pressure ⟨k7, k8⟩
  rcases le_total pressure 60.369 with k9 | k9
  · exact broken1_1_part9 pressure ⟨k8, k9⟩
  rcases le_total pressure 60.419 with k10 | k10
  · exact broken1_1_part10 pressure ⟨k9, k10⟩
  rcases le_total pressure 60.4445 with k11 | k11
  · exact broken1_1_part11 pressure ⟨k10, k11⟩
  rcases le_total pressure 60.4572 with k12 | k12
  · exact broken1_1_part12 pressure ⟨k11, k12⟩
  rcases le_total pressure 60.4636 with k13 | k13
  · exact broken1_1_part13 pressure ⟨k12, k13⟩
  exact broken1_1_part14 pressure ⟨k13, h0.2⟩

theorem holds1_2_part1 : ∀ pressure ∈ Set.Icc (60.48 : ℝ) 60.5032, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 5 (box := [side (604800) (605032) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part2 : ∀ pressure ∈ Set.Icc (60.5032 : ℝ) 60.5265, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 3 (box := [side (605032) (605265) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part3 : ∀ pressure ∈ Set.Icc (60.5265 : ℝ) 60.573, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 3 (box := [side (605265) (605730) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part4 : ∀ pressure ∈ Set.Icc (60.573 : ℝ) 60.667, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (60573) (60667) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part5 : ∀ pressure ∈ Set.Icc (60.667 : ℝ) 60.854, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (60667) (60854) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part6 : ∀ pressure ∈ Set.Icc (60.854 : ℝ) 61.23, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (60854) (61230) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part7 : ∀ pressure ∈ Set.Icc (61.23 : ℝ) 62, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (6123) (6200) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part8 : ∀ pressure ∈ Set.Icc (62 : ℝ) 63.53, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (6200) (6353) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part9 : ∀ pressure ∈ Set.Icc (63.53 : ℝ) 66.6, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (6353) (6660) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part10 : ∀ pressure ∈ Set.Icc (66.6 : ℝ) 72.8, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (666) (728) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part11 : ∀ pressure ∈ Set.Icc (72.8 : ℝ) 85.2, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (728) (852) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part12 : ∀ pressure ∈ Set.Icc (85.2 : ℝ) 110, Rule1 pressure := by
  intro pressure h1
  exact meaning1 pressure <|
    Checked1.bySearch 4 (box := [side (852) (1100) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ pressure ∈ Set.Icc (60.48 : ℝ) 110, Rule1 pressure := by
  intro pressure h0
  rcases le_total pressure 60.5032 with k1 | k1
  · exact holds1_2_part1 pressure ⟨h0.1, k1⟩
  rcases le_total pressure 60.5265 with k2 | k2
  · exact holds1_2_part2 pressure ⟨k1, k2⟩
  rcases le_total pressure 60.573 with k3 | k3
  · exact holds1_2_part3 pressure ⟨k2, k3⟩
  rcases le_total pressure 60.667 with k4 | k4
  · exact holds1_2_part4 pressure ⟨k3, k4⟩
  rcases le_total pressure 60.854 with k5 | k5
  · exact holds1_2_part5 pressure ⟨k4, k5⟩
  rcases le_total pressure 61.23 with k6 | k6
  · exact holds1_2_part6 pressure ⟨k5, k6⟩
  rcases le_total pressure 62 with k7 | k7
  · exact holds1_2_part7 pressure ⟨k6, k7⟩
  rcases le_total pressure 63.53 with k8 | k8
  · exact holds1_2_part8 pressure ⟨k7, k8⟩
  rcases le_total pressure 66.6 with k9 | k9
  · exact holds1_2_part9 pressure ⟨k8, k9⟩
  rcases le_total pressure 72.8 with k10 | k10
  · exact holds1_2_part10 pressure ⟨k9, k10⟩
  rcases le_total pressure 85.2 with k11 | k11
  · exact holds1_2_part11 pressure ⟨k10, k11⟩
  exact holds1_2_part12 pressure ⟨k11, h0.2⟩

end Aporia.HillEquation
