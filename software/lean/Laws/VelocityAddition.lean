/-
Einstein's addition of velocities: two speeds below that of light never add up to more than it

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.VelocityAddition

/-- `sum < 1` -/
def Rule1 (u : ℝ) (v : ℝ) : Prop :=
  1 + u * v ≠ 0 ∧
  let sum : ℝ := (u + v) / (1 + u * v)
  sum < 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ u ∈ Set.Icc (0 : ℝ) 0.99, ∀ v ∈ Set.Icc (0 : ℝ) 0.99, Rule1 u v

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.div (.add (.var 0) (.var 1)) (.add (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.var 1))))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (u : ℝ) (v : ℝ)
    (h : Checked1.Holds (values [u, v])) : Rule1 u v :=
  ⟨h.1.2.2, h.2.2⟩

theorem claim1 : ∀ u ∈ Set.Icc (0 : ℝ) 0.99, ∀ v ∈ Set.Icc (0 : ℝ) 0.99, Rule1 u v := by
  intro u h1 v h2
  exact meaning1 u v <|
    Checked1.bySearch 14 (box := [side (000) (99) 100, side (000) (99) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.VelocityAddition
