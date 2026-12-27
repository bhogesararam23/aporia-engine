/-
The moment magnitude of Hanks and Kanamori: one step of magnitude is about 32 times the energy, and two are exactly 1000 times

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MomentMagnitude

/-- `ratio >= 1000` -/
def Rule1 (magnitude : ℝ) : Prop :=
  0 < (10 : ℝ) ∧
  let ratio : ℝ := (10 : ℝ) ^ (1.5 * (magnitude - 4) : ℝ)
  ratio ≥ 1000

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ magnitude ∈ Set.Icc (5 : ℝ) 9, Rule1 magnitude

theorem broken1_1 : ∀ magnitude ∈ Set.Icc (5 : ℝ) 5.9999, ¬ Rule1 magnitude := by
  intro magnitude h1 told
  have h : (Rule.lt
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.num 1.5 15 10 (by norm_num)) (.sub (.var 0) (.num 4 4 1 (by norm_num)))))
      (.num 1000 1000 1 (by norm_num))).Holds (values [magnitude]) :=
    Rule.byTree _
    (.cut 0 (767 * 2 ^ 73)
    (.cut 0 (95 * 2 ^ 76)
    (.cut 0 (23 * 2 ^ 78)
    (.cut 0 (11 * 2 ^ 79)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (47 * 2 ^ 77)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (383 * 2 ^ 74)
    (.cut 0 (191 * 2 ^ 75)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (12287 * 2 ^ 69)
    (.cut 0 (3071 * 2 ^ 71)
    (.cut 0 (1535 * 2 ^ 72)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (6143 * 2 ^ 70)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (49151 * 2 ^ 67)
    (.cut 0 (24575 * 2 ^ 68)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))))
    (box := [side (50000) (59999) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ magnitude ∈ Set.Icc (6 : ℝ) 9, Rule1 magnitude := by
  intro magnitude h1
  have h : (Rule.le
      (.num 1000 1000 1 (by norm_num))
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.num 1.5 15 10 (by norm_num)) (.sub (.var 0) (.num 4 4 1 (by norm_num)))))).Holds (values [magnitude]) :=
    Rule.byTree _
    (.cut 0 (1 * 2 ^ 83)
    (.cut 0 (7 * 2 ^ 80)
    (.leaf 11)
    (.leaf 6))
    (.leaf 6))
    (box := [side (6) (9) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

end Aporia.MomentMagnitude
