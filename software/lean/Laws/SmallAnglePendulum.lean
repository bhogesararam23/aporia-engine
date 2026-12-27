/-
The small-angle approximation: replacing sin θ by θ is wrong by at most 1% up to 0.2446 rad (14°)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SmallAnglePendulum

/-- `error <= 0.01` -/
def Rule1 (angle : ℝ) : Prop :=
  let exact : ℝ := Real.sin angle
  exact ≠ 0 ∧
  let error : ℝ := (angle - exact) / exact
  error ≤ 0.01

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ angle ∈ Set.Icc (0.01 : ℝ) 1, Rule1 angle

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.sub (.var 0) (.sin (.var 0))) (.sin (.var 0)))
      (.num 0.01 1 100 (by norm_num))

theorem meaning1 (angle : ℝ)
    (h : Checked1.Holds (values [angle])) : Rule1 angle :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.01 1 100 (by norm_num))
      (.div (.sub (.var 0) (.sin (.var 0))) (.sin (.var 0)))

theorem meaningOpposite1 (angle : ℝ)
    (h : CheckedOpposite1.Holds (values [angle])) : ¬ Rule1 angle :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1_part1 : ∀ angle ∈ Set.Icc (0.01 : ℝ) 0.0136, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 6 (box := [side (100) (136) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part2 : ∀ angle ∈ Set.Icc (0.0136 : ℝ) 0.0172, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (136) (172) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part3 : ∀ angle ∈ Set.Icc (0.0172 : ℝ) 0.0245, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 6 (box := [side (172) (245) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part4 : ∀ angle ∈ Set.Icc (0.0245 : ℝ) 0.0317, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (245) (317) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part5 : ∀ angle ∈ Set.Icc (0.0317 : ℝ) 0.039, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (317) (390) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part6 : ∀ angle ∈ Set.Icc (0.039 : ℝ) 0.0535, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 6 (box := [side (390) (535) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part7 : ∀ angle ∈ Set.Icc (0.0535 : ℝ) 0.068, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (535) (680) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part8 : ∀ angle ∈ Set.Icc (0.068 : ℝ) 0.0827, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (680) (827) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part9 : ∀ angle ∈ Set.Icc (0.0827 : ℝ) 0.0975, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (827) (975) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part10 : ∀ angle ∈ Set.Icc (0.0975 : ℝ) 0.1122, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (975) (1122) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part11 : ∀ angle ∈ Set.Icc (0.1122 : ℝ) 0.127, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (1122) (1270) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part12 : ∀ angle ∈ Set.Icc (0.127 : ℝ) 0.156, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (127) (156) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part13 : ∀ angle ∈ Set.Icc (0.156 : ℝ) 0.185, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (156) (185) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part14 : ∀ angle ∈ Set.Icc (0.185 : ℝ) 0.24409, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 5 (box := [side (18500) (24409) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1 : ∀ angle ∈ Set.Icc (0.01 : ℝ) 0.24409, Rule1 angle := by
  intro angle h0
  rcases le_total angle 0.0136 with k1 | k1
  · exact holds1_1_part1 angle ⟨h0.1, k1⟩
  rcases le_total angle 0.0172 with k2 | k2
  · exact holds1_1_part2 angle ⟨k1, k2⟩
  rcases le_total angle 0.0245 with k3 | k3
  · exact holds1_1_part3 angle ⟨k2, k3⟩
  rcases le_total angle 0.0317 with k4 | k4
  · exact holds1_1_part4 angle ⟨k3, k4⟩
  rcases le_total angle 0.039 with k5 | k5
  · exact holds1_1_part5 angle ⟨k4, k5⟩
  rcases le_total angle 0.0535 with k6 | k6
  · exact holds1_1_part6 angle ⟨k5, k6⟩
  rcases le_total angle 0.068 with k7 | k7
  · exact holds1_1_part7 angle ⟨k6, k7⟩
  rcases le_total angle 0.0827 with k8 | k8
  · exact holds1_1_part8 angle ⟨k7, k8⟩
  rcases le_total angle 0.0975 with k9 | k9
  · exact holds1_1_part9 angle ⟨k8, k9⟩
  rcases le_total angle 0.1122 with k10 | k10
  · exact holds1_1_part10 angle ⟨k9, k10⟩
  rcases le_total angle 0.127 with k11 | k11
  · exact holds1_1_part11 angle ⟨k10, k11⟩
  rcases le_total angle 0.156 with k12 | k12
  · exact holds1_1_part12 angle ⟨k11, k12⟩
  rcases le_total angle 0.185 with k13 | k13
  · exact holds1_1_part13 angle ⟨k12, k13⟩
  exact holds1_1_part14 angle ⟨k13, h0.2⟩

theorem broken1_2_part1 : ∀ angle ∈ Set.Icc (0.2441 : ℝ) 0.433, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 6 (box := [side (2441) (4330) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part2 : ∀ angle ∈ Set.Icc (0.433 : ℝ) 0.622, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 3 (box := [side (433) (622) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part3 : ∀ angle ∈ Set.Icc (0.622 : ℝ) 1, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 3 (box := [side (622) (1000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ angle ∈ Set.Icc (0.2441 : ℝ) 1, ¬ Rule1 angle := by
  intro angle h0
  rcases le_total angle 0.433 with k1 | k1
  · exact broken1_2_part1 angle ⟨h0.1, k1⟩
  rcases le_total angle 0.622 with k2 | k2
  · exact broken1_2_part2 angle ⟨k1, k2⟩
  exact broken1_2_part3 angle ⟨k2, h0.2⟩

end Aporia.SmallAnglePendulum
