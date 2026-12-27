/-
The Beer–Lambert law: a dye of 5000 m²/mol in 1 cm lets at least 10% of the light through up to 0.02 mol/m³

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BeerLambert

/-- `transmitted >= 0.1` -/
def Rule1 (concentration : ℝ) : Prop :=
  let absorption : ℝ := 5000
  let path : ℝ := 0.01
  0 < (10 : ℝ) ∧
  let transmitted : ℝ := (10 : ℝ) ^ (-absorption * concentration * path : ℝ)
  transmitted ≥ 0.1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ concentration ∈ Set.Icc (0 : ℝ) 0.1, Rule1 concentration

theorem holds1_1 : ∀ concentration ∈ Set.Icc (0 : ℝ) 0.01999, Rule1 concentration := by
  intro concentration h1
  have h : (Rule.le
      (.num 0.1 1 10 (by norm_num))
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.mul (.neg (.num 5000 5000 1 (by norm_num))) (.var 0)) (.num 0.01 1 100 (by norm_num))))).Holds (values [concentration]) :=
    Rule.byTree _
    (.cut 0 (163 * 2 ^ 67)
    (.cut 0 (5 * 2 ^ 72)
    (.cut 0 (1 * 2 ^ 74)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (81 * 2 ^ 68)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (655 * 2 ^ 65)
    (.cut 0 (327 * 2 ^ 66)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (000000) (1999) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ concentration ∈ Set.Icc (0.02001 : ℝ) 0.1, ¬ Rule1 concentration := by
  intro concentration h1 told
  have h : (Rule.lt
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.mul (.neg (.num 5000 5000 1 (by norm_num))) (.var 0)) (.num 0.01 1 100 (by norm_num))))
      (.num 0.1 1 10 (by norm_num))).Holds (values [concentration]) :=
    Rule.byTree _
    (.cut 0 (3 * 2 ^ 73)
    (.cut 0 (21 * 2 ^ 70)
    (.cut 0 (41 * 2 ^ 69)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (11 * 2 ^ 71)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 76)
    (.cut 0 (1 * 2 ^ 75)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (2001) (10000) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.BeerLambert
