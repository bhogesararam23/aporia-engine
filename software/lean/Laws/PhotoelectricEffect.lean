/-
Einstein's photoelectric equation: light frees electrons from sodium (2.28 eV) exactly above 551 THz

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PhotoelectricEffect

/-- `kinetic_energy >= 0` -/
def Rule1 (frequency : ℝ) : Prop :=
  let voltage : ℝ := 2.28
  let work_function : ℝ := 1602176634e-28 * voltage
  let kinetic_energy : ℝ := 662607015e-42 * frequency - work_function
  kinetic_energy ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ frequency ∈ Set.Icc (3e14 : ℝ) 1e15, Rule1 frequency

theorem broken1_1 : ∀ frequency ∈ Set.Icc (3e14 : ℝ) 551300000000000, ¬ Rule1 frequency := by
  intro frequency h1 told
  have h : (Rule.lt
      (.sub (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1602176634e-28 1602176634 10000000000000000000000000000 (by norm_num)) (.num 2.28 228 100 (by norm_num))))
      (.num 0 0 1 (by norm_num))).Holds (values [frequency]) :=
    Rule.byTree _
    (.cut 0 (2005 * 2 ^ 166)
    (.cut 0 (31 * 2 ^ 172)
    (.cut 0 (7 * 2 ^ 174)
    (.cut 0 (3 * 2 ^ 175)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (15 * 2 ^ 173)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (501 * 2 ^ 168)
    (.cut 0 (125 * 2 ^ 170)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (64179 * 2 ^ 161)
    (.cut 0 (32089 * 2 ^ 162)
    (.cut 0 (4011 * 2 ^ 165)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (256719 * 2 ^ 159)
    (.cut 0 (128359 * 2 ^ 160)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))))
    (box := [side (300000000000000) (551300000000000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

theorem holds1_2 : ∀ frequency ∈ Set.Icc (551310000000000 : ℝ) 1e15, Rule1 frequency := by
  intro frequency h1
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1602176634e-28 1602176634 10000000000000000000000000000 (by norm_num)) (.num 2.28 228 100 (by norm_num))))).Holds (values [frequency]) :=
    Rule.byTree _
    (.cut 0 (251 * 2 ^ 169)
    (.cut 0 (1003 * 2 ^ 167)
    (.cut 0 (8023 * 2 ^ 164)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 177)
    (.cut 0 (63 * 2 ^ 171)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (551310000000000) (1000000000000000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

end Aporia.PhotoelectricEffect
