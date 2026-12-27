/-
The Stefan–Boltzmann law: a black body radiates more than sunlight brings to the Earth (1361 W/m²) exactly above 393.6 K

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.StefanBoltzmann

/-- `radiated >= sunlight` -/
def Rule1 (temperature : ℝ) : Prop :=
  let sunlight : ℝ := 1361
  let radiated : ℝ := 5670374419184429e-23 * temperature ^ 4
  radiated ≥ sunlight

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ temperature ∈ Set.Icc (100 : ℝ) 500, Rule1 temperature

theorem broken1_1 : ∀ temperature ∈ Set.Icc (100 : ℝ) 393.6, ¬ Rule1 temperature := by
  intro temperature h1 told
  have h : (Rule.lt
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.var 0) 4))
      (.num 1361 1361 1 (by norm_num))).Holds (values [temperature]) :=
    Rule.byTree _
    (.cut 0 (393 * 2 ^ 80)
    (.cut 0 (3 * 2 ^ 87)
    (.cut 0 (1 * 2 ^ 88)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (49 * 2 ^ 83)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (6297 * 2 ^ 76)
    (.cut 0 (787 * 2 ^ 79)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (12595 * 2 ^ 75)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (1000) (3936) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

theorem holds1_2 : ∀ temperature ∈ Set.Icc (393.61 : ℝ) 500, Rule1 temperature := by
  intro temperature h1
  have h : (Rule.le
      (.num 1361 1361 1 (by norm_num))
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.var 0) 4))).Holds (values [temperature]) :=
    Rule.byTree _
    (.cut 0 (99 * 2 ^ 82)
    (.cut 0 (1575 * 2 ^ 78)
    (.cut 0 (3149 * 2 ^ 77)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (197 * 2 ^ 81)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (13 * 2 ^ 85)
    (.cut 0 (25 * 2 ^ 84)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (7 * 2 ^ 86)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (39361) (50000) 100])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

end Aporia.StefanBoltzmann
