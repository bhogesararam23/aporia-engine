import Aporia
namespace Aporia
open Iv
theorem t : ((Iv.log ⟨1000 * one, 1000 * one⟩).isSome) = true := by decide +kernel
end Aporia
