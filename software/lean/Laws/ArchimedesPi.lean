/-
Archimedes' bounds for π: π lies between half the circumferences of the regular n-gons inside and around the unit circle

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ArchimedesPi

/-- `inside < pi` -/
def Rule1 (n : ℕ) : Prop :=
  (n : ℝ) ≠ 0 ∧
  let inside : ℝ := (n : ℝ) * Real.sin (Real.pi / (n : ℝ))
  inside < Real.pi

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule1 n

theorem claim1 : ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule1 n := by
  intro n h1
  have h : (Rule.lt
      (.mul (.var 0) (.sin (.div .pi (.var 0))))
      .pi).Holds (values [(n : ℝ)]) :=
    Rule.bySearch _ 10
    (box := [side (3) (1000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat n whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.2.2, h.2.2⟩

/-- `around > pi` -/
def Rule2 (n : ℕ) : Prop :=
  (n : ℝ) ≠ 0 ∧
  Real.cos (Real.pi / (n : ℝ)) ≠ 0 ∧
  let around : ℝ := (n : ℝ) * Real.tan (Real.pi / (n : ℝ))
  around > Real.pi

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule2 n

theorem claim2 : ∀ n ∈ Set.Icc (3 : ℕ) 1000, Rule2 n := by
  intro n h1
  have h : (Rule.lt
      .pi
      (.mul (.var 0) (.tan (.div .pi (.var 0))))).Holds (values [(n : ℝ)]) :=
    Rule.bySearch _ 10
    (box := [side (3) (1000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat n whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.1.2.2, h.2.1.2.2, h.2.2⟩

end Aporia.ArchimedesPi
