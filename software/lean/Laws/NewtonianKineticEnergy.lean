/-
The Lorentz factor and Newton's kinetic energy: ½mv² is within 1% of the relativistic value up to 11.5% of the speed of light

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NewtonianKineticEnergy

/-- `ratio >= 0.99` -/
def Rule1 (speed : ℝ) : Prop :=
  (299792458 : ℝ) ≠ 0 ∧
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

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0.99 99 100 (by norm_num))
      (.div (.mul (.num 0.5 5 10 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)) (.div (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2) (.mul (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2))) (.add (.num 1 1 1 (by norm_num)) (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)))))))

theorem meaning1 (speed : ℝ)
    (h : Checked1.Holds (values [speed])) : Rule1 speed :=
  ⟨h.2.1.1.2.2.2, h.2.1.2.1.2.1.1.2, h.2.1.2.1.2.2, h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.mul (.num 0.5 5 10 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)) (.div (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2) (.mul (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2))) (.add (.num 1 1 1 (by norm_num)) (.sqrt (.sub (.num 1 1 1 (by norm_num)) (.pow (.div (.var 0) (.num 299792458 299792458 1 (by norm_num))) 2)))))))
      (.num 0.99 99 100 (by norm_num))

theorem meaningOpposite1 (speed : ℝ)
    (h : CheckedOpposite1.Holds (values [speed])) : ¬ Rule1 speed :=
  fun told => absurd told.2.2.2.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ speed ∈ Set.Icc (34472000 : ℝ) 34597000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 1 (box := [side (34472000) (34597000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part1 : ∀ speed ∈ Set.Icc (34598000 : ℝ) 36590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 5 (box := [side (34598000) (36590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part2 : ∀ speed ∈ Set.Icc (36590000 : ℝ) 38590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 4 (box := [side (36590000) (38590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part3 : ∀ speed ∈ Set.Icc (38590000 : ℝ) 40590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 4 (box := [side (38590000) (40590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part4 : ∀ speed ∈ Set.Icc (40590000 : ℝ) 42600000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 4 (box := [side (40590000) (42600000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part5 : ∀ speed ∈ Set.Icc (42600000 : ℝ) 46700000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 5 (box := [side (42600000) (46700000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part6 : ∀ speed ∈ Set.Icc (46700000 : ℝ) 50800000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 4 (box := [side (46700000) (50800000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part7 : ∀ speed ∈ Set.Icc (50800000 : ℝ) 67200000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 6 (box := [side (50800000) (67200000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part8 : ∀ speed ∈ Set.Icc (67200000 : ℝ) 100000000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 6 (box := [side (67200000) (100000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ speed ∈ Set.Icc (34598000 : ℝ) 100000000, ¬ Rule1 speed := by
  intro speed h0
  rcases le_total speed 36590000 with k1 | k1
  · exact broken1_2_part1 speed ⟨h0.1, k1⟩
  rcases le_total speed 38590000 with k2 | k2
  · exact broken1_2_part2 speed ⟨k1, k2⟩
  rcases le_total speed 40590000 with k3 | k3
  · exact broken1_2_part3 speed ⟨k2, k3⟩
  rcases le_total speed 42600000 with k4 | k4
  · exact broken1_2_part4 speed ⟨k3, k4⟩
  rcases le_total speed 46700000 with k5 | k5
  · exact broken1_2_part5 speed ⟨k4, k5⟩
  rcases le_total speed 50800000 with k6 | k6
  · exact broken1_2_part6 speed ⟨k5, k6⟩
  rcases le_total speed 67200000 with k7 | k7
  · exact broken1_2_part7 speed ⟨k6, k7⟩
  exact broken1_2_part8 speed ⟨k7, h0.2⟩

end Aporia.NewtonianKineticEnergy
