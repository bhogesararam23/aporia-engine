/-
The birthday attack: a hash of 64 bits has the same value for two of n messages with a chance of at most 1% up to 609 million messages

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BirthdayAttack

/-- `chance <= 0.01` -/
def Rule1 (messages : ℝ) : Prop :=
  (2 ^ 65 : ℝ) ≠ 0 ∧
  let chance : ℝ := 1 - Real.exp (-messages ^ 2 / 2 ^ 65)
  chance ≤ 0.01

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ messages ∈ Set.Icc (1000000 : ℝ) 1000000000, Rule1 messages

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.sub (.num 1 1 1 (by norm_num)) (.exp (.div (.neg (.pow (.var 0) 2)) (.pow (.num 2 2 1 (by norm_num)) 65))))
      (.num 0.01 1 100 (by norm_num))

theorem meaning1 (messages : ℝ)
    (h : Checked1.Holds (values [messages])) : Rule1 messages :=
  ⟨h.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.01 1 100 (by norm_num))
      (.sub (.num 1 1 1 (by norm_num)) (.exp (.div (.neg (.pow (.var 0) 2)) (.pow (.num 2 2 1 (by norm_num)) 65))))

theorem meaningOpposite1 (messages : ℝ)
    (h : CheckedOpposite1.Holds (values [messages])) : ¬ Rule1 messages :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ messages ∈ Set.Icc (1000000 : ℝ) 608920000, Rule1 messages := by
  intro messages h1
  exact meaning1 messages <|
    Checked1.bySearch 0 (box := [side (1000000) (608920000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ messages ∈ Set.Icc (608930000 : ℝ) 1000000000, ¬ Rule1 messages := by
  intro messages h1
  exact meaningOpposite1 messages <|
    CheckedOpposite1.bySearch 0 (box := [side (608930000) (1000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.BirthdayAttack
