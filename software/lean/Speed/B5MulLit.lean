import Aporia
namespace Aporia
open Iv
theorem t : (((side 0 2 1).mul (side 0 2 1)).lit fun b => decide (b.hi = 4 * one)) = true := by decide +kernel

end Aporia
