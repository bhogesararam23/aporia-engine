/-
The Rayleigh criterion: a telescope tells two stars one arcsecond apart in green light from 13.8 cm of aperture on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RayleighCriterion

/-- `resolved <= separation` -/
def Rule1 (aperture : ℝ) : Prop :=
  let wavelength : ℝ := 0.00000055
  let separation : ℝ := Real.pi / 648000
  aperture ≠ 0 ∧
  let resolved : ℝ := 1.22 * wavelength / aperture
  resolved ≤ separation

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ aperture ∈ Set.Icc (0.01 : ℝ) 1, Rule1 aperture

theorem broken1_1 : ∀ aperture ∈ Set.Icc (0.01 : ℝ) 0.1384, ¬ Rule1 aperture := by
  intro aperture h1 told
  have h : (Rule.lt
      (.div .pi (.num 648000 648000 1 (by norm_num)))
      (.div (.mul (.num 1.22 122 100 (by norm_num)) (.num 0.00000055 55 100000000 (by norm_num))) (.var 0))).Holds (values [aperture]) :=
    Rule.byTree _
    (.cut 0 (283 * 2 ^ 69)
    (.cut 0 (35 * 2 ^ 72)
    (.cut 0 (17 * 2 ^ 73)
    (.cut 0 (1 * 2 ^ 77)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (141 * 2 ^ 70)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (2267 * 2 ^ 66)
    (.cut 0 (1133 * 2 ^ 67)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (4535 * 2 ^ 65)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (100) (1384) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ aperture ∈ Set.Icc (0.13841 : ℝ) 1, Rule1 aperture := by
  intro aperture h1
  have h : (Rule.le
      (.div (.mul (.num 1.22 122 100 (by norm_num)) (.num 0.00000055 55 100000000 (by norm_num))) (.var 0))
      (.div .pi (.num 648000 648000 1 (by norm_num)))).Holds (values [aperture]) :=
    Rule.byTree _
    (.cut 0 (5 * 2 ^ 75)
    (.cut 0 (71 * 2 ^ 71)
    (.cut 0 (567 * 2 ^ 68)
    (.cut 0 (9071 * 2 ^ 64)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (9 * 2 ^ 74)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 78)
    (.cut 0 (3 * 2 ^ 76)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 79)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (13841) (100000) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.2, h.2.2⟩

end Aporia.RayleighCriterion
