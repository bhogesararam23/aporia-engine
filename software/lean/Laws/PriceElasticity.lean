/-
The price elasticity of demand: with a demand of 100 - 2p a higher price brings in more money exactly up to 25

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PriceElasticity

/-- `marginal_revenue >= 0` -/
def Rule1 (price : ℝ) : Prop :=
  let marginal_revenue : ℝ := 100 - 4 * price
  marginal_revenue ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ price ∈ Set.Icc (0 : ℝ) 50, Rule1 price

theorem holds1_1 : ∀ price ∈ Set.Icc (0 : ℝ) 25, Rule1 price := by
  intro price h1
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.num 100 100 1 (by norm_num)) (.mul (.num 4 4 1 (by norm_num)) (.var 0)))).Holds (values [price]) :=
    Rule.byTree _
    (.cut 0 (3 * 2 ^ 131)
    (.cut 0 (1 * 2 ^ 132)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (box := [side (0) (25) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

theorem broken1_2 : ∀ price ∈ Set.Icc (25.001 : ℝ) 50, ¬ Rule1 price := by
  intro price h1 told
  have h : (Rule.lt
      (.sub (.num 100 100 1 (by norm_num)) (.mul (.num 4 4 1 (by norm_num)) (.var 0)))
      (.num 0 0 1 (by norm_num))).Holds (values [price]) :=
    Rule.byTree _
    (.cut 0 (201 * 2 ^ 125)
    (.cut 0 (1601 * 2 ^ 122)
    (.cut 0 (6401 * 2 ^ 120)
    (.cut 0 (12801 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (3201 * 2 ^ 121)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (401 * 2 ^ 124)
    (.cut 0 (801 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (13 * 2 ^ 129)
    (.cut 0 (51 * 2 ^ 127)
    (.cut 0 (101 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 133)
    (.cut 0 (7 * 2 ^ 130)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))))
    (box := [side (25001) (50000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.PriceElasticity
