/-
Snell's law and total reflection: light in glass (n = 1.5) leaves into air only up to 41.8° from the vertical

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TotalInternalReflection

/-- `sine_outside <= 1` -/
def Rule1 (angle : ℝ) : Prop :=
  let sine_outside : ℝ := 1.5 * Real.sin angle
  sine_outside ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ angle ∈ Set.Icc (0 : ℝ) 1.57, Rule1 angle

theorem holds1_1 : ∀ angle ∈ Set.Icc (0 : ℝ) 0.7297, Rule1 angle := by
  intro angle h1
  have h : (Rule.le
      (.mul (.num 1.5 15 10 (by norm_num)) (.sin (.var 0)))
      (.num 1 1 1 (by norm_num))).Holds (values [angle]) :=
    Rule.byTree _
    (.cut 0 (93 * 2 ^ 73)
    (.cut 0 (11 * 2 ^ 76)
    (.cut 0 (5 * 2 ^ 77)
    (.cut 0 (1 * 2 ^ 79)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (23 * 2 ^ 75)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (5977 * 2 ^ 67)
    (.cut 0 (747 * 2 ^ 70)
    (.cut 0 (373 * 2 ^ 71)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (11955 * 2 ^ 66)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (00000) (7297) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

theorem broken1_2 : ∀ angle ∈ Set.Icc (0.7298 : ℝ) 1.57, ¬ Rule1 angle := by
  intro angle h1 told
  have h : (Rule.lt
      (.num 1 1 1 (by norm_num))
      (.mul (.num 1.5 15 10 (by norm_num)) (.sin (.var 0)))).Holds (values [angle]) :=
    Rule.byTree _
    (.cut 0 (47 * 2 ^ 74)
    (.cut 0 (187 * 2 ^ 72)
    (.cut 0 (1495 * 2 ^ 69)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 80)
    (.cut 0 (3 * 2 ^ 78)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (7298) (15700) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.TotalInternalReflection
