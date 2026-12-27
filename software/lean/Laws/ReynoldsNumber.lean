/-
Reynolds' criterion for laminar flow in a pipe: water in a pipe 2 cm wide flows in layers up to 11.5 cm/s

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ReynoldsNumber

/-- `reynolds <= 2300` -/
def Rule1 (speed : ℝ) : Prop :=
  let density : ℝ := 998.2
  let viscosity : ℝ := 0.001002
  let diameter : ℝ := 0.02
  viscosity ≠ 0 ∧
  let reynolds : ℝ := density * speed * diameter / viscosity
  reynolds ≤ 2300

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (0 : ℝ) 0.5, Rule1 speed

theorem holds1_1 : ∀ speed ∈ Set.Icc (0 : ℝ) 0.11543, Rule1 speed := by
  intro speed h1
  have h : (Rule.le
      (.div (.mul (.mul (.num 998.2 9982 10 (by norm_num)) (.var 0)) (.num 0.02 2 100 (by norm_num))) (.num 0.001002 1002 1000000 (by norm_num)))
      (.num 2300 2300 1 (by norm_num))).Holds (values [speed]) :=
    Rule.byTree _
    (.cut 0 (29 * 2 ^ 120)
    (.cut 0 (3 * 2 ^ 123)
    (.cut 0 (1 * 2 ^ 124)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (7 * 2 ^ 122)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (945 * 2 ^ 115)
    (.cut 0 (59 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1891 * 2 ^ 114)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (000000) (11543) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ speed ∈ Set.Icc (0.11544 : ℝ) 0.5, ¬ Rule1 speed := by
  intro speed h1 told
  have h : (Rule.lt
      (.num 2300 2300 1 (by norm_num))
      (.div (.mul (.mul (.num 998.2 9982 10 (by norm_num)) (.var 0)) (.num 0.02 2 100 (by norm_num))) (.num 0.001002 1002 1000000 (by norm_num)))).Holds (values [speed]) :=
    Rule.byTree _
    (.cut 0 (119 * 2 ^ 118)
    (.cut 0 (473 * 2 ^ 116)
    (.cut 0 (3783 * 2 ^ 113)
    (.cut 0 (15131 * 2 ^ 111)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (237 * 2 ^ 117)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 125)
    (.cut 0 (15 * 2 ^ 121)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (11544) (50000) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.ReynoldsNumber
