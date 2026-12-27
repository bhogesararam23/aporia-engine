/-
The overshoot of a damped oscillator: a loop goes at most 5% past its target from a damping ratio of 0.69 on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.OvershootDamping

/-- `overshoot <= 0.05` -/
def Rule1 (damping : ℝ) : Prop :=
  0 ≤ 1 - damping ^ 2 ∧
  Real.sqrt (1 - damping ^ 2) ≠ 0 ∧
  let overshoot : ℝ := Real.exp (-Real.pi * damping / Real.sqrt (1 - damping ^ 2))
  overshoot ≤ 0.05

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ damping ∈ Set.Icc (0.1 : ℝ) 0.9, Rule1 damping

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.exp (.div (.mul (.neg .pi) (.var 0)) (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.var 0) 2)))))
      (.num 0.05 5 100 (by norm_num))

theorem meaning1 (damping : ℝ)
    (h : Checked1.Holds (values [damping])) : Rule1 damping :=
  ⟨h.1.2.1.2, h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.05 5 100 (by norm_num))
      (.exp (.div (.mul (.neg .pi) (.var 0)) (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.var 0) 2)))))

theorem meaningOpposite1 (damping : ℝ)
    (h : CheckedOpposite1.Holds (values [damping])) : ¬ Rule1 damping :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ damping ∈ Set.Icc (0.1 : ℝ) 0.6901, ¬ Rule1 damping := by
  intro damping h1
  exact meaningOpposite1 damping <|
    CheckedOpposite1.bySearch 0 (box := [side (1000) (6901) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ damping ∈ Set.Icc (0.69011 : ℝ) 0.9, Rule1 damping := by
  intro damping h1
  exact meaning1 damping <|
    Checked1.bySearch 0 (box := [side (69011) (90000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.OvershootDamping
