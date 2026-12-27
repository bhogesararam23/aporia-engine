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

theorem holds1_1_part1 : ∀ speed ∈ Set.Icc (1000000 : ℝ) 1127000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (1000000) (1127000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part2 : ∀ speed ∈ Set.Icc (1127000 : ℝ) 1255000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (1127000) (1255000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part3 : ∀ speed ∈ Set.Icc (1255000 : ℝ) 1382000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (1255000) (1382000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part4 : ∀ speed ∈ Set.Icc (1382000 : ℝ) 1510000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (1382000) (1510000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part5 : ∀ speed ∈ Set.Icc (1510000 : ℝ) 1770000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 6 (box := [side (1510000) (1770000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part6 : ∀ speed ∈ Set.Icc (1770000 : ℝ) 2030000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (1770000) (2030000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part7 : ∀ speed ∈ Set.Icc (2030000 : ℝ) 2290000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (2030000) (2290000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part8 : ∀ speed ∈ Set.Icc (2290000 : ℝ) 2550000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (2290000) (2550000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part9 : ∀ speed ∈ Set.Icc (2550000 : ℝ) 2810000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (2550000) (2810000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part10 : ∀ speed ∈ Set.Icc (2810000 : ℝ) 3070000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (2810000) (3070000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part11 : ∀ speed ∈ Set.Icc (3070000 : ℝ) 3590000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 6 (box := [side (3070000) (3590000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part12 : ∀ speed ∈ Set.Icc (3590000 : ℝ) 4110000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (3590000) (4110000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part13 : ∀ speed ∈ Set.Icc (4110000 : ℝ) 4630000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (4110000) (4630000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part14 : ∀ speed ∈ Set.Icc (4630000 : ℝ) 5150000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (4630000) (5150000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part15 : ∀ speed ∈ Set.Icc (5150000 : ℝ) 5660000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (5150000) (5660000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part16 : ∀ speed ∈ Set.Icc (5660000 : ℝ) 6180000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (5660000) (6180000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part17 : ∀ speed ∈ Set.Icc (6180000 : ℝ) 7220000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 6 (box := [side (6180000) (7220000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part18 : ∀ speed ∈ Set.Icc (7220000 : ℝ) 8260000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (7220000) (8260000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part19 : ∀ speed ∈ Set.Icc (8260000 : ℝ) 9300000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (8260000) (9300000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part20 : ∀ speed ∈ Set.Icc (9300000 : ℝ) 10350000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (9300000) (10350000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part21 : ∀ speed ∈ Set.Icc (10350000 : ℝ) 11400000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (10350000) (11400000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part22 : ∀ speed ∈ Set.Icc (11400000 : ℝ) 12450000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (11400000) (12450000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part23 : ∀ speed ∈ Set.Icc (12450000 : ℝ) 13500000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (12450000) (13500000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part24 : ∀ speed ∈ Set.Icc (13500000 : ℝ) 14550000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (13500000) (14550000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part25 : ∀ speed ∈ Set.Icc (14550000 : ℝ) 15600000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (14550000) (15600000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part26 : ∀ speed ∈ Set.Icc (15600000 : ℝ) 16650000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (15600000) (16650000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part27 : ∀ speed ∈ Set.Icc (16650000 : ℝ) 17700000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (16650000) (17700000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part28 : ∀ speed ∈ Set.Icc (17700000 : ℝ) 19800000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (17700000) (19800000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part29 : ∀ speed ∈ Set.Icc (19800000 : ℝ) 21900000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (19800000) (21900000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part30 : ∀ speed ∈ Set.Icc (21900000 : ℝ) 22950000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (21900000) (22950000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part31 : ∀ speed ∈ Set.Icc (22950000 : ℝ) 24000000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (22950000) (24000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part32 : ∀ speed ∈ Set.Icc (24000000 : ℝ) 25050000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (24000000) (25050000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part33 : ∀ speed ∈ Set.Icc (25050000 : ℝ) 26100000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (25050000) (26100000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part34 : ∀ speed ∈ Set.Icc (26100000 : ℝ) 27160000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (26100000) (27160000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part35 : ∀ speed ∈ Set.Icc (27160000 : ℝ) 28220000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (27160000) (28220000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part36 : ∀ speed ∈ Set.Icc (28220000 : ℝ) 29280000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 5 (box := [side (28220000) (29280000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part37 : ∀ speed ∈ Set.Icc (29280000 : ℝ) 30340000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 4 (box := [side (29280000) (30340000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part38 : ∀ speed ∈ Set.Icc (30340000 : ℝ) 31400000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 4 (box := [side (30340000) (31400000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part39 : ∀ speed ∈ Set.Icc (31400000 : ℝ) 32460000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 4 (box := [side (31400000) (32460000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part40 : ∀ speed ∈ Set.Icc (32460000 : ℝ) 33520000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 4 (box := [side (32460000) (33520000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1_part41 : ∀ speed ∈ Set.Icc (33520000 : ℝ) 34597000, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 4 (box := [side (33520000) (34597000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_1 : ∀ speed ∈ Set.Icc (1000000 : ℝ) 34597000, Rule1 speed := by
  intro speed h0
  rcases le_total speed 1127000 with k1 | k1
  · exact holds1_1_part1 speed ⟨h0.1, k1⟩
  rcases le_total speed 1255000 with k2 | k2
  · exact holds1_1_part2 speed ⟨k1, k2⟩
  rcases le_total speed 1382000 with k3 | k3
  · exact holds1_1_part3 speed ⟨k2, k3⟩
  rcases le_total speed 1510000 with k4 | k4
  · exact holds1_1_part4 speed ⟨k3, k4⟩
  rcases le_total speed 1770000 with k5 | k5
  · exact holds1_1_part5 speed ⟨k4, k5⟩
  rcases le_total speed 2030000 with k6 | k6
  · exact holds1_1_part6 speed ⟨k5, k6⟩
  rcases le_total speed 2290000 with k7 | k7
  · exact holds1_1_part7 speed ⟨k6, k7⟩
  rcases le_total speed 2550000 with k8 | k8
  · exact holds1_1_part8 speed ⟨k7, k8⟩
  rcases le_total speed 2810000 with k9 | k9
  · exact holds1_1_part9 speed ⟨k8, k9⟩
  rcases le_total speed 3070000 with k10 | k10
  · exact holds1_1_part10 speed ⟨k9, k10⟩
  rcases le_total speed 3590000 with k11 | k11
  · exact holds1_1_part11 speed ⟨k10, k11⟩
  rcases le_total speed 4110000 with k12 | k12
  · exact holds1_1_part12 speed ⟨k11, k12⟩
  rcases le_total speed 4630000 with k13 | k13
  · exact holds1_1_part13 speed ⟨k12, k13⟩
  rcases le_total speed 5150000 with k14 | k14
  · exact holds1_1_part14 speed ⟨k13, k14⟩
  rcases le_total speed 5660000 with k15 | k15
  · exact holds1_1_part15 speed ⟨k14, k15⟩
  rcases le_total speed 6180000 with k16 | k16
  · exact holds1_1_part16 speed ⟨k15, k16⟩
  rcases le_total speed 7220000 with k17 | k17
  · exact holds1_1_part17 speed ⟨k16, k17⟩
  rcases le_total speed 8260000 with k18 | k18
  · exact holds1_1_part18 speed ⟨k17, k18⟩
  rcases le_total speed 9300000 with k19 | k19
  · exact holds1_1_part19 speed ⟨k18, k19⟩
  rcases le_total speed 10350000 with k20 | k20
  · exact holds1_1_part20 speed ⟨k19, k20⟩
  rcases le_total speed 11400000 with k21 | k21
  · exact holds1_1_part21 speed ⟨k20, k21⟩
  rcases le_total speed 12450000 with k22 | k22
  · exact holds1_1_part22 speed ⟨k21, k22⟩
  rcases le_total speed 13500000 with k23 | k23
  · exact holds1_1_part23 speed ⟨k22, k23⟩
  rcases le_total speed 14550000 with k24 | k24
  · exact holds1_1_part24 speed ⟨k23, k24⟩
  rcases le_total speed 15600000 with k25 | k25
  · exact holds1_1_part25 speed ⟨k24, k25⟩
  rcases le_total speed 16650000 with k26 | k26
  · exact holds1_1_part26 speed ⟨k25, k26⟩
  rcases le_total speed 17700000 with k27 | k27
  · exact holds1_1_part27 speed ⟨k26, k27⟩
  rcases le_total speed 19800000 with k28 | k28
  · exact holds1_1_part28 speed ⟨k27, k28⟩
  rcases le_total speed 21900000 with k29 | k29
  · exact holds1_1_part29 speed ⟨k28, k29⟩
  rcases le_total speed 22950000 with k30 | k30
  · exact holds1_1_part30 speed ⟨k29, k30⟩
  rcases le_total speed 24000000 with k31 | k31
  · exact holds1_1_part31 speed ⟨k30, k31⟩
  rcases le_total speed 25050000 with k32 | k32
  · exact holds1_1_part32 speed ⟨k31, k32⟩
  rcases le_total speed 26100000 with k33 | k33
  · exact holds1_1_part33 speed ⟨k32, k33⟩
  rcases le_total speed 27160000 with k34 | k34
  · exact holds1_1_part34 speed ⟨k33, k34⟩
  rcases le_total speed 28220000 with k35 | k35
  · exact holds1_1_part35 speed ⟨k34, k35⟩
  rcases le_total speed 29280000 with k36 | k36
  · exact holds1_1_part36 speed ⟨k35, k36⟩
  rcases le_total speed 30340000 with k37 | k37
  · exact holds1_1_part37 speed ⟨k36, k37⟩
  rcases le_total speed 31400000 with k38 | k38
  · exact holds1_1_part38 speed ⟨k37, k38⟩
  rcases le_total speed 32460000 with k39 | k39
  · exact holds1_1_part39 speed ⟨k38, k39⟩
  rcases le_total speed 33520000 with k40 | k40
  · exact holds1_1_part40 speed ⟨k39, k40⟩
  exact holds1_1_part41 speed ⟨k40, h0.2⟩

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
