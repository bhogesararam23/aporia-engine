import Aporia
namespace Aporia
open Iv
theorem t : (litInt (up (0 * one) 1) fun z => decide (z = 0)) = true := by decide +kernel

end Aporia
