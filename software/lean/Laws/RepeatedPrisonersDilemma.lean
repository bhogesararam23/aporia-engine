/-
Cooperation in the repeated prisoner's dilemma: the threat to stop cooperating works exactly when the future counts for at least (T - R)/(T - P)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RepeatedPrisonersDilemma

/-- `cooperate >= betray` -/
def Rule1 (discount : ℝ) : Prop :=
  1 - discount ≠ 0 ∧
  let cooperate : ℝ := 3 / (1 - discount)
  1 - discount ≠ 0 ∧
  let betray : ℝ := 5 + discount * 1 / (1 - discount)
  cooperate ≥ betray

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ discount ∈ Set.Icc (0 : ℝ) 0.99, Rule1 discount

theorem broken1_1 : ∀ discount ∈ Set.Icc (0 : ℝ) 0.49999, ¬ Rule1 discount := by
  intro discount h1 told
  have h : (Rule.lt
      (.div (.num 3 3 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))
      (.add (.num 5 5 1 (by norm_num)) (.div (.mul (.var 0) (.num 1 1 1 (by norm_num))) (.sub (.num 1 1 1 (by norm_num)) (.var 0))))).Holds (values [discount]) :=
    Rule.byTree _
    (.cut 0 (255 * 2 ^ 119)
    (.cut 0 (15 * 2 ^ 123)
    (.cut 0 (3 * 2 ^ 125)
    (.cut 0 (1 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (7 * 2 ^ 124)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (63 * 2 ^ 121)
    (.cut 0 (31 * 2 ^ 122)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (127 * 2 ^ 120)
    (.leaf 6)
    (.leaf 6))))
    (.cut 0 (4095 * 2 ^ 115)
    (.cut 0 (1023 * 2 ^ 117)
    (.cut 0 (511 * 2 ^ 118)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (2047 * 2 ^ 116)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (16383 * 2 ^ 113)
    (.cut 0 (8191 * 2 ^ 114)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (32767 * 2 ^ 112)
    (.leaf 6)
    (.leaf 6)))))
    (box := [side (000000) (49999) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

end Aporia.RepeatedPrisonersDilemma
