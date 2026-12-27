/-
The speed of a long wave: a tsunami runs at 200 m/s or faster where the sea is deeper than 4079 m

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TsunamiSpeed

/-- `speed >= 200 m/s` -/
def Rule1 (depth : ℝ) : Prop :=
  0 ≤ 9.80665 * (depth * 1000) ∧
  let speed : ℝ := Real.sqrt (9.80665 * (depth * 1000))
  speed ≥ 200

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ depth ∈ Set.Icc (0.1 : ℝ) 8, Rule1 depth

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 200 200 1 (by norm_num))
      (.sqrt (.mul (.num 9.80665 980665 100000 (by norm_num)) (.mul (.var 0) (.num 1000 1000 1 (by norm_num)))))

theorem meaning1 (depth : ℝ)
    (h : Checked1.Holds (values [depth])) : Rule1 depth :=
  ⟨h.2.1.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sqrt (.mul (.num 9.80665 980665 100000 (by norm_num)) (.mul (.var 0) (.num 1000 1000 1 (by norm_num)))))
      (.num 200 200 1 (by norm_num))

theorem meaningOpposite1 (depth : ℝ)
    (h : CheckedOpposite1.Holds (values [depth])) : ¬ Rule1 depth :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ depth ∈ Set.Icc (0.1 : ℝ) 4.0788, ¬ Rule1 depth := by
  intro depth h1
  exact meaningOpposite1 depth <|
    CheckedOpposite1.bySearch 0 (box := [side (1000) (40788) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ depth ∈ Set.Icc (4.0789 : ℝ) 8, Rule1 depth := by
  intro depth h1
  exact meaning1 depth <|
    Checked1.bySearch 0 (box := [side (40789) (80000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.TsunamiSpeed
