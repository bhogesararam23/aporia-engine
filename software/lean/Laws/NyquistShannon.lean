/-
The sampling theorem of Nyquist and Shannon: a tone sampled 48 000 times a second keeps its frequency exactly up to 24 kHz

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NyquistShannon

/-- `difference <= nothing` -/
def Rule1 (frequency : ℝ) : Prop :=
  let rate : ℝ := 48000
  rate ≠ 0 ∧
  let folded : ℝ := |frequency - rate * nearest (frequency / rate)|
  let difference : ℝ := |folded - frequency|
  let nothing : ℝ := 0.000001
  difference ≤ nothing

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ frequency ∈ Set.Icc (0 : ℝ) 40000, Rule1 frequency

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.000001 1 1000000 (by norm_num))
      (.abs (.sub (.abs (.sub (.var 0) (.mul (.num 48000 48000 1 (by norm_num)) (.round (.div (.var 0) (.num 48000 48000 1 (by norm_num))))))) (.var 0)))

theorem meaningOpposite1 (frequency : ℝ)
    (h : CheckedOpposite1.Holds (values [frequency])) : ¬ Rule1 frequency :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ frequency ∈ Set.Icc (24001 : ℝ) 40000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 0 (box := [side (24001) (40000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.NyquistShannon
