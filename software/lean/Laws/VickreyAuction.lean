/-
Vickrey's auction: who pays the second highest bid does best to bid what the thing is worth

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.VickreyAuction

/-- `honest >= clever` -/
def Rule1 (worth : ℕ) (bid : ℕ) (other : ℕ) : Prop :=
  let honest : ℝ := if (worth : ℝ) > (other : ℝ) then (worth : ℝ) - (other : ℝ) else 0
  let clever : ℝ := if (bid : ℝ) > (other : ℝ) then (worth : ℝ) - (other : ℝ) else 0
  honest ≥ clever

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ worth ∈ Set.Icc (0 : ℕ) 12, ∀ bid ∈ Set.Icc (0 : ℕ) 12, ∀ other ∈ Set.Icc (0 : ℕ) 12, Rule1 worth bid other

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.iflt (.var 2) (.var 1) (.sub (.var 0) (.var 2)) (.num 0 0 1 (by norm_num)))
      (.iflt (.var 2) (.var 0) (.sub (.var 0) (.var 2)) (.num 0 0 1 (by norm_num)))

theorem meaning1 (worth : ℕ) (bid : ℕ) (other : ℕ)
    (h : Checked1.Holds (values [(worth : ℝ), (bid : ℝ), (other : ℝ)])) : Rule1 worth bid other :=
  h.2.2

theorem claim1 : ∀ worth ∈ Set.Icc (0 : ℕ) 12, ∀ bid ∈ Set.Icc (0 : ℕ) 12, ∀ other ∈ Set.Icc (0 : ℕ) 12, Rule1 worth bid other := by
  intro worth h1 bid h2 other h3
  exact meaning1 worth bid other <|
    Checked1.bySearch 12 (box := [side (0) (12) 1, side (0) (12) 1, side (0) (12) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h3.1)) (le_trans (Nat.cast_le.2 h3.2) (by norm_num))) inside_nil)))
      (whole_nat worth (whole_nat bid (whole_nat other whole_nil)))
      (by decide +kernel)

end Aporia.VickreyAuction
