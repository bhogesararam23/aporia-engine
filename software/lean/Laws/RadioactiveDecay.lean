/-
The law of radioactive decay: at least a thousandth of the carbon-14 is left for 57 100 years, which is about the reach of radiocarbon dating

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RadioactiveDecay

/-- `left >= 0.001` -/
def Rule1 (age : ℝ) : Prop :=
  let half_life : ℝ := 2092882.5
  half_life ≠ 0 ∧
  let left : ℝ := Real.exp (-Real.log 2 * age / half_life)
  left ≥ 0.001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ age ∈ Set.Icc (0 : ℝ) 29220000, Rule1 age

theorem holds1_1 : ∀ age ∈ Set.Icc (0 : ℝ) 20857000, Rule1 age := by
  intro age h1
  have h : (Rule.le
      (.num 0.001 1 1000 (by norm_num))
      (.exp (.div (.mul (.neg (.log (.num 2 2 1 (by norm_num)))) (.var 0)) (.num 2092882.5 20928825 10 (by norm_num))))).Holds (values [age]) :=
    Rule.byTree _
    (.cut 0 (39 * 2 ^ 147)
    (.cut 0 (9 * 2 ^ 149)
    (.cut 0 (1 * 2 ^ 152)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (19 * 2 ^ 148)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (159 * 2 ^ 145)
    (.cut 0 (79 * 2 ^ 146)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1273 * 2 ^ 142)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (0) (20857000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ age ∈ Set.Icc (20858000 : ℝ) 29220000, ¬ Rule1 age := by
  intro age h1 told
  have h : (Rule.lt
      (.exp (.div (.mul (.neg (.log (.num 2 2 1 (by norm_num)))) (.var 0)) (.num 2092882.5 20928825 10 (by norm_num))))
      (.num 0.001 1 1000 (by norm_num))).Holds (values [age]) :=
    Rule.byTree _
    (.cut 0 (637 * 2 ^ 143)
    (.cut 0 (5093 * 2 ^ 140)
    (.cut 0 (10185 * 2 ^ 139)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (2547 * 2 ^ 141)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (5 * 2 ^ 150)
    (.cut 0 (319 * 2 ^ 144)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (20858000) (29220000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.RadioactiveDecay
