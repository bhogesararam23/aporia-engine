/-
The inverse distance law of sound: a machine of 94 dB in one metre is below 60 dB from 50 m on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SoundDistanceLaw

/-- `level <= 60` -/
def Rule1 (distance : ℝ) : Prop :=
  0 < distance / 1 ∧
  let level : ℝ := 94 - 20 * Real.logb 10 (distance / 1)
  level ≤ 60

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ distance ∈ Set.Icc (1 : ℝ) 100, Rule1 distance

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.sub (.num 94 94 1 (by norm_num)) (.mul (.num 20 20 1 (by norm_num)) (.div (.log (.div (.var 0) (.num 1 1 1 (by norm_num)))) (.log (.num 10 10 1 (by norm_num))))))
      (.num 60 60 1 (by norm_num))

theorem meaning1 (distance : ℝ)
    (h : Checked1.Holds (values [distance])) : Rule1 distance :=
  ⟨h.1.2.2.1.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 60 60 1 (by norm_num))
      (.sub (.num 94 94 1 (by norm_num)) (.mul (.num 20 20 1 (by norm_num)) (.div (.log (.div (.var 0) (.num 1 1 1 (by norm_num)))) (.log (.num 10 10 1 (by norm_num))))))

theorem meaningOpposite1 (distance : ℝ)
    (h : CheckedOpposite1.Holds (values [distance])) : ¬ Rule1 distance :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ distance ∈ Set.Icc (1 : ℝ) 50.118, ¬ Rule1 distance := by
  intro distance h1
  exact meaningOpposite1 distance <|
    CheckedOpposite1.bySearch 0 (box := [side (1000) (50118) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ distance ∈ Set.Icc (50.119 : ℝ) 100, Rule1 distance := by
  intro distance h1
  exact meaning1 distance <|
    Checked1.bySearch 0 (box := [side (50119) (100000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.SoundDistanceLaw
