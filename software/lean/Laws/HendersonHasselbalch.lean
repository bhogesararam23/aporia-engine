/-
The Henderson–Hasselbalch equation: an acetate buffer (pKa 4.76) stays between pH 3.76 and 5.76 while the ratio lies between 1/10 and 10

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HendersonHasselbalch

/-- `abs(ph-4.76) <= 1` -/
def Rule1 (ratio : ℝ) : Prop :=
  0 < ratio ∧
  let ph : ℝ := 4.76 + Real.logb 10 ratio
  |ph - 4.76| ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ ratio ∈ Set.Icc (0.01 : ℝ) 20, Rule1 ratio

theorem broken1_1 : ∀ ratio ∈ Set.Icc (0.01 : ℝ) 0.099, ¬ Rule1 ratio := by
  intro ratio h1 told
  have h : (Rule.lt
      (.num 1 1 1 (by norm_num))
      (.abs (.sub (.add (.num 4.76 476 100 (by norm_num)) (.div (.log (.var 0)) (.log (.num 10 10 1 (by norm_num))))) (.num 4.76 476 100 (by norm_num))))).Holds (values [ratio]) :=
    Rule.byTree _
    (.cut 0 (3 * 2 ^ 123)
    (.cut 0 (1 * 2 ^ 124)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (25 * 2 ^ 120)
    (.leaf 6)
    (.leaf 6)))
    (box := [side (10) (99) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ ratio ∈ Set.Icc (0.101 : ℝ) 10, Rule1 ratio := by
  intro ratio h1
  have h : (Rule.le
      (.abs (.sub (.add (.num 4.76 476 100 (by norm_num)) (.div (.log (.var 0)) (.log (.num 10 10 1 (by norm_num))))) (.num 4.76 476 100 (by norm_num))))
      (.num 1 1 1 (by norm_num))).Holds (values [ratio]) :=
    Rule.byTree _
    (.cut 0 (1 * 2 ^ 127)
    (.cut 0 (1 * 2 ^ 125)
    (.cut 0 (7 * 2 ^ 122)
    (.cut 0 (13 * 2 ^ 121)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 130)
    (.cut 0 (1 * 2 ^ 129)
    (.cut 0 (1 * 2 ^ 128)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 131)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (101) (10000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.1.2.1.2, h.2.2⟩

theorem broken1_3 : ∀ ratio ∈ Set.Icc (10.001 : ℝ) 20, ¬ Rule1 ratio := by
  intro ratio h1 told
  have h : (Rule.lt
      (.num 1 1 1 (by norm_num))
      (.abs (.sub (.add (.num 4.76 476 100 (by norm_num)) (.div (.log (.var 0)) (.log (.num 10 10 1 (by norm_num))))) (.num 4.76 476 100 (by norm_num))))).Holds (values [ratio]) :=
    Rule.byTree _
    (.cut 0 (81 * 2 ^ 125)
    (.cut 0 (641 * 2 ^ 122)
    (.cut 0 (2561 * 2 ^ 120)
    (.cut 0 (5121 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1281 * 2 ^ 121)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (161 * 2 ^ 124)
    (.cut 0 (321 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (11 * 2 ^ 128)
    (.cut 0 (21 * 2 ^ 127)
    (.cut 0 (41 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 132)
    (.cut 0 (3 * 2 ^ 130)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))))
    (box := [side (10001) (20000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.HendersonHasselbalch
