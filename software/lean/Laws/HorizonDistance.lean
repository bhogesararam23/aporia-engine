/-
The distance to the horizon: the short formula √(2Rh) is within 0.01% of the true distance up to 2549 m of height

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HorizonDistance

/-- `ratio_squared >= 0.99980001` -/
def Rule1 (height : ℝ) : Prop :=
  let radius : ℝ := 6371000
  let short_squared : ℝ := 2 * radius * height
  let true_squared : ℝ := short_squared + height ^ 2
  true_squared ≠ 0 ∧
  let ratio_squared : ℝ := short_squared / true_squared
  ratio_squared ≥ 0.99980001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ height ∈ Set.Icc (1 : ℝ) 10000, Rule1 height

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0.99980001 99980001 100000000 (by norm_num))
      (.div (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.add (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.pow (.var 0) 2)))

theorem meaning1 (height : ℝ)
    (h : Checked1.Holds (values [height])) : Rule1 height :=
  ⟨h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.add (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 6371000 6371000 1 (by norm_num))) (.var 0)) (.pow (.var 0) 2)))
      (.num 0.99980001 99980001 100000000 (by norm_num))

theorem meaningOpposite1 (height : ℝ)
    (h : CheckedOpposite1.Holds (values [height])) : ¬ Rule1 height :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ height ∈ Set.Icc (2548.5 : ℝ) 2548.7, Rule1 height := by
  intro height h1
  exact meaning1 height <|
    Checked1.bySearch 0 (box := [side (25485) (25487) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part1 : ∀ height ∈ Set.Icc (2548.8 : ℝ) 2663, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (25488) (26630) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part2 : ∀ height ∈ Set.Icc (2663 : ℝ) 2778, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (2663) (2778) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part3 : ∀ height ∈ Set.Icc (2778 : ℝ) 2893, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (2778) (2893) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part4 : ∀ height ∈ Set.Icc (2893 : ℝ) 3009, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (2893) (3009) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part5 : ∀ height ∈ Set.Icc (3009 : ℝ) 3124, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (3009) (3124) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part6 : ∀ height ∈ Set.Icc (3124 : ℝ) 3239, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (3124) (3239) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part7 : ∀ height ∈ Set.Icc (3239 : ℝ) 3354, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (3239) (3354) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part8 : ∀ height ∈ Set.Icc (3354 : ℝ) 3470, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (3354) (3470) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part9 : ∀ height ∈ Set.Icc (3470 : ℝ) 3702, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (3470) (3702) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part10 : ∀ height ∈ Set.Icc (3702 : ℝ) 3935, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (3702) (3935) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part11 : ∀ height ∈ Set.Icc (3935 : ℝ) 4167, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (3935) (4167) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part12 : ∀ height ∈ Set.Icc (4167 : ℝ) 4400, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (4167) (4400) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part13 : ∀ height ∈ Set.Icc (4400 : ℝ) 4632, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (4400) (4632) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part14 : ∀ height ∈ Set.Icc (4632 : ℝ) 4865, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (4632) (4865) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part15 : ∀ height ∈ Set.Icc (4865 : ℝ) 5330, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (4865) (5330) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part16 : ∀ height ∈ Set.Icc (5330 : ℝ) 5800, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (5330) (5800) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part17 : ∀ height ∈ Set.Icc (5800 : ℝ) 6270, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (5800) (6270) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part18 : ∀ height ∈ Set.Icc (6270 : ℝ) 6735, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (6270) (6735) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part19 : ∀ height ∈ Set.Icc (6735 : ℝ) 7200, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (6735) (7200) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part20 : ∀ height ∈ Set.Icc (7200 : ℝ) 8130, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (7200) (8130) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part21 : ∀ height ∈ Set.Icc (8130 : ℝ) 9060, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (8130) (9060) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2_part22 : ∀ height ∈ Set.Icc (9060 : ℝ) 10000, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 8 (box := [side (9060) (10000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ height ∈ Set.Icc (2548.8 : ℝ) 10000, ¬ Rule1 height := by
  intro height h0
  rcases le_total height 2663 with k1 | k1
  · exact broken1_2_part1 height ⟨h0.1, k1⟩
  rcases le_total height 2778 with k2 | k2
  · exact broken1_2_part2 height ⟨k1, k2⟩
  rcases le_total height 2893 with k3 | k3
  · exact broken1_2_part3 height ⟨k2, k3⟩
  rcases le_total height 3009 with k4 | k4
  · exact broken1_2_part4 height ⟨k3, k4⟩
  rcases le_total height 3124 with k5 | k5
  · exact broken1_2_part5 height ⟨k4, k5⟩
  rcases le_total height 3239 with k6 | k6
  · exact broken1_2_part6 height ⟨k5, k6⟩
  rcases le_total height 3354 with k7 | k7
  · exact broken1_2_part7 height ⟨k6, k7⟩
  rcases le_total height 3470 with k8 | k8
  · exact broken1_2_part8 height ⟨k7, k8⟩
  rcases le_total height 3702 with k9 | k9
  · exact broken1_2_part9 height ⟨k8, k9⟩
  rcases le_total height 3935 with k10 | k10
  · exact broken1_2_part10 height ⟨k9, k10⟩
  rcases le_total height 4167 with k11 | k11
  · exact broken1_2_part11 height ⟨k10, k11⟩
  rcases le_total height 4400 with k12 | k12
  · exact broken1_2_part12 height ⟨k11, k12⟩
  rcases le_total height 4632 with k13 | k13
  · exact broken1_2_part13 height ⟨k12, k13⟩
  rcases le_total height 4865 with k14 | k14
  · exact broken1_2_part14 height ⟨k13, k14⟩
  rcases le_total height 5330 with k15 | k15
  · exact broken1_2_part15 height ⟨k14, k15⟩
  rcases le_total height 5800 with k16 | k16
  · exact broken1_2_part16 height ⟨k15, k16⟩
  rcases le_total height 6270 with k17 | k17
  · exact broken1_2_part17 height ⟨k16, k17⟩
  rcases le_total height 6735 with k18 | k18
  · exact broken1_2_part18 height ⟨k17, k18⟩
  rcases le_total height 7200 with k19 | k19
  · exact broken1_2_part19 height ⟨k18, k19⟩
  rcases le_total height 8130 with k20 | k20
  · exact broken1_2_part20 height ⟨k19, k20⟩
  rcases le_total height 9060 with k21 | k21
  · exact broken1_2_part21 height ⟨k20, k21⟩
  exact broken1_2_part22 height ⟨k21, h0.2⟩

end Aporia.HorizonDistance
