/-
The queue with one server (M/M/1): on average at most nine wait or are served while the load is at most 90%

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SingleServerQueue

/-- `present <= 9` -/
def Rule1 (load : ℝ) : Prop :=
  1 - load ≠ 0 ∧
  let present : ℝ := load / (1 - load)
  present ≤ 9

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ load ∈ Set.Icc (0 : ℝ) 0.99, Rule1 load

theorem holds1_1 : ∀ load ∈ Set.Icc (0 : ℝ) 0.89999, Rule1 load := by
  intro load h1
  have h : (Rule.le
      (.div (.var 0) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))
      (.num 9 9 1 (by norm_num))).Holds (values [load]) :=
    Rule.byTree _
    (.cut 0 (115 * 2 ^ 121)
    (.cut 0 (7 * 2 ^ 125)
    (.cut 0 (3 * 2 ^ 126)
    (.cut 0 (1 * 2 ^ 127)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (57 * 2 ^ 122)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1843 * 2 ^ 117)
    (.cut 0 (921 * 2 ^ 118)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (14745 * 2 ^ 114)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (000000) (89999) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ load ∈ Set.Icc (0.90001 : ℝ) 0.99, ¬ Rule1 load := by
  intro load h1 told
  have h : (Rule.lt
      (.num 9 9 1 (by norm_num))
      (.div (.var 0) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))).Holds (values [load]) :=
    Rule.byTree _
    (.cut 0 (231 * 2 ^ 120)
    (.cut 0 (3687 * 2 ^ 116)
    (.cut 0 (7373 * 2 ^ 115)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (461 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (15 * 2 ^ 124)
    (.cut 0 (29 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (90001) (99000) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.SingleServerQueue
