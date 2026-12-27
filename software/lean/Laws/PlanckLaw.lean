/-
Planck's law and the Rayleigh–Jeans law: the classical energy of an oscillator is within 1% of Planck's only for photons far below kT

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PlanckLaw

/-- `planck_over_classical >= 0.99` -/
def Rule1 (frequency : ℝ) : Prop :=
  let temperature : ℝ := 300
  1380649e-29 * temperature ≠ 0 ∧
  let x : ℝ := 662607015e-42 * frequency / (1380649e-29 * temperature)
  Real.exp x - 1 ≠ 0 ∧
  let planck_over_classical : ℝ := x / (Real.exp x - 1)
  planck_over_classical ≥ 0.99

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ frequency ∈ Set.Icc (10000000000 : ℝ) 1000000000000, Rule1 frequency

theorem holds1_1 : ∀ frequency ∈ Set.Icc (10000000000 : ℝ) 125430000000, Rule1 frequency := by
  intro frequency h1
  have h : (Rule.le
      (.num 0.99 99 100 (by norm_num))
      (.div (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num)))) (.sub (.exp (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num))))) (.num 1 1 1 (by norm_num))))).Holds (values [frequency]) :=
    Rule.bySearch _ 11
    (box := [side (10000000000) (125430000000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.1.2.2, h.2.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ frequency ∈ Set.Icc (125440000000 : ℝ) 1000000000000, ¬ Rule1 frequency := by
  intro frequency h1 told
  have h : (Rule.lt
      (.div (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num)))) (.sub (.exp (.div (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1380649e-29 1380649 100000000000000000000000000000 (by norm_num)) (.num 300 300 1 (by norm_num))))) (.num 1 1 1 (by norm_num))))
      (.num 0.99 99 100 (by norm_num))).Holds (values [frequency]) :=
    Rule.bySearch _ 10
    (box := [side (125440000000) (1000000000000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

end Aporia.PlanckLaw
