import Aporia
namespace Aporia
open Iv
theorem t : ((Iv.log ⟨one / 1000, one / 1000⟩).isSome) = true := by decide +kernel
end Aporia
