/-
Amdahl's law: a program of which 95% runs in parallel is never 20 times as fast

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.AmdahlLaw

/-- `speedup < 20` -/
def Rule1 (processors : ℕ) : Prop :=
  (processors : ℝ) ≠ 0 ∧
  0.05 + 0.95 / (processors : ℝ) ≠ 0 ∧
  let speedup : ℝ := 1 / (0.05 + 0.95 / (processors : ℝ))
  speedup < 20

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ processors ∈ Set.Icc (1 : ℕ) 1000000, Rule1 processors

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.add (.num 0.05 5 100 (by norm_num)) (.div (.num 0.95 95 100 (by norm_num)) (.var 0))))
      (.num 20 20 1 (by norm_num))

theorem meaning1 (processors : ℕ)
    (h : Checked1.Holds (values [(processors : ℝ)])) : Rule1 processors :=
  ⟨h.1.2.1.2.2.2, h.1.2.2, h.2.2⟩

theorem claim1 : ∀ processors ∈ Set.Icc (1 : ℕ) 1000000, Rule1 processors := by
  intro processors h1
  exact meaning1 processors <|
    Checked1.bySearch 0 (box := [side (1) (1000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat processors whole_nil)
      (by decide +kernel)

end Aporia.AmdahlLaw
