import Aporia
namespace Aporia
open Iv
theorem t : ((Iv.log ⟨one, 2 * one⟩).isSome) = true := by decide +kernel
end Aporia
