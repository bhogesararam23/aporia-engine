/-
Doppler's effect: an approaching siren sounds a semitone higher from 69 km/h on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.DopplerEffect

/-- `heard >= 2^(1/12)` -/
def Rule1 (speed : ℝ) : Prop :=
  1 - speed * 5 / 18 / 340 ≠ 0 ∧
  let heard : ℝ := 1 / (1 - speed * 5 / 18 / 340)
  0 < (2 : ℝ) ∧
  heard ≥ (2 : ℝ) ^ (1 / 12 : ℝ)

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (0 : ℝ) 130, Rule1 speed

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.rpow (.num 2 2 1 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.num 12 12 1 (by norm_num))))
      (.div (.num 1 1 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.div (.div (.mul (.var 0) (.num 5 5 1 (by norm_num))) (.num 18 18 1 (by norm_num))) (.num 340 340 1 (by norm_num)))))

theorem meaning1 (speed : ℝ)
    (h : Checked1.Holds (values [speed])) : Rule1 speed :=
  ⟨h.2.1.2.2, h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.div (.div (.mul (.var 0) (.num 5 5 1 (by norm_num))) (.num 18 18 1 (by norm_num))) (.num 340 340 1 (by norm_num)))))
      (.rpow (.num 2 2 1 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.num 12 12 1 (by norm_num))))

theorem meaningOpposite1 (speed : ℝ)
    (h : CheckedOpposite1.Holds (values [speed])) : ¬ Rule1 speed :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ speed ∈ Set.Icc (0 : ℝ) 68.69, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 0 (box := [side (000) (6869) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ speed ∈ Set.Icc (68.7 : ℝ) 130, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 0 (box := [side (687) (1300) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.DopplerEffect
