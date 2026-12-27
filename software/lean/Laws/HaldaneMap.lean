/-
Haldane's map function: two genes on one chromosome are separated in fewer than half of the offspring, however far apart they are

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HaldaneMap

/-- `separated < 0.5` -/
def Rule1 (distance : ℝ) : Prop :=
  let separated : ℝ := (1 - Real.exp (-2 * distance)) / 2
  separated < 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ distance ∈ Set.Icc (0 : ℝ) 5, Rule1 distance

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.div (.sub (.num 1 1 1 (by norm_num)) (.exp (.mul (.neg (.num 2 2 1 (by norm_num))) (.var 0)))) (.num 2 2 1 (by norm_num)))
      (.num 0.5 5 10 (by norm_num))

theorem meaning1 (distance : ℝ)
    (h : Checked1.Holds (values [distance])) : Rule1 distance :=
  h.2.2

theorem claim1 : ∀ distance ∈ Set.Icc (0 : ℝ) 5, Rule1 distance := by
  intro distance h1
  exact meaning1 distance <|
    Checked1.bySearch 0 (box := [side (0) (5) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.HaldaneMap
