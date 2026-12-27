/-
The escape velocity: a body leaves the Earth for good exactly from √(2GM/r) on, 11.18 km/s at the surface

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EscapeVelocity

/-- `energy >= 0` -/
def Rule1 (speed : ℝ) : Prop :=
  let gravitational_parameter : ℝ := 398600441800000
  let radius : ℝ := 6378100
  radius ≠ 0 ∧
  let energy : ℝ := speed ^ 2 / 2 - gravitational_parameter / radius
  energy ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (8000 : ℝ) 15000, Rule1 speed

theorem broken1_1 : ∀ speed ∈ Set.Icc (8000 : ℝ) 11179.9, ¬ Rule1 speed := by
  intro speed h1 told
  have h : (Rule.lt
      (.sub (.div (.pow (.var 0) 2) (.num 2 2 1 (by norm_num))) (.div (.num 398600441800000 398600441800000 1 (by norm_num)) (.num 6378100 6378100 1 (by norm_num))))
      (.num 0 0 1 (by norm_num))).Holds (values [speed]) :=
    Rule.bySearch _ 0
    (box := [side (80000) (111799) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ speed ∈ Set.Icc (11180 : ℝ) 15000, Rule1 speed := by
  intro speed h1
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.div (.pow (.var 0) 2) (.num 2 2 1 (by norm_num))) (.div (.num 398600441800000 398600441800000 1 (by norm_num)) (.num 6378100 6378100 1 (by norm_num))))).Holds (values [speed]) :=
    Rule.bySearch _ 0
    (box := [side (11180) (15000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2.2, h.2.2⟩

end Aporia.EscapeVelocity
