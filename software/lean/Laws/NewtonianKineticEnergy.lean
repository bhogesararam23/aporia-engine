/-
The Lorentz factor and Newton's kinetic energy: ½mv² is within 1% of the relativistic value up to 11.5% of the speed of light

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NewtonianKineticEnergy

/-- `ratio >= 0.99` -/
def Rule1 (speed : ℝ) : Prop :=
  299792458 ≠ 0 ∧
  let beta_squared : ℝ := (speed / 299792458) ^ 2
  0 ≤ 1 - beta_squared ∧
  let root : ℝ := Real.sqrt (1 - beta_squared)
  root * (1 + root) ≠ 0 ∧
  let lorentz_minus_one : ℝ := beta_squared / (root * (1 + root))
  lorentz_minus_one ≠ 0 ∧
  let ratio : ℝ := 0.5 * beta_squared / lorentz_minus_one
  ratio ≥ 0.99

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (1000000 : ℝ) 100000000, Rule1 speed

theorem holds1_1 : ∀ speed ∈ Set.Icc (34472000 : ℝ) 34597000, Rule1 speed := by
  intro speed h1
  have h : (Rule.le
      (.num 0.99 99 100 (by norm_num))
      (.div (.mul (.num 0.5 5 10 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)) (.div (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2) (.mul (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2))) (.add (.num 1 1 1 (by norm_num)) (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)))))))).Holds (values [speed]) :=
    Rule.byTree _
    (.cut 0 (2111 * 2 ^ 142)
    (.cut 0 (1055 * 2 ^ 143)
    (.cut 0 (527 * 2 ^ 144)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (.cut 0 (16893 * 2 ^ 139)
    (.cut 0 (4223 * 2 ^ 141)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11)))
    (box := [side (34472000) (34597000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.1.2.2.2, h.2.1.2.1.2.1.1.2, h.2.1.2.1.2.2, h.2.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ speed ∈ Set.Icc (34598000 : ℝ) 34603000, ¬ Rule1 speed := by
  intro speed h1 told
  have h : (Rule.lt
      (.div (.mul (.num 0.5 5 10 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)) (.div (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2) (.mul (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2))) (.add (.num 1 1 1 (by norm_num)) (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)))))))
      (.num 0.99 99 100 (by norm_num))).Holds (values [speed]) :=
    Rule.byTree _
    (.cut 0 (8447 * 2 ^ 140)
    (.leaf 11)
    (.leaf 11))
    (box := [side (34598000) (34603000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2.2.2.2 (not_le.2 h.2.2)

end Aporia.NewtonianKineticEnergy
