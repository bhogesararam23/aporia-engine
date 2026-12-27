/-
The distance to the horizon: the short formula √(2Rh) is within 0.01% of the true distance up to 2549 m of height

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HorizonDistance

/-- `ratio_squared >= 0.99980001` -/
def Rule1 (height : ℝ) : Prop :=
  let radius : ℝ := 6371000
  let short_squared : ℝ := 2 * radius * height
  let true_squared : ℝ := short_squared + height ^ 2
  true_squared ≠ 0 ∧
  let ratio_squared : ℝ := short_squared / true_squared
  ratio_squared ≥ 0.99980001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ height ∈ Set.Icc (1 : ℝ) 10000, Rule1 height

theorem holds1_1 : ∀ height ∈ Set.Icc (2548.5 : ℝ) 2548.7, Rule1 height := by
  intro height h1
  have h : (Rule.le
      (.num 0.99980001 99980001 100000000 (by norm_num))
      (.div (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.add (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.pow (.var 0) 2)))).Holds (values [height]) :=
    Rule.byTree _
    (.leaf 11)
    (box := [side (25485) (25487) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ height ∈ Set.Icc (2548.8 : ℝ) 2549, ¬ Rule1 height := by
  intro height h1 told
  have h : (Rule.lt
      (.div (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.add (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.pow (.var 0) 2)))
      (.num 0.99980001 99980001 100000000 (by norm_num))).Holds (values [height]) :=
    Rule.byTree _
    (.cut 0 (20391 * 2 ^ 125)
    (.cut 0 (40781 * 2 ^ 124)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (box := [side (25488) (25490) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.HorizonDistance
