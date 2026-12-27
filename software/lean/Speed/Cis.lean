import Aporia
namespace Aporia
open Iv
def rep (f : Iv → Option Iv) : ℕ → Iv → Bool
  | 0, _ => true
  | n + 1, a => match f a with | some b => (b.lit fun b => leb b.lo (b.hi + 1)) && rep f n (at' (a.lo + 12345)) | none => false
theorem t : rep (fun a => match a.cis with | some p => some p.1 | none => none) 40 (at' (one + one / 3)) = true := by decide +kernel
end Aporia
