/-
The von Mises yield criterion: steel of 250 MPa under tension and shear holds while √(σ² + 3τ²) stays below

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.VonMisesCriterion

/-- `equivalent_squared <= strength^2` -/
def Rule1 (tension : ℝ) (shear : ℝ) : Prop :=
  let equivalent_squared : ℝ := tension ^ 2 + 3 * shear ^ 2
  let strength : ℝ := 250000000
  equivalent_squared ≤ strength ^ 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ tension ∈ Set.Icc (0 : ℝ) 250000000, ∀ shear ∈ Set.Icc (0 : ℝ) 250000000, Rule1 tension shear

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.add (.pow (.var 0) 2) (.mul (.num 3 3 1 (by norm_num)) (.pow (.var 1) 2)))
      (.pow (.num 250000000 250000000 1 (by norm_num)) 2)

theorem meaning1 (tension : ℝ) (shear : ℝ)
    (h : Checked1.Holds (values [tension, shear])) : Rule1 tension shear :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.pow (.num 250000000 250000000 1 (by norm_num)) 2)
      (.add (.pow (.var 0) 2) (.mul (.num 3 3 1 (by norm_num)) (.pow (.var 1) 2)))

theorem meaningOpposite1 (tension : ℝ) (shear : ℝ)
    (h : CheckedOpposite1.Holds (values [tension, shear])) : ¬ Rule1 tension shear :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_box : ∀ tension ∈ Set.Icc (0 : ℝ) 134000000, ∀ shear ∈ Set.Icc (0 : ℝ) 67100000, Rule1 tension shear := by
  intro tension h1 shear h2
  exact meaning1 tension shear <|
    Checked1.bySearch 0 (box := [side (0) (134000000) 1, side (0) (67100000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

theorem broken1_box : ∀ tension ∈ Set.Icc (0 : ℝ) 250000000, ∀ shear ∈ Set.Icc (201400000 : ℝ) 250000000, ¬ Rule1 tension shear := by
  intro tension h1 shear h2
  exact meaningOpposite1 tension shear <|
    CheckedOpposite1.bySearch 0 (box := [side (0) (250000000) 1, side (201400000) (250000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.VonMisesCriterion
