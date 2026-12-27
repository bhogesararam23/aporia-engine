import Aporia
namespace Aporia
open Iv
theorem t : (decide (((side 0 2 1).mul (side 0 2 1)).hi = 4 * one)) = true := by decide +kernel

end Aporia
