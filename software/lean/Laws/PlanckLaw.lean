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

theorem holds1_1_part1 : ∀ frequency ∈ Set.Icc (10000000000 : ℝ) 10880000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (10000000000) (10880000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part2 : ∀ frequency ∈ Set.Icc (10880000000 : ℝ) 11770000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (10880000000) (11770000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part3 : ∀ frequency ∈ Set.Icc (11770000000 : ℝ) 12660000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (11770000000) (12660000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part4 : ∀ frequency ∈ Set.Icc (12660000000 : ℝ) 13550000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (12660000000) (13550000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part5 : ∀ frequency ∈ Set.Icc (13550000000 : ℝ) 15320000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (13550000000) (15320000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part6 : ∀ frequency ∈ Set.Icc (15320000000 : ℝ) 17100000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (15320000000) (17100000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part7 : ∀ frequency ∈ Set.Icc (17100000000 : ℝ) 18870000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (17100000000) (18870000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part8 : ∀ frequency ∈ Set.Icc (18870000000 : ℝ) 20650000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (18870000000) (20650000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part9 : ∀ frequency ∈ Set.Icc (20650000000 : ℝ) 22420000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (20650000000) (22420000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part10 : ∀ frequency ∈ Set.Icc (22420000000 : ℝ) 24200000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (22420000000) (24200000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part11 : ∀ frequency ∈ Set.Icc (24200000000 : ℝ) 25970000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (24200000000) (25970000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part12 : ∀ frequency ∈ Set.Icc (25970000000 : ℝ) 27750000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (25970000000) (27750000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part13 : ∀ frequency ∈ Set.Icc (27750000000 : ℝ) 29520000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (27750000000) (29520000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part14 : ∀ frequency ∈ Set.Icc (29520000000 : ℝ) 31300000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (29520000000) (31300000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part15 : ∀ frequency ∈ Set.Icc (31300000000 : ℝ) 34900000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (31300000000) (34900000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part16 : ∀ frequency ∈ Set.Icc (34900000000 : ℝ) 38500000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (34900000000) (38500000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part17 : ∀ frequency ∈ Set.Icc (38500000000 : ℝ) 42050000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (38500000000) (42050000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part18 : ∀ frequency ∈ Set.Icc (42050000000 : ℝ) 45600000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (42050000000) (45600000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part19 : ∀ frequency ∈ Set.Icc (45600000000 : ℝ) 49150000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (45600000000) (49150000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part20 : ∀ frequency ∈ Set.Icc (49150000000 : ℝ) 52700000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (49150000000) (52700000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part21 : ∀ frequency ∈ Set.Icc (52700000000 : ℝ) 56250000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (52700000000) (56250000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part22 : ∀ frequency ∈ Set.Icc (56250000000 : ℝ) 59800000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (56250000000) (59800000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part23 : ∀ frequency ∈ Set.Icc (59800000000 : ℝ) 63400000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (59800000000) (63400000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part24 : ∀ frequency ∈ Set.Icc (63400000000 : ℝ) 67000000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (63400000000) (67000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part25 : ∀ frequency ∈ Set.Icc (67000000000 : ℝ) 70650000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (67000000000) (70650000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part26 : ∀ frequency ∈ Set.Icc (70650000000 : ℝ) 74300000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (70650000000) (74300000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part27 : ∀ frequency ∈ Set.Icc (74300000000 : ℝ) 77950000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 4 (box := [side (74300000000) (77950000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part28 : ∀ frequency ∈ Set.Icc (77950000000 : ℝ) 81600000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (77950000000) (81600000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part29 : ∀ frequency ∈ Set.Icc (81600000000 : ℝ) 85250000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (81600000000) (85250000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part30 : ∀ frequency ∈ Set.Icc (85250000000 : ℝ) 88900000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (85250000000) (88900000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part31 : ∀ frequency ∈ Set.Icc (88900000000 : ℝ) 92550000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (88900000000) (92550000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part32 : ∀ frequency ∈ Set.Icc (92550000000 : ℝ) 96200000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (92550000000) (96200000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part33 : ∀ frequency ∈ Set.Icc (96200000000 : ℝ) 99850000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (96200000000) (99850000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part34 : ∀ frequency ∈ Set.Icc (99850000000 : ℝ) 103500000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (99850000000) (103500000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part35 : ∀ frequency ∈ Set.Icc (103500000000 : ℝ) 107150000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (103500000000) (107150000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part36 : ∀ frequency ∈ Set.Icc (107150000000 : ℝ) 110800000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 2 (box := [side (107150000000) (110800000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part37 : ∀ frequency ∈ Set.Icc (110800000000 : ℝ) 118100000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (110800000000) (118100000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part38 : ∀ frequency ∈ Set.Icc (118100000000 : ℝ) 125430000000, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 3 (box := [side (118100000000) (125430000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1 : ∀ frequency ∈ Set.Icc (10000000000 : ℝ) 125430000000, Rule1 frequency := by
  intro frequency h0
  rcases le_total frequency 10880000000 with k1 | k1
  · exact holds1_1_part1 frequency ⟨h0.1, k1⟩
  rcases le_total frequency 11770000000 with k2 | k2
  · exact holds1_1_part2 frequency ⟨k1, k2⟩
  rcases le_total frequency 12660000000 with k3 | k3
  · exact holds1_1_part3 frequency ⟨k2, k3⟩
  rcases le_total frequency 13550000000 with k4 | k4
  · exact holds1_1_part4 frequency ⟨k3, k4⟩
  rcases le_total frequency 15320000000 with k5 | k5
  · exact holds1_1_part5 frequency ⟨k4, k5⟩
  rcases le_total frequency 17100000000 with k6 | k6
  · exact holds1_1_part6 frequency ⟨k5, k6⟩
  rcases le_total frequency 18870000000 with k7 | k7
  · exact holds1_1_part7 frequency ⟨k6, k7⟩
  rcases le_total frequency 20650000000 with k8 | k8
  · exact holds1_1_part8 frequency ⟨k7, k8⟩
  rcases le_total frequency 22420000000 with k9 | k9
  · exact holds1_1_part9 frequency ⟨k8, k9⟩
  rcases le_total frequency 24200000000 with k10 | k10
  · exact holds1_1_part10 frequency ⟨k9, k10⟩
  rcases le_total frequency 25970000000 with k11 | k11
  · exact holds1_1_part11 frequency ⟨k10, k11⟩
  rcases le_total frequency 27750000000 with k12 | k12
  · exact holds1_1_part12 frequency ⟨k11, k12⟩
  rcases le_total frequency 29520000000 with k13 | k13
  · exact holds1_1_part13 frequency ⟨k12, k13⟩
  rcases le_total frequency 31300000000 with k14 | k14
  · exact holds1_1_part14 frequency ⟨k13, k14⟩
  rcases le_total frequency 34900000000 with k15 | k15
  · exact holds1_1_part15 frequency ⟨k14, k15⟩
  rcases le_total frequency 38500000000 with k16 | k16
  · exact holds1_1_part16 frequency ⟨k15, k16⟩
  rcases le_total frequency 42050000000 with k17 | k17
  · exact holds1_1_part17 frequency ⟨k16, k17⟩
  rcases le_total frequency 45600000000 with k18 | k18
  · exact holds1_1_part18 frequency ⟨k17, k18⟩
  rcases le_total frequency 49150000000 with k19 | k19
  · exact holds1_1_part19 frequency ⟨k18, k19⟩
  rcases le_total frequency 52700000000 with k20 | k20
  · exact holds1_1_part20 frequency ⟨k19, k20⟩
  rcases le_total frequency 56250000000 with k21 | k21
  · exact holds1_1_part21 frequency ⟨k20, k21⟩
  rcases le_total frequency 59800000000 with k22 | k22
  · exact holds1_1_part22 frequency ⟨k21, k22⟩
  rcases le_total frequency 63400000000 with k23 | k23
  · exact holds1_1_part23 frequency ⟨k22, k23⟩
  rcases le_total frequency 67000000000 with k24 | k24
  · exact holds1_1_part24 frequency ⟨k23, k24⟩
  rcases le_total frequency 70650000000 with k25 | k25
  · exact holds1_1_part25 frequency ⟨k24, k25⟩
  rcases le_total frequency 74300000000 with k26 | k26
  · exact holds1_1_part26 frequency ⟨k25, k26⟩
  rcases le_total frequency 77950000000 with k27 | k27
  · exact holds1_1_part27 frequency ⟨k26, k27⟩
  rcases le_total frequency 81600000000 with k28 | k28
  · exact holds1_1_part28 frequency ⟨k27, k28⟩
  rcases le_total frequency 85250000000 with k29 | k29
  · exact holds1_1_part29 frequency ⟨k28, k29⟩
  rcases le_total frequency 88900000000 with k30 | k30
  · exact holds1_1_part30 frequency ⟨k29, k30⟩
  rcases le_total frequency 92550000000 with k31 | k31
  · exact holds1_1_part31 frequency ⟨k30, k31⟩
  rcases le_total frequency 96200000000 with k32 | k32
  · exact holds1_1_part32 frequency ⟨k31, k32⟩
  rcases le_total frequency 99850000000 with k33 | k33
  · exact holds1_1_part33 frequency ⟨k32, k33⟩
  rcases le_total frequency 103500000000 with k34 | k34
  · exact holds1_1_part34 frequency ⟨k33, k34⟩
  rcases le_total frequency 107150000000 with k35 | k35
  · exact holds1_1_part35 frequency ⟨k34, k35⟩
  rcases le_total frequency 110800000000 with k36 | k36
  · exact holds1_1_part36 frequency ⟨k35, k36⟩
  rcases le_total frequency 118100000000 with k37 | k37
  · exact holds1_1_part37 frequency ⟨k36, k37⟩
  exact holds1_1_part38 frequency ⟨k37, h0.2⟩

theorem broken1_2_part1 : ∀ frequency ∈ Set.Icc (125440000000 : ℝ) 132100000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (125440000000) (132100000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part2 : ∀ frequency ∈ Set.Icc (132100000000 : ℝ) 138800000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (132100000000) (138800000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part3 : ∀ frequency ∈ Set.Icc (138800000000 : ℝ) 145500000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (138800000000) (145500000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part4 : ∀ frequency ∈ Set.Icc (145500000000 : ℝ) 152200000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 2 (box := [side (145500000000) (152200000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part5 : ∀ frequency ∈ Set.Icc (152200000000 : ℝ) 165600000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (152200000000) (165600000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part6 : ∀ frequency ∈ Set.Icc (165600000000 : ℝ) 179000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (165600000000) (179000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part7 : ∀ frequency ∈ Set.Icc (179000000000 : ℝ) 192700000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (179000000000) (192700000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part8 : ∀ frequency ∈ Set.Icc (192700000000 : ℝ) 206500000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (192700000000) (206500000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part9 : ∀ frequency ∈ Set.Icc (206500000000 : ℝ) 234000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 4 (box := [side (206500000000) (234000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part10 : ∀ frequency ∈ Set.Icc (234000000000 : ℝ) 261000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (234000000000) (261000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part11 : ∀ frequency ∈ Set.Icc (261000000000 : ℝ) 288000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (261000000000) (288000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part12 : ∀ frequency ∈ Set.Icc (288000000000 : ℝ) 343000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 4 (box := [side (288000000000) (343000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part13 : ∀ frequency ∈ Set.Icc (343000000000 : ℝ) 452000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 4 (box := [side (343000000000) (452000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part14 : ∀ frequency ∈ Set.Icc (452000000000 : ℝ) 562000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 3 (box := [side (452000000000) (562000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part15 : ∀ frequency ∈ Set.Icc (562000000000 : ℝ) 1000000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 5 (box := [side (562000000000) (1000000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ frequency ∈ Set.Icc (125440000000 : ℝ) 1000000000000, ¬ Rule1 frequency := by
  intro frequency h0
  rcases le_total frequency 132100000000 with k1 | k1
  · exact broken1_2_part1 frequency ⟨h0.1, k1⟩
  rcases le_total frequency 138800000000 with k2 | k2
  · exact broken1_2_part2 frequency ⟨k1, k2⟩
  rcases le_total frequency 145500000000 with k3 | k3
  · exact broken1_2_part3 frequency ⟨k2, k3⟩
  rcases le_total frequency 152200000000 with k4 | k4
  · exact broken1_2_part4 frequency ⟨k3, k4⟩
  rcases le_total frequency 165600000000 with k5 | k5
  · exact broken1_2_part5 frequency ⟨k4, k5⟩
  rcases le_total frequency 179000000000 with k6 | k6
  · exact broken1_2_part6 frequency ⟨k5, k6⟩
  rcases le_total frequency 192700000000 with k7 | k7
  · exact broken1_2_part7 frequency ⟨k6, k7⟩
  rcases le_total frequency 206500000000 with k8 | k8
  · exact broken1_2_part8 frequency ⟨k7, k8⟩
  rcases le_total frequency 234000000000 with k9 | k9
  · exact broken1_2_part9 frequency ⟨k8, k9⟩
  rcases le_total frequency 261000000000 with k10 | k10
  · exact broken1_2_part10 frequency ⟨k9, k10⟩
  rcases le_total frequency 288000000000 with k11 | k11
  · exact broken1_2_part11 frequency ⟨k10, k11⟩
  rcases le_total frequency 343000000000 with k12 | k12
  · exact broken1_2_part12 frequency ⟨k11, k12⟩
  rcases le_total frequency 452000000000 with k13 | k13
  · exact broken1_2_part13 frequency ⟨k12, k13⟩
  rcases le_total frequency 562000000000 with k14 | k14
  · exact broken1_2_part14 frequency ⟨k13, k14⟩
  exact broken1_2_part15 frequency ⟨k14, h0.2⟩

end Aporia.PlanckLaw
