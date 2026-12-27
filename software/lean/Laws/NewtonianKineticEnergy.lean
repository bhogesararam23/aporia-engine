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

theorem broken1_2_part1 : ∀ speed ∈ Set.Icc (34598000 : ℝ) 35094000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (34598000) (35094000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part2 : ∀ speed ∈ Set.Icc (35094000 : ℝ) 35590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (35094000) (35590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part3 : ∀ speed ∈ Set.Icc (35590000 : ℝ) 36090000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (35590000) (36090000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part4 : ∀ speed ∈ Set.Icc (36090000 : ℝ) 36590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 2 (box := [side (36090000) (36590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part5 : ∀ speed ∈ Set.Icc (36590000 : ℝ) 37590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (36590000) (37590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part6 : ∀ speed ∈ Set.Icc (37590000 : ℝ) 38590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (37590000) (38590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part7 : ∀ speed ∈ Set.Icc (38590000 : ℝ) 39590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (38590000) (39590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part8 : ∀ speed ∈ Set.Icc (39590000 : ℝ) 40590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (39590000) (40590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part9 : ∀ speed ∈ Set.Icc (40590000 : ℝ) 41590000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (40590000) (41590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part10 : ∀ speed ∈ Set.Icc (41590000 : ℝ) 42600000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (41590000) (42600000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part11 : ∀ speed ∈ Set.Icc (42600000 : ℝ) 43620000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (42600000) (43620000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part12 : ∀ speed ∈ Set.Icc (43620000 : ℝ) 44650000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (43620000) (44650000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part13 : ∀ speed ∈ Set.Icc (44650000 : ℝ) 46700000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 4 (box := [side (44650000) (46700000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part14 : ∀ speed ∈ Set.Icc (46700000 : ℝ) 48750000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (46700000) (48750000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part15 : ∀ speed ∈ Set.Icc (48750000 : ℝ) 50800000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (48750000) (50800000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part16 : ∀ speed ∈ Set.Icc (50800000 : ℝ) 52850000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (50800000) (52850000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part17 : ∀ speed ∈ Set.Icc (52850000 : ℝ) 54900000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (52850000) (54900000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part18 : ∀ speed ∈ Set.Icc (54900000 : ℝ) 59000000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 4 (box := [side (54900000) (59000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part19 : ∀ speed ∈ Set.Icc (59000000 : ℝ) 63100000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (59000000) (63100000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part20 : ∀ speed ∈ Set.Icc (63100000 : ℝ) 67200000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (63100000) (67200000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part21 : ∀ speed ∈ Set.Icc (67200000 : ℝ) 75400000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 4 (box := [side (67200000) (75400000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part22 : ∀ speed ∈ Set.Icc (75400000 : ℝ) 83600000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (75400000) (83600000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part23 : ∀ speed ∈ Set.Icc (83600000 : ℝ) 100000000, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 3 (box := [side (83600000) (100000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ speed ∈ Set.Icc (34598000 : ℝ) 100000000, ¬ Rule1 speed := by
  intro speed h0
  rcases le_total speed 35094000 with k1 | k1
  · exact broken1_2_part1 speed ⟨h0.1, k1⟩
  rcases le_total speed 35590000 with k2 | k2
  · exact broken1_2_part2 speed ⟨k1, k2⟩
  rcases le_total speed 36090000 with k3 | k3
  · exact broken1_2_part3 speed ⟨k2, k3⟩
  rcases le_total speed 36590000 with k4 | k4
  · exact broken1_2_part4 speed ⟨k3, k4⟩
  rcases le_total speed 37590000 with k5 | k5
  · exact broken1_2_part5 speed ⟨k4, k5⟩
  rcases le_total speed 38590000 with k6 | k6
  · exact broken1_2_part6 speed ⟨k5, k6⟩
  rcases le_total speed 39590000 with k7 | k7
  · exact broken1_2_part7 speed ⟨k6, k7⟩
  rcases le_total speed 40590000 with k8 | k8
  · exact broken1_2_part8 speed ⟨k7, k8⟩
  rcases le_total speed 41590000 with k9 | k9
  · exact broken1_2_part9 speed ⟨k8, k9⟩
  rcases le_total speed 42600000 with k10 | k10
  · exact broken1_2_part10 speed ⟨k9, k10⟩
  rcases le_total speed 43620000 with k11 | k11
  · exact broken1_2_part11 speed ⟨k10, k11⟩
  rcases le_total speed 44650000 with k12 | k12
  · exact broken1_2_part12 speed ⟨k11, k12⟩
  rcases le_total speed 46700000 with k13 | k13
  · exact broken1_2_part13 speed ⟨k12, k13⟩
  rcases le_total speed 48750000 with k14 | k14
  · exact broken1_2_part14 speed ⟨k13, k14⟩
  rcases le_total speed 50800000 with k15 | k15
  · exact broken1_2_part15 speed ⟨k14, k15⟩
  rcases le_total speed 52850000 with k16 | k16
  · exact broken1_2_part16 speed ⟨k15, k16⟩
  rcases le_total speed 54900000 with k17 | k17
  · exact broken1_2_part17 speed ⟨k16, k17⟩
  rcases le_total speed 59000000 with k18 | k18
  · exact broken1_2_part18 speed ⟨k17, k18⟩
  rcases le_total speed 63100000 with k19 | k19
  · exact broken1_2_part19 speed ⟨k18, k19⟩
  rcases le_total speed 67200000 with k20 | k20
  · exact broken1_2_part20 speed ⟨k19, k20⟩
  rcases le_total speed 75400000 with k21 | k21
  · exact broken1_2_part21 speed ⟨k20, k21⟩
  rcases le_total speed 83600000 with k22 | k22
  · exact broken1_2_part22 speed ⟨k21, k22⟩
  exact broken1_2_part23 speed ⟨k22, h0.2⟩

end Aporia.NewtonianKineticEnergy
