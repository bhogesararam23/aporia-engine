/-
Planck's law and the Rayleigh–Jeans law: the classical energy of an oscillator is within 1% of Planck's only for photons far below kT

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PlanckLaw

/-- `planck_over_classical >= 0.99` -/
def Rule1 (frequency : ℝ) : Prop :=
  let temperature : ℝ := 300
  1380649e-29 * temperature ≠ 0 ∧
  let x : ℝ := 662607015e-42 * frequency / (1380649e-29 * temperature)
  Real.exp x - 1 ≠ 0 ∧
  let planck_over_classical : ℝ := x / (Real.exp x - 1)
  planck_over_classical ≥ 0.99

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ frequency ∈ Set.Icc (10000000000 : ℝ) 1000000000000, Rule1 frequency

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0.99 99 100 (by norm_num))
      (.div (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num)))) (.sub (.exp (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num))))) (.num 1 1 1 (by norm_num))))

theorem meaning1 (frequency : ℝ)
    (h : Checked1.Holds (values [frequency])) : Rule1 frequency :=
  ⟨h.2.1.1.2.2, h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num)))) (.sub (.exp (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num))))) (.num 1 1 1 (by norm_num))))
      (.num 0.99 99 100 (by norm_num))

theorem meaningOpposite1 (frequency : ℝ)
    (h : CheckedOpposite1.Holds (values [frequency])) : ¬ Rule1 frequency :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem holds1_1_part1 : ∀ frequency ∈ Set.Icc (10000000000 : ℝ) 13550000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 6 (box := [side (10000000000) (13550000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part2 : ∀ frequency ∈ Set.Icc (13550000000 : ℝ) 17100000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (13550000000) (17100000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part3 : ∀ frequency ∈ Set.Icc (17100000000 : ℝ) 20650000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (17100000000) (20650000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part4 : ∀ frequency ∈ Set.Icc (20650000000 : ℝ) 24200000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (20650000000) (24200000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part5 : ∀ frequency ∈ Set.Icc (24200000000 : ℝ) 31300000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 6 (box := [side (24200000000) (31300000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part6 : ∀ frequency ∈ Set.Icc (31300000000 : ℝ) 38500000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (31300000000) (38500000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part7 : ∀ frequency ∈ Set.Icc (38500000000 : ℝ) 45600000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (38500000000) (45600000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part8 : ∀ frequency ∈ Set.Icc (45600000000 : ℝ) 52700000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (45600000000) (52700000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part9 : ∀ frequency ∈ Set.Icc (52700000000 : ℝ) 59800000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (52700000000) (59800000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part10 : ∀ frequency ∈ Set.Icc (59800000000 : ℝ) 67000000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (59800000000) (67000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part11 : ∀ frequency ∈ Set.Icc (67000000000 : ℝ) 74300000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (67000000000) (74300000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part12 : ∀ frequency ∈ Set.Icc (74300000000 : ℝ) 81600000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (74300000000) (81600000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part13 : ∀ frequency ∈ Set.Icc (81600000000 : ℝ) 96200000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (81600000000) (96200000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part14 : ∀ frequency ∈ Set.Icc (96200000000 : ℝ) 110800000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 5 (box := [side (96200000000) (110800000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part15 : ∀ frequency ∈ Set.Icc (110800000000 : ℝ) 125430000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (110800000000) (125430000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1 : ∀ frequency ∈ Set.Icc (10000000000 : ℝ) 125430000000, Rule1 frequency := by
  intro frequency h0
  rcases le_total frequency 13550000000 with k1 | k1
  · exact holds1_1_part1 frequency ⟨h0.1, k1⟩
  rcases le_total frequency 17100000000 with k2 | k2
  · exact holds1_1_part2 frequency ⟨k1, k2⟩
  rcases le_total frequency 20650000000 with k3 | k3
  · exact holds1_1_part3 frequency ⟨k2, k3⟩
  rcases le_total frequency 24200000000 with k4 | k4
  · exact holds1_1_part4 frequency ⟨k3, k4⟩
  rcases le_total frequency 31300000000 with k5 | k5
  · exact holds1_1_part5 frequency ⟨k4, k5⟩
  rcases le_total frequency 38500000000 with k6 | k6
  · exact holds1_1_part6 frequency ⟨k5, k6⟩
  rcases le_total frequency 45600000000 with k7 | k7
  · exact holds1_1_part7 frequency ⟨k6, k7⟩
  rcases le_total frequency 52700000000 with k8 | k8
  · exact holds1_1_part8 frequency ⟨k7, k8⟩
  rcases le_total frequency 59800000000 with k9 | k9
  · exact holds1_1_part9 frequency ⟨k8, k9⟩
  rcases le_total frequency 67000000000 with k10 | k10
  · exact holds1_1_part10 frequency ⟨k9, k10⟩
  rcases le_total frequency 74300000000 with k11 | k11
  · exact holds1_1_part11 frequency ⟨k10, k11⟩
  rcases le_total frequency 81600000000 with k12 | k12
  · exact holds1_1_part12 frequency ⟨k11, k12⟩
  rcases le_total frequency 96200000000 with k13 | k13
  · exact holds1_1_part13 frequency ⟨k12, k13⟩
  rcases le_total frequency 110800000000 with k14 | k14
  · exact holds1_1_part14 frequency ⟨k13, k14⟩
  exact holds1_1_part15 frequency ⟨k14, h0.2⟩

theorem broken1_2_part1 : ∀ frequency ∈ Set.Icc (125440000000 : ℝ) 152200000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 5 (box := [side (125440000000) (152200000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part2 : ∀ frequency ∈ Set.Icc (152200000000 : ℝ) 179000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 4 (box := [side (152200000000) (179000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part3 : ∀ frequency ∈ Set.Icc (179000000000 : ℝ) 234000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 5 (box := [side (179000000000) (234000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part4 : ∀ frequency ∈ Set.Icc (234000000000 : ℝ) 343000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 5 (box := [side (234000000000) (343000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part5 : ∀ frequency ∈ Set.Icc (343000000000 : ℝ) 562000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 5 (box := [side (343000000000) (562000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part6 : ∀ frequency ∈ Set.Icc (562000000000 : ℝ) 1000000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 5 (box := [side (562000000000) (1000000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ frequency ∈ Set.Icc (125440000000 : ℝ) 1000000000000, ¬ Rule1 frequency := by
  intro frequency h0
  rcases le_total frequency 152200000000 with k1 | k1
  · exact broken1_2_part1 frequency ⟨h0.1, k1⟩
  rcases le_total frequency 179000000000 with k2 | k2
  · exact broken1_2_part2 frequency ⟨k1, k2⟩
  rcases le_total frequency 234000000000 with k3 | k3
  · exact broken1_2_part3 frequency ⟨k2, k3⟩
  rcases le_total frequency 343000000000 with k4 | k4
  · exact broken1_2_part4 frequency ⟨k3, k4⟩
  rcases le_total frequency 562000000000 with k5 | k5
  · exact broken1_2_part5 frequency ⟨k4, k5⟩
  exact broken1_2_part6 frequency ⟨k5, h0.2⟩

end Aporia.PlanckLaw
