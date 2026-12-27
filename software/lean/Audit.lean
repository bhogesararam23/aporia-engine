/-
What everything here rests on. This fails if a theorem of the project depends on `sorry`, on the compiler or on any axiom
that is not Lean's own. It goes through every constant that is used anywhere below, down to the first ones.
-/
import Laws
import Proofs

open Lean Elab Command

run_cmd do
  let env ← getEnv
  let mut theorems := 0
  let mut waiting : Array Name := #[]
  for (name, info) in env.constants.toList do
    let some at' := env.getModuleIdxFor? name | continue
    let module := env.header.moduleNames[at'.toNat]!
    if [`Aporia, `Laws, `Proofs].contains module.getRoot then
      waiting := waiting.push name
      if info matches .thmInfo _ then theorems := theorems + 1
  let mut seen : NameSet := {}
  let mut axioms : Array Name := #[]
  while h : waiting.size > 0 do
    let name := waiting[waiting.size - 1]
    waiting := waiting.pop
    if seen.contains name then continue
    seen := seen.insert name
    let some info := env.find? name | throwError "{name} is used and not there"
    if info matches .axiomInfo _ then axioms := axioms.push name
    waiting := waiting ++ info.type.getUsedConstants
    if let some value := info.value? (allowOpaque := true) then
      waiting := waiting ++ value.getUsedConstants
    if let .inductInfo i := info then waiting := waiting ++ i.ctors.toArray
  let foreign := axioms.filter fun a => !(#[``propext, ``Classical.choice, ``Quot.sound].contains a)
  unless foreign.isEmpty do
    throwError "these are not Lean's own axioms: {foreign}"
  unless theorems > 500 do
    throwError "only {theorems} theorems were found"
  logInfo m!"{theorems} theorems rest on {axioms} and on nothing else ({seen.size} constants were looked at)"
