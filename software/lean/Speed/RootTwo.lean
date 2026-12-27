import Aporia
namespace Aporia
open Iv
theorem t : ((Iv.sqrt ⟨2 * one, 2 * one⟩).isSome) = true := by decide +kernel
end Aporia
