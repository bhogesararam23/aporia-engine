/-
Coulomb's law of friction: a block stays on a slope exactly while tan θ is at most the coefficient of friction

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CoulombFriction

/-- `tan(angle) <= friction` -/
def Rule1 (angle : ℝ) : Prop :=
  let friction : ℝ := 0.5
  Real.cos angle ≠ 0 ∧
  Real.tan angle ≤ friction

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ angle ∈ Set.Icc (0 : ℝ) 1.2, Rule1 angle

theorem holds1_1 : ∀ angle ∈ Set.Icc (0 : ℝ) 0.4636, Rule1 angle := by
  intro angle h1
  have h : (Rule.le
      (.tan (.var 0))
      (.num 0.5 5 10 (by norm_num))).Holds (values [angle]) :=
    Rule.byTree _
    (.cut 0 (29 * 2 ^ 122)
    (.cut 0 (3 * 2 ^ 125)
    (.cut 0 (1 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (7 * 2 ^ 124)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (237 * 2 ^ 119)
    (.cut 0 (59 * 2 ^ 121)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (949 * 2 ^ 117)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (00000) (4636) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2, h.2.2⟩

theorem broken1_2 : ∀ angle ∈ Set.Icc (0.4637 : ℝ) 1.2, ¬ Rule1 angle := by
  intro angle h1 told
  have h : (Rule.lt
      (.num 0.5 5 10 (by norm_num))
      (.tan (.var 0))).Holds (values [angle]) :=
    Rule.byTree _
    (.cut 0 (119 * 2 ^ 120)
    (.cut 0 (475 * 2 ^ 118)
    (.cut 0 (3799 * 2 ^ 115)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 127)
    (.cut 0 (15 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (4637) (12000) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.CoulombFriction
