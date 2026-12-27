/-
The Shannon–Hartley theorem: a line of 3 kHz carries more than 30 kbit/s only when the signal is over 1023 times stronger than the noise

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ShannonHartley

/-- `capacity <= 30 kHz` -/
def Rule1 (signal_to_noise : ℝ) : Prop :=
  0 < 1 + signal_to_noise ∧
  let capacity : ℝ := 3 * Real.logb 2 (1 + signal_to_noise)
  capacity ≤ 30

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ signal_to_noise ∈ Set.Icc (1 : ℝ) 2046, Rule1 signal_to_noise

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 3 3 1 (by norm_num)) (.div (.log (.add (.num 1 1 1 (by norm_num)) (.var 0))) (.log (.num 2 2 1 (by norm_num)))))
      (.num 30 30 1 (by norm_num))

theorem meaning1 (signal_to_noise : ℝ)
    (h : Checked1.Holds (values [signal_to_noise])) : Rule1 signal_to_noise :=
  ⟨h.1.2.1.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 30 30 1 (by norm_num))
      (.mul (.num 3 3 1 (by norm_num)) (.div (.log (.add (.num 1 1 1 (by norm_num)) (.var 0))) (.log (.num 2 2 1 (by norm_num)))))

theorem meaningOpposite1 (signal_to_noise : ℝ)
    (h : CheckedOpposite1.Holds (values [signal_to_noise])) : ¬ Rule1 signal_to_noise :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ signal_to_noise ∈ Set.Icc (1 : ℝ) 1022.9, Rule1 signal_to_noise := by
  intro signal_to_noise h1
  exact meaning1 signal_to_noise <|
    Checked1.bySearch 0 (box := [side (10) (10229) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ signal_to_noise ∈ Set.Icc (1023.1 : ℝ) 2046, ¬ Rule1 signal_to_noise := by
  intro signal_to_noise h1
  exact meaningOpposite1 signal_to_noise <|
    CheckedOpposite1.bySearch 0 (box := [side (10231) (20460) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.ShannonHartley
