/-
Euler's critical load: a steel rod 1 cm thick and 1 m long buckles under 969 N

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EulerBuckling

/-- `load <= critical` -/
def Rule1 (load : ℝ) : Prop :=
  let stiffness : ℝ := 200000000000
  let diameter : ℝ := 0.01
  let length : ℝ := 1
  let second_moment : ℝ := Real.pi * diameter ^ 4 / 64
  length ^ 2 ≠ 0 ∧
  let critical : ℝ := Real.pi ^ 2 * stiffness * second_moment / length ^ 2
  load ≤ critical

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ load ∈ Set.Icc (0 : ℝ) 2000, Rule1 load

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.var 0)
      (.div (.mul (.mul (.pow .pi 2) (.num 200000000000 200000000000 1 (by norm_num))) (.div (.mul .pi (.pow (.num 0.01 1 100 (by norm_num)) 4)) (.num 64 64 1 (by norm_num)))) (.pow (.num 1 1 1 (by norm_num)) 2))

theorem meaning1 (load : ℝ)
    (h : Checked1.Holds (values [load])) : Rule1 load :=
  ⟨h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.mul (.mul (.pow .pi 2) (.num 200000000000 200000000000 1 (by norm_num))) (.div (.mul .pi (.pow (.num 0.01 1 100 (by norm_num)) 4)) (.num 64 64 1 (by norm_num)))) (.pow (.num 1 1 1 (by norm_num)) 2))
      (.var 0)

theorem meaningOpposite1 (load : ℝ)
    (h : CheckedOpposite1.Holds (values [load])) : ¬ Rule1 load :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ load ∈ Set.Icc (0 : ℝ) 968.9, Rule1 load := by
  intro load h1
  exact meaning1 load <|
    Checked1.bySearch 0 (box := [side (00) (9689) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ load ∈ Set.Icc (969 : ℝ) 2000, ¬ Rule1 load := by
  intro load h1
  exact meaningOpposite1 load <|
    CheckedOpposite1.bySearch 0 (box := [side (969) (2000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.EulerBuckling
