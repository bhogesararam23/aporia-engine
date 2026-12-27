/-
Van der Waals' equation and the critical point: above the critical temperature the pressure always falls with the volume; below it there are unstable states

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.VanDerWaals

/-- `slope <= 0` -/
def Rule1 (temperature : ℝ) (volume : ℝ) : Prop :=
  volume ^ 3 ≠ 0 ∧
  (3 * volume - 1) ^ 2 ≠ 0 ∧
  let slope : ℝ := 6 / volume ^ 3 - 24 * temperature / (3 * volume - 1) ^ 2
  slope ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ temperature ∈ Set.Icc (0.85 : ℝ) 1.15, ∀ volume ∈ Set.Icc (0.6 : ℝ) 3, Rule1 temperature volume

theorem holds1_box : ∀ temperature ∈ Set.Icc (1 : ℝ) 1.15, ∀ volume ∈ Set.Icc (1.625 : ℝ) 1.75, Rule1 temperature volume := by
  intro temperature h1 volume h2
  have h : (Rule.le
      (.sub (.div (.num 6 6 1 (by norm_num)) (.pow (.var 1) 3)) (.div (.mul (.num 24 24 1 (by norm_num)) (.var 0)) (.pow (.sub (.mul (.num 3 3 1 (by norm_num)) (.var 1)) (.num 1 1 1 (by norm_num))) 2)))
      (.num 0 0 1 (by norm_num))).Holds (values [temperature, volume]) :=
    Rule.byTree _
    (.leaf 11)
    (box := [side (100) (115) 100, side (1625) (1750) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact ⟨h.1.1.2.2, h.1.2.2.2, h.2.2⟩

theorem broken1_box : ∀ temperature ∈ Set.Icc (0.85 : ℝ) 0.9375, ∀ volume ∈ Set.Icc (1.0625 : ℝ) 1.125, ¬ Rule1 temperature volume := by
  intro temperature h1 volume h2 told
  have h : (Rule.lt
      (.num 0 0 1 (by norm_num))
      (.sub (.div (.num 6 6 1 (by norm_num)) (.pow (.var 1) 3)) (.div (.mul (.num 24 24 1 (by norm_num)) (.var 0)) (.pow (.sub (.mul (.num 3 3 1 (by norm_num)) (.var 1)) (.num 1 1 1 (by norm_num))) 2)))).Holds (values [temperature, volume]) :=
    Rule.byTree _
    (.leaf 11)
    (box := [side (8500) (9375) 10000, side (10625) (11250) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

end Aporia.VanDerWaals
