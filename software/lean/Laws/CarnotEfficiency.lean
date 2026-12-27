/-
Carnot's theorem: no engine between 500 K and 300 K turns more than 40% of the heat into work

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CarnotEfficiency

/-- `entropy_made >= 0` -/
def Rule1 (efficiency : ℝ) : Prop :=
  let heat : ℝ := 1000
  let hot : ℝ := 500
  let cold : ℝ := 300
  cold ≠ 0 ∧
  hot ≠ 0 ∧
  let entropy_made : ℝ := heat * (1 - efficiency) / cold - heat / hot
  entropy_made ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ efficiency ∈ Set.Icc (0 : ℝ) 0.6, Rule1 efficiency

theorem holds1_1 : ∀ efficiency ∈ Set.Icc (0 : ℝ) 0.39999, Rule1 efficiency := by
  intro efficiency h1
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.div (.mul (.num 1000 1000 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 300 300 1 (by norm_num))) (.div (.num 1000 1000 1 (by norm_num)) (.num 500 500 1 (by norm_num))))).Holds (values [efficiency]) :=
    Rule.byTree _
    (.cut 0 (51 * 2 ^ 121)
    (.cut 0 (3 * 2 ^ 125)
    (.cut 0 (1 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (25 * 2 ^ 122)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (819 * 2 ^ 117)
    (.cut 0 (409 * 2 ^ 118)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (6553 * 2 ^ 114)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (000000) (39999) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.1.2.2, h.2.1.2.2.2, h.2.2⟩

theorem broken1_2 : ∀ efficiency ∈ Set.Icc (0.40001 : ℝ) 0.6, ¬ Rule1 efficiency := by
  intro efficiency h1 told
  have h : (Rule.lt
      (.sub (.div (.mul (.num 1000 1000 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 300 300 1 (by norm_num))) (.div (.num 1000 1000 1 (by norm_num)) (.num 500 500 1 (by norm_num))))
      (.num 0 0 1 (by norm_num))).Holds (values [efficiency]) :=
    Rule.byTree _
    (.cut 0 (103 * 2 ^ 120)
    (.cut 0 (1639 * 2 ^ 116)
    (.cut 0 (3277 * 2 ^ 115)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (205 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (7 * 2 ^ 124)
    (.cut 0 (13 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 127)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (40001) (60000) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

end Aporia.CarnotEfficiency
