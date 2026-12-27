/-
Bayes' theorem and the base rate: a positive result of a test that is right in 99% of the ill and 95% of the healthy means illness only when more than 4.8% are ill

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BayesTheorem

/-- `ill_when_positive >= 0.5` -/
def Rule1 (prevalence : ℝ) : Prop :=
  let true_positive : ℝ := 0.99 * prevalence
  let false_positive : ℝ := 0.05 * (1 - prevalence)
  true_positive + false_positive ≠ 0 ∧
  let ill_when_positive : ℝ := true_positive / (true_positive + false_positive)
  ill_when_positive ≥ 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ prevalence ∈ Set.Icc (0 : ℝ) 0.2, Rule1 prevalence

theorem broken1_1 : ∀ prevalence ∈ Set.Icc (0 : ℝ) 0.04807, ¬ Rule1 prevalence := by
  intro prevalence h1 told
  have h : (Rule.lt
      (.div (.mul (.num 0.99 99 100 (by norm_num)) (.var 0)) (.add (.mul (.num 0.99 99 100 (by norm_num)) (.var 0)) (.mul (.num 0.05 5 100 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))))
      (.num 0.5 5 10 (by norm_num))).Holds (values [prevalence]) :=
    Rule.byTree _
    (.cut 0 (393 * 2 ^ 115)
    (.cut 0 (3 * 2 ^ 122)
    (.cut 0 (1 * 2 ^ 123)
    (.leaf 11)
    (.leaf 11))
    (.cut 0 (49 * 2 ^ 118)
    (.leaf 11)
    (.leaf 11)))
    (.cut 0 (1575 * 2 ^ 113)
    (.cut 0 (787 * 2 ^ 114)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11)))
    (box := [side (000000) (4807) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ prevalence ∈ Set.Icc (0.04808 : ℝ) 0.06249, Rule1 prevalence := by
  intro prevalence h1
  have h : (Rule.le
      (.num 0.5 5 10 (by norm_num))
      (.div (.mul (.num 0.99 99 100 (by norm_num)) (.var 0)) (.add (.mul (.num 0.99 99 100 (by norm_num)) (.var 0)) (.mul (.num 0.05 5 100 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))))).Holds (values [prevalence]) :=
    Rule.byTree _
    (.cut 0 (25 * 2 ^ 119)
    (.cut 0 (197 * 2 ^ 116)
    (.cut 0 (3151 * 2 ^ 112)
    (.leaf 11)
    (.leaf 11))
    (.cut 0 (99 * 2 ^ 117)
    (.leaf 11)
    (.leaf 11)))
    (.cut 0 (7 * 2 ^ 121)
    (.cut 0 (13 * 2 ^ 120)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11)))
    (box := [side (4808) (6249) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

theorem holds1_3 : ∀ prevalence ∈ Set.Icc (0.125 : ℝ) 0.2, Rule1 prevalence := by
  intro prevalence h1
  have h : (Rule.le
      (.num 0.5 5 10 (by norm_num))
      (.div (.mul (.num 0.99 99 100 (by norm_num)) (.var 0)) (.add (.mul (.num 0.99 99 100 (by norm_num)) (.var 0)) (.mul (.num 0.05 5 100 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))))).Holds (values [prevalence]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (125) (200) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

end Aporia.BayesTheorem
