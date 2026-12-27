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

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.01 1 100 (by norm_num))
      (.div (.sub (.var 0) (.sin (.var 0))) (.sin (.var 0)))

theorem meaningOpposite1 (angle : ℝ)
    (h : CheckedOpposite1.Holds (values [angle])) : ¬ Rule1 angle :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1_part1 : ∀ angle ∈ Set.Icc (0.2441 : ℝ) 0.2558, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (2441) (2558) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part2 : ∀ angle ∈ Set.Icc (0.2558 : ℝ) 0.2675, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (2558) (2675) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part3 : ∀ angle ∈ Set.Icc (0.2675 : ℝ) 0.2792, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 1 (box := [side (2675) (2792) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part4 : ∀ angle ∈ Set.Icc (0.2792 : ℝ) 0.291, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 1 (box := [side (2792) (2910) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part5 : ∀ angle ∈ Set.Icc (0.291 : ℝ) 0.3145, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (2910) (3145) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part6 : ∀ angle ∈ Set.Icc (0.3145 : ℝ) 0.338, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (3145) (3380) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part7 : ∀ angle ∈ Set.Icc (0.338 : ℝ) 0.3617, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (3380) (3617) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part8 : ∀ angle ∈ Set.Icc (0.3617 : ℝ) 0.3855, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 1 (box := [side (3617) (3855) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part9 : ∀ angle ∈ Set.Icc (0.3855 : ℝ) 0.433, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (3855) (4330) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part10 : ∀ angle ∈ Set.Icc (0.433 : ℝ) 0.527, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (433) (527) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part11 : ∀ angle ∈ Set.Icc (0.527 : ℝ) 0.622, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 2 (box := [side (527) (622) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part12 : ∀ angle ∈ Set.Icc (0.622 : ℝ) 1, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 3 (box := [side (622) (1000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1 : ∀ angle ∈ Set.Icc (0.2441 : ℝ) 1, ¬ Rule1 angle := by
  intro angle h0
  rcases le_total angle 0.2558 with k1 | k1
  · exact broken1_1_part1 angle ⟨h0.1, k1⟩
  rcases le_total angle 0.2675 with k2 | k2
  · exact broken1_1_part2 angle ⟨k1, k2⟩
  rcases le_total angle 0.2792 with k3 | k3
  · exact broken1_1_part3 angle ⟨k2, k3⟩
  rcases le_total angle 0.291 with k4 | k4
  · exact broken1_1_part4 angle ⟨k3, k4⟩
  rcases le_total angle 0.3145 with k5 | k5
  · exact broken1_1_part5 angle ⟨k4, k5⟩
  rcases le_total angle 0.338 with k6 | k6
  · exact broken1_1_part6 angle ⟨k5, k6⟩
  rcases le_total angle 0.3617 with k7 | k7
  · exact broken1_1_part7 angle ⟨k6, k7⟩
  rcases le_total angle 0.3855 with k8 | k8
  · exact broken1_1_part8 angle ⟨k7, k8⟩
  rcases le_total angle 0.433 with k9 | k9
  · exact broken1_1_part9 angle ⟨k8, k9⟩
  rcases le_total angle 0.527 with k10 | k10
  · exact broken1_1_part10 angle ⟨k9, k10⟩
  rcases le_total angle 0.622 with k11 | k11
  · exact broken1_1_part11 angle ⟨k10, k11⟩
  exact broken1_1_part12 angle ⟨k11, h0.2⟩

end Aporia.SmallAnglePendulum
