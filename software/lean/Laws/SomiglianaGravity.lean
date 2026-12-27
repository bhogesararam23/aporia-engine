/-
The gravity formula of 1980: gravity reaches its standard value of 9.80665 m/s² at a latitude of 45.5°

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SomiglianaGravity

/-- `gravity >= 9.80665 m/s^2` -/
def Rule1 (latitude : ℝ) : Prop :=
  let angle : ℝ := latitude * 17453292519943295e-18
  let gravity : ℝ := 9.780327 * (1 + 0.0053024 * Real.sin angle ^ 2 - 0.0000058 * Real.sin (2 * angle) ^ 2)
  gravity ≥ 9.80665

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ latitude ∈ Set.Icc (0 : ℝ) 90, Rule1 latitude

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 9.80665 980665 100000 (by norm_num))
      (.mul (.num 9.780327 9780327 1000000 (by norm_num)) (.sub (.add (.num 1 1 1 (by norm_num)) (.mul (.num 0.0053024 53024 10000000 (by norm_num)) (.pow (.sin (.mul (.var 0) (.num 17453292519943295e-18 17453292519943295 1000000000000000000 (by norm_num)))) 2))) (.mul (.num 0.0000058 58 10000000 (by norm_num)) (.pow (.sin (.mul (.num 2 2 1 (by norm_num)) (.mul (.var 0) (.num 17453292519943295e-18 17453292519943295 1000000000000000000 (by norm_num))))) 2))))

theorem meaning1 (latitude : ℝ)
    (h : Checked1.Holds (values [latitude])) : Rule1 latitude :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.mul (.num 9.780327 9780327 1000000 (by norm_num)) (.sub (.add (.num 1 1 1 (by norm_num)) (.mul (.num 0.0053024 53024 10000000 (by norm_num)) (.pow (.sin (.mul (.var 0) (.num 17453292519943295e-18 17453292519943295 1000000000000000000 (by norm_num)))) 2))) (.mul (.num 0.0000058 58 10000000 (by norm_num)) (.pow (.sin (.mul (.num 2 2 1 (by norm_num)) (.mul (.var 0) (.num 17453292519943295e-18 17453292519943295 1000000000000000000 (by norm_num))))) 2))))
      (.num 9.80665 980665 100000 (by norm_num))

theorem meaningOpposite1 (latitude : ℝ)
    (h : CheckedOpposite1.Holds (values [latitude])) : ¬ Rule1 latitude :=
  fun told => absurd told (not_le.2 h.2.2)

theorem broken1_1 : ∀ latitude ∈ Set.Icc (0 : ℝ) 45.497, ¬ Rule1 latitude := by
  intro latitude h1
  exact meaningOpposite1 latitude <|
    CheckedOpposite1.bySearch 1 (box := [side (0000) (45497) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ latitude ∈ Set.Icc (45.498 : ℝ) 90, Rule1 latitude := by
  intro latitude h1
  exact meaning1 latitude <|
    Checked1.bySearch 1 (box := [side (45498) (90000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.SomiglianaGravity
