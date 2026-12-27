/-
The moment magnitude of Hanks and Kanamori: one step of magnitude is about 32 times the energy, and two are exactly 1000 times

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MomentMagnitude

/-- `ratio >= 1000` -/
def Rule1 (magnitude : ℝ) : Prop :=
  0 < (10 : ℝ) ∧
  let ratio : ℝ := (10 : ℝ) ^ (1.5 * (magnitude - 4) : ℝ)
  ratio ≥ 1000

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ magnitude ∈ Set.Icc (5 : ℝ) 9, Rule1 magnitude

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 1000 1000 1 (by norm_num))
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.num 1.5 15 10 (by norm_num)) (.sub (.var 0) (.num 4 4 1 (by norm_num)))))

theorem meaning1 (magnitude : ℝ)
    (h : Checked1.Holds (values [magnitude])) : Rule1 magnitude :=
  ⟨h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.num 1.5 15 10 (by norm_num)) (.sub (.var 0) (.num 4 4 1 (by norm_num)))))
      (.num 1000 1000 1 (by norm_num))

theorem meaningOpposite1 (magnitude : ℝ)
    (h : CheckedOpposite1.Holds (values [magnitude])) : ¬ Rule1 magnitude :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ magnitude ∈ Set.Icc (5 : ℝ) 5.9999, ¬ Rule1 magnitude := by
  intro magnitude h1
  exact meaningOpposite1 magnitude <|
    CheckedOpposite1.bySearch 0 (box := [side (50000) (59999) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ magnitude ∈ Set.Icc (6.0001 : ℝ) 9, Rule1 magnitude := by
  intro magnitude h1
  exact meaning1 magnitude <|
    Checked1.bySearch 0 (box := [side (60001) (90000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.MomentMagnitude
