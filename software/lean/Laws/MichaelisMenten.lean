/-
The Michaelis–Menten equation: an enzyme works at 90% of its top speed from nine times the Michaelis constant on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MichaelisMenten

/-- `share >= 0.9` -/
def Rule1 (substrate : ℝ) : Prop :=
  let michaelis : ℝ := 1
  michaelis + substrate ≠ 0 ∧
  let share : ℝ := substrate / (michaelis + substrate)
  share ≥ 0.9

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ substrate ∈ Set.Icc (0 : ℝ) 20, Rule1 substrate

theorem broken1_1 : ∀ substrate ∈ Set.Icc (0 : ℝ) 8.999, ¬ Rule1 substrate := by
  intro substrate h1 told
  have h : (Rule.lt
      (.div (.var 0) (.add (.num 1 1 1 (by norm_num)) (.var 0)))
      (.num 0.9 9 10 (by norm_num))).Holds (values [substrate]) :=
    Rule.bySearch _ 4
    (box := [side (0000) (8999) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ substrate ∈ Set.Icc (9.001 : ℝ) 20, Rule1 substrate := by
  intro substrate h1
  have h : (Rule.le
      (.num 0.9 9 10 (by norm_num))
      (.div (.var 0) (.add (.num 1 1 1 (by norm_num)) (.var 0)))).Holds (values [substrate]) :=
    Rule.bySearch _ 4
    (box := [side (9001) (20000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

end Aporia.MichaelisMenten
