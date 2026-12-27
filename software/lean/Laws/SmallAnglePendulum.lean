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

theorem broken1_1_part1 : ∀ angle ∈ Set.Icc (0.2441 : ℝ) 0.291, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 4 (box := [side (2441) (2910) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part2 : ∀ angle ∈ Set.Icc (0.291 : ℝ) 0.338, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 3 (box := [side (291) (338) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part3 : ∀ angle ∈ Set.Icc (0.338 : ℝ) 0.433, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 4 (box := [side (338) (433) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part4 : ∀ angle ∈ Set.Icc (0.433 : ℝ) 0.622, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 3 (box := [side (433) (622) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1_part5 : ∀ angle ∈ Set.Icc (0.622 : ℝ) 1, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 3 (box := [side (622) (1000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_1 : ∀ angle ∈ Set.Icc (0.2441 : ℝ) 1, ¬ Rule1 angle := by
  intro angle h0
  rcases le_total angle 0.291 with k1 | k1
  · exact broken1_1_part1 angle ⟨h0.1, k1⟩
  rcases le_total angle 0.338 with k2 | k2
  · exact broken1_1_part2 angle ⟨k1, k2⟩
  rcases le_total angle 0.433 with k3 | k3
  · exact broken1_1_part3 angle ⟨k2, k3⟩
  rcases le_total angle 0.622 with k4 | k4
  · exact broken1_1_part4 angle ⟨k3, k4⟩
  exact broken1_1_part5 angle ⟨k4, h0.2⟩

end Aporia.SmallAnglePendulum
