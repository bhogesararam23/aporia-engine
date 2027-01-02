/-
The equilibrium temperature of a planet: without a greenhouse effect the Earth freezes for every albedo above 7.2%

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PlanetaryEquilibrium

/-- `absorbed >= radiated` -/
def Rule1 (albedo : ℝ) : Prop :=
  let sunlight : ℝ := 1361
  let freezing : ℝ := 273.15
  let absorbed : ℝ := sunlight * (1 - albedo) / 4
  let radiated : ℝ := 5670374419184429e-23 * freezing ^ 4
  absorbed ≥ radiated

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ albedo ∈ Set.Icc (0 : ℝ) 0.9, Rule1 albedo

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.num 273.15 27315 100 (by norm_num)) 4))
      (.div (.mul (.num 1361 1361 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 4 4 1 (by norm_num)))

theorem meaning1 (albedo : ℝ)
    (h : Checked1.Holds (values [albedo])) : Rule1 albedo :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.mul (.num 1361 1361 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.num 4 4 1 (by norm_num)))
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.num 273.15 27315 100 (by norm_num)) 4))

theorem meaningOpposite1 (albedo : ℝ)
    (h : CheckedOpposite1.Holds (values [albedo])) : ¬ Rule1 albedo :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ albedo ∈ Set.Icc (0 : ℝ) 0.07227, Rule1 albedo := by
  intro albedo h1
  exact meaning1 albedo <|
    Checked1.bySearch 0 (box := [side (000000) (7227) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ albedo ∈ Set.Icc (0.07228 : ℝ) 0.9, ¬ Rule1 albedo := by
  intro albedo h1
  exact meaningOpposite1 albedo <|
    CheckedOpposite1.bySearch 0 (box := [side (7228) (90000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ albedo ∈ Set.Icc (0 : ℝ) 0.9, (Rule1 albedo ↔ albedo ≤ 1 - 5.670374419184429e-8 * 273.15^4 * 4 / 1361) := by
  intro albedo ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.PlanetaryEquilibrium
