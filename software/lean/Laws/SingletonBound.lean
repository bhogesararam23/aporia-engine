/-
The Singleton bound: a code of 255 symbols corrects 16 of them only when at most 223 carry data, which the Reed–Solomon code reaches

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SingletonBound

/-- `2*16 <= spare` -/
def Rule1 (data : ℕ) : Prop :=
  let spare : ℝ := 255 - (data : ℝ)
  2 * 16 ≤ spare

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ data ∈ Set.Icc (200 : ℕ) 254, Rule1 data

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 2 2 1 (by norm_num)) (.num 16 16 1 (by norm_num)))
      (.sub (.num 255 255 1 (by norm_num)) (.var 0))

theorem meaning1 (data : ℕ)
    (h : Checked1.Holds (values [(data : ℝ)])) : Rule1 data :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.num 255 255 1 (by norm_num)) (.var 0))
      (.mul (.num 2 2 1 (by norm_num)) (.num 16 16 1 (by norm_num)))

theorem meaningOpposite1 (data : ℕ)
    (h : CheckedOpposite1.Holds (values [(data : ℝ)])) : ¬ Rule1 data :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ data ∈ Set.Icc (200 : ℕ) 223, Rule1 data := by
  intro data h1
  exact meaning1 data <|
    Checked1.bySearch 0 (box := [side (200) (223) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat data whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ data ∈ Set.Icc (224 : ℕ) 254, ¬ Rule1 data := by
  intro data h1
  exact meaningOpposite1 data <|
    CheckedOpposite1.bySearch 0 (box := [side (224) (254) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat data whole_nil)
      (by decide +kernel)

end Aporia.SingletonBound
