/-
The law of radioactive decay: at least a thousandth of the carbon-14 is left for 57 100 years, which is about the reach of radiocarbon dating

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RadioactiveDecay

/-- `left >= 0.001` -/
def Rule1 (age : ℝ) : Prop :=
  let half_life : ℝ := 2092882.5
  half_life ≠ 0 ∧
  let left : ℝ := Real.exp (-Real.log 2 * age / half_life)
  left ≥ 0.001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ age ∈ Set.Icc (0 : ℝ) 29220000, Rule1 age

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0.001 1 1000 (by norm_num))
      (.exp (.div (.mul (.neg (.log (.num 2 2 1 (by norm_num)))) (.var 0)) (.num 2092882.5 20928825 10 (by norm_num))))

theorem meaning1 (age : ℝ)
    (h : Checked1.Holds (values [age])) : Rule1 age :=
  ⟨h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.exp (.div (.mul (.neg (.log (.num 2 2 1 (by norm_num)))) (.var 0)) (.num 2092882.5 20928825 10 (by norm_num))))
      (.num 0.001 1 1000 (by norm_num))

theorem meaningOpposite1 (age : ℝ)
    (h : CheckedOpposite1.Holds (values [age])) : ¬ Rule1 age :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ age ∈ Set.Icc (0 : ℝ) 20857000, Rule1 age := by
  intro age h1
  exact meaning1 age <|
    Checked1.bySearch 0 (box := [side (0) (20857000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ age ∈ Set.Icc (20858000 : ℝ) 29220000, ¬ Rule1 age := by
  intro age h1
  exact meaningOpposite1 age <|
    CheckedOpposite1.bySearch 0 (box := [side (20858000) (29220000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.RadioactiveDecay
