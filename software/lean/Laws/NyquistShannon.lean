/-
The sampling theorem of Nyquist and Shannon: a tone sampled 48 000 times a second keeps its frequency exactly up to 24 kHz

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NyquistShannon

/-- `difference <= nothing` -/
def Rule1 (frequency : ℝ) : Prop :=
  let rate : ℝ := 48000
  rate ≠ 0 ∧
  let folded : ℝ := |frequency - rate * nearest (frequency / rate)|
  let difference : ℝ := |folded - frequency|
  let nothing : ℝ := 0.000001
  difference ≤ nothing

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ frequency ∈ Set.Icc (0 : ℝ) 40000, Rule1 frequency

theorem holds1_1 : ∀ frequency ∈ Set.Icc (0 : ℝ) 23999, Rule1 frequency := by
  intro frequency h1
  have h : (Rule.le
      (.abs (.sub (.abs (.sub (.var 0) (.mul (.num 48000 48000 1 (by norm_num)) (.round (.div (.var 0) (.num 48000 48000 1 (by norm_num))))))) (.var 0)))
      (.num 0.000001 1 1000000 (by norm_num))).Holds (values [frequency]) :=
    Rule.byTree _
    (.cut 0 (187 * 2 ^ 135)
    (.cut 0 (11 * 2 ^ 139)
    (.cut 0 (5 * 2 ^ 140)
    (.cut 0 (1 * 2 ^ 142)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (.cut 0 (93 * 2 ^ 136)
    (.cut 0 (23 * 2 ^ 138)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11)))
    (.cut 0 (2999 * 2 ^ 131)
    (.cut 0 (1499 * 2 ^ 132)
    (.cut 0 (749 * 2 ^ 133)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (.cut 0 (11999 * 2 ^ 129)
    (.cut 0 (5999 * 2 ^ 130)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))))
    (box := [side (0) (23999) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.1.2.2.2.2, h.2.2⟩

theorem broken1_2 : ∀ frequency ∈ Set.Icc (24001 : ℝ) 40000, ¬ Rule1 frequency := by
  intro frequency h1 told
  have h : (Rule.lt
      (.num 0.000001 1 1000000 (by norm_num))
      (.abs (.sub (.abs (.sub (.var 0) (.mul (.num 48000 48000 1 (by norm_num)) (.round (.div (.var 0) (.num 48000 48000 1 (by norm_num))))))) (.var 0)))).Holds (values [frequency]) :=
    Rule.byTree _
    (.cut 0 (1501 * 2 ^ 132)
    (.cut 0 (6001 * 2 ^ 130)
    (.cut 0 (12001 * 2 ^ 129)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (3001 * 2 ^ 131)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (47 * 2 ^ 137)
    (.cut 0 (751 * 2 ^ 133)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (3 * 2 ^ 141)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (24001) (40000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.NyquistShannon
