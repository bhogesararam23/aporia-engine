import Aporia
namespace Aporia
open Iv
theorem t : (decide (((⟨0, 2 * one⟩ : Iv).mul ⟨0, 2 * one⟩).hi = 4 * one)) = true := by decide +kernel

end Aporia
