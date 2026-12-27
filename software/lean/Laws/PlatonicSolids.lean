/-
The five Platonic solids: p-sided faces, q at a corner, close to a solid exactly when 1/p + 1/q is more than 1/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PlatonicSolids

/-- `excess > 0` -/
def Rule1 (p : ℕ) (q : ℕ) : Prop :=
  let excess : ℝ := 2 * ((p : ℝ) + (q : ℝ)) - (p : ℝ) * (q : ℝ)
  excess > 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ p ∈ Set.Icc (3 : ℕ) 8, ∀ q ∈ Set.Icc (3 : ℕ) 8, Rule1 p q

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.num 0 0 1 (by norm_num))
      (.sub (.mul (.num 2 2 1 (by norm_num)) (.add (.var 0) (.var 1))) (.mul (.var 0) (.var 1)))

theorem meaning1 (p : ℕ) (q : ℕ)
    (h : Checked1.Holds (values [(p : ℝ), (q : ℝ)])) : Rule1 p q :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.le
      (.sub (.mul (.num 2 2 1 (by norm_num)) (.add (.var 0) (.var 1))) (.mul (.var 0) (.var 1)))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (p : ℕ) (q : ℕ)
    (h : CheckedOpposite1.Holds (values [(p : ℝ), (q : ℝ)])) : ¬ Rule1 p q :=
  fun told => absurd told (not_lt.2 h.2.2)

theorem holds1_box : ∀ p ∈ Set.Icc (3 : ℕ) 3, ∀ q ∈ Set.Icc (3 : ℕ) 4, Rule1 p q := by
  intro p h1 q h2
  exact meaning1 p q <|
    Checked1.bySearch 0 (box := [side (3) (3) 1, side (3) (4) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) inside_nil))
      (whole_nat p (whole_nat q whole_nil))
      (by decide +kernel)

theorem broken1_box : ∀ p ∈ Set.Icc (6 : ℕ) 8, ∀ q ∈ Set.Icc (3 : ℕ) 8, ¬ Rule1 p q := by
  intro p h1 q h2
  exact meaningOpposite1 p q <|
    CheckedOpposite1.bySearch 0 (box := [side (6) (8) 1, side (3) (8) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) inside_nil))
      (whole_nat p (whole_nat q whole_nil))
      (by decide +kernel)

end Aporia.PlatonicSolids
