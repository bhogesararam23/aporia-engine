/-
Kepler's third law: an orbit takes less than a sidereal day exactly below the geostationary radius of 42 164 km

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.KeplerThirdLaw

/-- `period <= day` -/
def Rule1 (radius : ℝ) : Prop :=
  let gravitational_parameter : ℝ := 398600441800000
  let day : ℝ := 86164.0905
  gravitational_parameter ≠ 0 ∧
  0 ≤ radius ^ 3 / gravitational_parameter ∧
  let period : ℝ := 2 * Real.pi * Real.sqrt (radius ^ 3 / gravitational_parameter)
  period ≤ day

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ radius ∈ Set.Icc (7000000 : ℝ) 50000000, Rule1 radius

theorem holds1_1 : ∀ radius ∈ Set.Icc (7000000 : ℝ) 42164000, Rule1 radius := by
  intro radius h1
  have h : (Rule.le
      (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.sqrt (.div (.pow (.var 0) 3) (.num 398600441800000 398600441800000 1 (by norm_num)))))
      (.num 86164.0905 861640905 10000 (by norm_num))).Holds (values [radius]) :=
    Rule.byTree _
    (.cut 0 (10293 * 2 ^ 140)
    (.cut 0 (321 * 2 ^ 145)
    (.cut 0 (5 * 2 ^ 151)
    (.cut 0 (1 * 2 ^ 153)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (2573 * 2 ^ 142)
    (.cut 0 (643 * 2 ^ 144)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (82351 * 2 ^ 137)
    (.cut 0 (41175 * 2 ^ 138)
    (.cut 0 (20587 * 2 ^ 139)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (164703 * 2 ^ 136)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (7000000) (42164000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.1.2.2, h.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ radius ∈ Set.Icc (42165000 : ℝ) 50000000, ¬ Rule1 radius := by
  intro radius h1 told
  have h : (Rule.lt
      (.num 86164.0905 861640905 10000 (by norm_num))
      (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.sqrt (.div (.pow (.var 0) 3) (.num 398600441800000 398600441800000 1 (by norm_num)))))).Holds (values [radius]) :=
    Rule.byTree _
    (.cut 0 (41 * 2 ^ 148)
    (.cut 0 (161 * 2 ^ 146)
    (.cut 0 (1287 * 2 ^ 143)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (81 * 2 ^ 147)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (11 * 2 ^ 150)
    (.cut 0 (21 * 2 ^ 149)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (42165000) (50000000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

end Aporia.KeplerThirdLaw
