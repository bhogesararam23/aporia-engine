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

theorem holds1_1 : ∀ substrate ∈ Set.Icc (9.001 : ℝ) 10, Rule1 substrate := by
  intro substrate h1
  have h : (Rule.le
      (.num 0.9 9 10 (by norm_num))
      (.div (.var 0) (.add (.num 1 1 1 (by norm_num)) (.var 0)))).Holds (values [substrate]) :=
    Rule.byTree _
    (.cut 0 (289 * 2 ^ 123)
    (.cut 0 (1153 * 2 ^ 121)
    (.cut 0 (2305 * 2 ^ 120)
    (.cut 0 (4609 * 2 ^ 119)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (.cut 0 (577 * 2 ^ 122)
    (.leaf 11)
    (.leaf 11)))
    (.cut 0 (37 * 2 ^ 126)
    (.cut 0 (73 * 2 ^ 125)
    (.cut 0 (145 * 2 ^ 124)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (.cut 0 (19 * 2 ^ 127)
    (.leaf 11)
    (.leaf 11))))
    (box := [side (9001) (10000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

theorem holds1_2 : ∀ substrate ∈ Set.Icc (16 : ℝ) 20, Rule1 substrate := by
  intro substrate h1
  have h : (Rule.le
      (.num 0.9 9 10 (by norm_num))
      (.div (.var 0) (.add (.num 1 1 1 (by norm_num)) (.var 0)))).Holds (values [substrate]) :=
    Rule.byTree _
    (.leaf 11)
    (box := [side (16) (20) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

end Aporia.MichaelisMenten
