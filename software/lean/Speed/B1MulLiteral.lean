import Aporia
namespace Aporia
open Iv
theorem t : (decide (((⟨0, 2 * one⟩ : Iv).mul ⟨0, 2 * one⟩).lo = 0)) = true := by decide +kernel

end Aporia
