/-
Bernoulli's equation and cavitation: water at 20 °C that flows at 2 m/s and atmospheric pressure boils in a throat where it reaches 14.2 m/s

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BernoulliCavitation

/-- `throat_pressure >= vapour_pressure` -/
def Rule1 (throat_speed : ℝ) : Prop :=
  let density : ℝ := 998.2
  let pressure : ℝ := 101325
  let vapour_pressure : ℝ := 2339
  let speed : ℝ := 2
  let throat_pressure : ℝ := pressure + 0.5 * density * (speed ^ 2 - throat_speed ^ 2)
  throat_pressure ≥ vapour_pressure

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ throat_speed ∈ Set.Icc (2 : ℝ) 30, Rule1 throat_speed

theorem holds1_1 : ∀ throat_speed ∈ Set.Icc (2 : ℝ) 14.224, Rule1 throat_speed := by
  intro throat_speed h1
  have h : (Rule.le
      (.num 2339 2339 1 (by norm_num))
      (.add (.num 101325 101325 1 (by norm_num)) (.mul (.mul (.num 0.5 5 10 (by norm_num)) (.num 998.2 9982 10 (by norm_num))) (.sub (.pow (.num 2 2 1 (by norm_num)) 2) (.pow (.var 0) 2))))).Holds (values [throat_speed]) :=
    Rule.byTree _
    (.cut 0 (227 * 2 ^ 124)
    (.cut 0 (7 * 2 ^ 129)
    (.cut 0 (3 * 2 ^ 130)
    (.cut 0 (1 * 2 ^ 131)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (113 * 2 ^ 125)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (3641 * 2 ^ 120)
    (.cut 0 (455 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (14565 * 2 ^ 118)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (2000) (14224) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

theorem broken1_2 : ∀ throat_speed ∈ Set.Icc (14.225 : ℝ) 30, ¬ Rule1 throat_speed := by
  intro throat_speed h1 told
  have h : (Rule.lt
      (.add (.num 101325 101325 1 (by norm_num)) (.mul (.mul (.num 0.5 5 10 (by norm_num)) (.num 998.2 9982 10 (by norm_num))) (.sub (.pow (.num 2 2 1 (by norm_num)) 2) (.pow (.var 0) 2))))
      (.num 2339 2339 1 (by norm_num))).Holds (values [throat_speed]) :=
    Rule.byTree _
    (.cut 0 (29 * 2 ^ 127)
    (.cut 0 (911 * 2 ^ 122)
    (.cut 0 (1821 * 2 ^ 121)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (57 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 132)
    (.cut 0 (15 * 2 ^ 128)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (14225) (30000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.BernoulliCavitation
