/-
Carnot's theorem: no engine between 500 K and 300 K turns more than 40% of the heat into work

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CarnotEfficiency

/-- `entropy_made >= 0` -/
def Rule1 (efficiency : ℝ) : Prop :=
  let heat : ℝ := 1000
  let hot : ℝ := 500
  let cold : ℝ := 300
  cold ≠ 0 ∧
  hot ≠ 0 ∧
  let entropy_made : ℝ := heat * (1 - efficiency) / cold - heat / hot
  entropy_made ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ efficiency ∈ Set.Icc (0 : ℝ) 0.6, Rule1 efficiency

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.div (.mul (.num 1000 1000 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 300 300 1 (by norm_num))) (.div (.num 1000 1000 1 (by norm_num)) (.num 500 500 1 (by norm_num))))

theorem meaning1 (efficiency : ℝ)
    (h : Checked1.Holds (values [efficiency])) : Rule1 efficiency :=
  ⟨h.2.1.1.2.2, h.2.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.div (.mul (.num 1000 1000 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 300 300 1 (by norm_num))) (.div (.num 1000 1000 1 (by norm_num)) (.num 500 500 1 (by norm_num))))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (efficiency : ℝ)
    (h : CheckedOpposite1.Holds (values [efficiency])) : ¬ Rule1 efficiency :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ efficiency ∈ Set.Icc (0 : ℝ) 0.39999, Rule1 efficiency := by
  intro efficiency h1
  exact meaning1 efficiency <|
    Checked1.bySearch 0 (box := [side (000000) (39999) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ efficiency ∈ Set.Icc (0.40001 : ℝ) 0.6, ¬ Rule1 efficiency := by
  intro efficiency h1
  exact meaningOpposite1 efficiency <|
    CheckedOpposite1.bySearch 0 (box := [side (40001) (60000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ efficiency ∈ Set.Icc (0 : ℝ) 0.6, (Rule1 efficiency ↔ efficiency ≤ 0.4) := by
  intro efficiency ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.CarnotEfficiency
