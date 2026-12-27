/-
Jordan's inequality: sin x lies between 2x/π and x for x between 0 and π/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.JordanInequality

/-- `sine <= x` -/
def Rule1 (x : ℝ) : Prop :=
  let sine : ℝ := Real.sin x
  sine ≤ x

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (0.001 : ℝ) 1.57, Rule1 x

theorem claim1 : ∀ x ∈ Set.Icc (0.001 : ℝ) 1.57, Rule1 x := by
  intro x h1
  have h : (Rule.le
      (.sin (.var 0))
      (.var 0)).Holds (values [x]) :=
    Rule.byTree _
    (.leaf 11)
    (box := [side (1) (1570) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

/-- `sine >= chord` -/
def Rule2 (x : ℝ) : Prop :=
  let sine : ℝ := Real.sin x
  Real.pi ≠ 0 ∧
  let chord : ℝ := 2 / Real.pi * x
  sine ≥ chord

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ x ∈ Set.Icc (0.001 : ℝ) 1.57, Rule2 x

theorem claim2 : ∀ x ∈ Set.Icc (0.001 : ℝ) 1.57, Rule2 x := by
  intro x h1
  have h : (Rule.le
      (.mul (.div (.num 2 2 1 (by norm_num)) .pi) (.var 0))
      (.sin (.var 0))).Holds (values [x]) :=
    Rule.byTree _
    (.cut 0 (1 * 2 ^ 128)
    (.cut 0 (1 * 2 ^ 127)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (box := [side (1) (1570) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.1.2.2, h.2.2⟩

end Aporia.JordanInequality
