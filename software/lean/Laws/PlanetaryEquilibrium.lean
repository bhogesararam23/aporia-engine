/-
The equilibrium temperature of a planet: without a greenhouse effect the Earth freezes for every albedo above 7.2%

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PlanetaryEquilibrium

/-- `absorbed >= radiated` -/
def Rule1 (albedo : ℝ) : Prop :=
  let sunlight : ℝ := 1361
  let freezing : ℝ := 273.15
  let absorbed : ℝ := sunlight * (1 - albedo) / 4
  let radiated : ℝ := 5670374419184429e-23 * freezing ^ 4
  absorbed ≥ radiated

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ albedo ∈ Set.Icc (0 : ℝ) 0.9, Rule1 albedo

theorem holds1_1 : ∀ albedo ∈ Set.Icc (0 : ℝ) 0.07227, Rule1 albedo := by
  intro albedo h1
  have h : (Rule.le
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.num 273.15 27315 100 (by norm_num)) 4))
      (.div (.mul (.num 1361 1361 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 4 4 1 (by norm_num)))).Holds (values [albedo]) :=
    Rule.byTree _
    (.cut 0 (9 * 2 ^ 121)
    (.cut 0 (1 * 2 ^ 124)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (37 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6)))
    (box := [side (000000) (7227) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

theorem broken1_2 : ∀ albedo ∈ Set.Icc (0.07228 : ℝ) 0.9, ¬ Rule1 albedo := by
  intro albedo h1 told
  have h : (Rule.lt
      (.div (.mul (.num 1361 1361 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 4 4 1 (by norm_num)))
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.num 273.15 27315 100 (by norm_num)) 4))).Holds (values [albedo]) :=
    Rule.byTree _
    (.cut 0 (75 * 2 ^ 118)
    (.cut 0 (593 * 2 ^ 115)
    (.cut 0 (2369 * 2 ^ 113)
    (.cut 0 (4737 * 2 ^ 112)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1185 * 2 ^ 114)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (149 * 2 ^ 117)
    (.cut 0 (297 * 2 ^ 116)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 125)
    (.cut 0 (5 * 2 ^ 122)
    (.cut 0 (19 * 2 ^ 120)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (3 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 127)
    (.cut 0 (1 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))))
    (box := [side (7228) (90000) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.PlanetaryEquilibrium
