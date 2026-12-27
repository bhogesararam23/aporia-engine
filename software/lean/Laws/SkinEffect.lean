/-
The skin effect: an alternating current fills a copper wire of 1 mm radius only up to 4.26 kHz

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SkinEffect

/-- `depth >= radius` -/
def Rule1 (frequency : ℝ) : Prop :=
  let resistivity : ℝ := 0.0000000168
  let permeability : ℝ := 125663706127e-17
  Real.pi * frequency * permeability ≠ 0 ∧
  0 ≤ resistivity / (Real.pi * frequency * permeability) ∧
  let depth : ℝ := Real.sqrt (resistivity / (Real.pi * frequency * permeability))
  let radius : ℝ := 0.001
  depth ≥ radius

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ frequency ∈ Set.Icc (50 : ℝ) 20000, Rule1 frequency

theorem holds1_1 : ∀ frequency ∈ Set.Icc (50 : ℝ) 4255, Rule1 frequency := by
  intro frequency h1
  have h : (Rule.le
      (.num 0.001 1 1000 (by norm_num))
      (.sqrt (.div (.num 0.0000000168 168 10000000000 (by norm_num)) (.mul (.mul .pi (.var 0)) (.num 125663706127e-17 125663706127 100000000000000000 (by norm_num)))))).Holds (values [frequency]) :=
    Rule.byTree _
    (.cut 0 (531 * 2 ^ 131)
    (.cut 0 (33 * 2 ^ 135)
    (.cut 0 (1 * 2 ^ 140)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (265 * 2 ^ 132)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (2127 * 2 ^ 129)
    (.cut 0 (1063 * 2 ^ 130)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (50) (4255) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.1.2.2, h.2.1.2, h.2.2⟩

theorem broken1_2 : ∀ frequency ∈ Set.Icc (4256 : ℝ) 20000, ¬ Rule1 frequency := by
  intro frequency h1 told
  have h : (Rule.lt
      (.sqrt (.div (.num 0.0000000168 168 10000000000 (by norm_num)) (.mul (.mul .pi (.var 0)) (.num 125663706127e-17 125663706127 100000000000000000 (by norm_num)))))
      (.num 0.001 1 1000 (by norm_num))).Holds (values [frequency]) :=
    Rule.byTree _
    (.cut 0 (5 * 2 ^ 138)
    (.cut 0 (17 * 2 ^ 136)
    (.cut 0 (67 * 2 ^ 134)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (9 * 2 ^ 137)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 141)
    (.cut 0 (3 * 2 ^ 139)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (4256) (20000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

end Aporia.SkinEffect
