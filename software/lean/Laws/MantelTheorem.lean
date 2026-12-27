/-
Mantel's theorem: a graph without a triangle has at most n²/4 edges, which the one with two halves of a and b corners never passes

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MantelTheorem

/-- `4*edges <= corners^2` -/
def Rule1 (a : ℕ) (b : ℕ) : Prop :=
  let edges : ℝ := (a : ℝ) * (b : ℝ)
  let corners : ℝ := (a : ℝ) + (b : ℝ)
  4 * edges ≤ corners ^ 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (1 : ℕ) 60, ∀ b ∈ Set.Icc (1 : ℕ) 60, Rule1 a b

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 4 4 1 (by norm_num)) (.mul (.var 0) (.var 1)))
      (.pow (.add (.var 0) (.var 1)) 2)

theorem meaning1 (a : ℕ) (b : ℕ)
    (h : Checked1.Holds (values [(a : ℝ), (b : ℝ)])) : Rule1 a b :=
  h.2.2

theorem claim1 : ∀ a ∈ Set.Icc (1 : ℕ) 60, ∀ b ∈ Set.Icc (1 : ℕ) 60, Rule1 a b := by
  intro a h1 b h2
  exact meaning1 a b <|
    Checked1.bySearch 11 (box := [side (1) (60) 1, side (1) (60) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) inside_nil))
      (whole_nat a (whole_nat b whole_nil))
      (by decide +kernel)

end Aporia.MantelTheorem
