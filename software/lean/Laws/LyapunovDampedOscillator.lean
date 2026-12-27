/-
Lyapunov's stability theorem: the energy of a damped oscillator never rises

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LyapunovDampedOscillator

/-- `power <= 0` -/
def Rule1 (position : ℝ) (velocity : ℝ) : Prop :=
  let damping : ℝ := 0.3
  let power : ℝ := velocity * (-position - damping * velocity) + position * velocity
  power ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ position ∈ Set.Icc (-1 : ℝ) 1, ∀ velocity ∈ Set.Icc (-1 : ℝ) 1, Rule1 position velocity

theorem claim1 : ∀ position ∈ Set.Icc (-1 : ℝ) 1, ∀ velocity ∈ Set.Icc (-1 : ℝ) 1, Rule1 position velocity := by
  intro position h1 velocity h2
  have h : (Rule.le
      (.add (.mul (.var 1) (.sub (.neg (.var 0)) (.mul (.num 0.3 3 10 (by norm_num)) (.var 1)))) (.mul (.var 0) (.var 1)))
      (.num 0 0 1 (by norm_num))).Holds (values [position, velocity]) :=
    Rule.byTree _
    (.leaf 11)
    (box := [side (-1) (1) 1, side (-1) (1) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact h.2.2

end Aporia.LyapunovDampedOscillator
