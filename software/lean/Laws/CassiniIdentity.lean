/-
Cassini's identity for the Fibonacci numbers: F(n + 1)² - F(n + 1)·F(n) - F(n)² is 1 and -1 in turn

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CassiniIdentity

/-- `error <= 0` -/
def Rule1 (n : ℕ) : Prop :=
  let fibonacci : ℝ := 0
  let next : ℝ := 1
  let sign : ℝ := 1
  let state' : ℝ × ℝ × ℝ := (fun state' : ℝ × ℝ × ℝ =>
      let fibonacci : ℝ := state'.1
      let next : ℝ := state'.2.1
      let sign : ℝ := state'.2.2
      let after : ℝ := fibonacci + next
      let fibonacci : ℝ := next
      let next : ℝ := after
      let sign : ℝ := -sign
      (fibonacci, next, sign))^[n] (fibonacci, next, sign)
  let fibonacci : ℝ := state'.1
  let next : ℝ := state'.2.1
  let sign : ℝ := state'.2.2
  let error : ℝ := |next * next - next * fibonacci - fibonacci * fibonacci - sign|
  error ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (0 : ℕ) 30, Rule1 n

end Aporia.CassiniIdentity
