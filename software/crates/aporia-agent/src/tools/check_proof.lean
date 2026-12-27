import Lean
import MODULE

open Lean Elab Command

/-- Whether a module belongs to this project, and not to Lean or to a package. -/
def ofThisProject (m : Name) : IO Bool := do
  let some file ← (← searchPathRef.get).findWithExt "olean" m | return false
  let path := file.toString.replace "\\" "/"
  return (path.splitOn "/.lake/build/").length > 1 && (path.splitOn "/.lake/packages/").length == 1

/-- A constant in a form that is equal only for equal ones. -/
def written (e : Expr) : String := s!"{e.hash} {e}"

run_cmd do
  let env ← getEnv
  let name := "THEOREM".toName
  let some info := env.find? name | do
    IO.println "APORIA {\"missing\":true}"
    return
  let shown ← liftTermElabM do return (← PrettyPrinter.ppSignature name).fmt.pretty
  -- What the statement is made of, as far as it comes from this project.
  let mut waiting := info.type.getUsedConstants.toList
  let mut seen : NameSet := {}
  let mut rests : Array Json := #[]
  repeat
    let c :: rest := waiting | break
    waiting := rest
    if seen.contains c then continue
    seen := seen.insert c
    let some at' := env.getModuleIdxFor? c | continue
    let module := env.header.moduleNames[at'.toNat]!
    unless ← ofThisProject module do continue
    let some made := env.find? c | continue
    let mut text := written made.type
    waiting := made.type.getUsedConstants.toList ++ waiting
    match made with
    | .thmInfo _ => pure ()
    | .inductInfo i => waiting := i.ctors ++ waiting
    | _ =>
      if let some value := made.value? (allowOpaque := true) then
        text := text ++ " := " ++ written value
        waiting := value.getUsedConstants.toList ++ waiting
    rests := rests.push (Json.arr #[toJson c.toString, toJson module.toString, toJson text])
  let kind := match info with
    | .thmInfo _ => "theorem"
    | .axiomInfo _ => "axiom"
    | .defnInfo _ => "definition"
    | .opaqueInfo _ => "opaque"
    | _ => "other"
  let axioms ← collectAxioms name
  IO.println <| "APORIA " ++ (Json.mkObj [
    ("kind", toJson kind),
    ("statement", toJson shown),
    ("type", toJson (written info.type)),
    ("axioms", toJson (axioms.map Name.toString)),
    ("rests_on", Json.arr rests)]).compress
