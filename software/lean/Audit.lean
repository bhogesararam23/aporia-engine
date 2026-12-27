/-
What everything here rests on. This fails if a theorem of the project depends on `sorry`, on the compiler or on any axiom
that is not Lean's own.
-/
import Laws
import Proofs

open Lean Elab Command

run_cmd do
  let env ← getEnv
  let mut theorems := 0
  let mut names : Array Name := #[]
  for (name, info) in env.constants.toList do
    let some at' := env.getModuleIdxFor? name | continue
    let module := env.header.moduleNames[at'.toNat]!
    if [`Aporia, `Laws, `Proofs].contains module.getRoot then
      names := names.push name
      if info matches .thmInfo _ then theorems := theorems + 1
  let (_, state) := ((names.forM CollectAxioms.collect).run env).run {}
  let foreign := state.axioms.filter fun a => ![``propext, ``Classical.choice, ``Quot.sound].contains a
  unless foreign.isEmpty do
    throwError "these are not Lean's own axioms: {foreign}"
  logInfo m!"{theorems} theorems rest on {state.axioms} and on nothing else"
