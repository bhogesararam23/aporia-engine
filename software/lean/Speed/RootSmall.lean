import Aporia
namespace Aporia
open Iv
theorem t : ((Iv.sqrt ⟨one / 100, one / 100⟩).isSome) = true := by decide +kernel
end Aporia
