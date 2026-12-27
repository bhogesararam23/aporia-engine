/-
Von Neumann's stability condition for the heat equation: the explicit scheme is stable for the shortest wave exactly when D·Δt/Δx² is at most 1/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HeatEquationStep

/-- `growth >= -1` -/
def Rule1 (step : ℝ) : Prop :=
  let diffusivity : ℝ := 0.0001
  let spacing : ℝ := 0.01
  spacing ^ 2 ≠ 0 ∧
  let ratio : ℝ := diffusivity * step / spacing ^ 2
  let growth : ℝ := 1 - 4 * ratio
  growth ≥ -1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ step ∈ Set.Icc (0 : ℝ) 1, Rule1 step

theorem holds1_1 : ∀ step ∈ Set.Icc (0 : ℝ) 0.4999, Rule1 step := by
  intro step h1
  have h : (Rule.le
      (.neg (.num 1 1 1 (by norm_num)))
      (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 4 4 1 (by norm_num)) (.div (.mul (.num 0.0001 1 10000 (by norm_num)) (.var 0)) (.pow (.num 0.01 1 100 (by norm_num)) 2))))).Holds (values [step]) :=
    Rule.byTree _
    (.cut 0 (127 * 2 ^ 120)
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
    (.leaf 6)))
    (.cut 0 (1023 * 2 ^ 117)
    (.cut 0 (511 * 2 ^ 118)
    (.cut 0 (255 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (4095 * 2 ^ 115)
    (.cut 0 (2047 * 2 ^ 116)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))))
    (box := [side (00000) (4999) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2.2.2, h.2.2⟩

end Aporia.HeatEquationStep
