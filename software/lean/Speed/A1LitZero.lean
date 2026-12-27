import Aporia
namespace Aporia
open Iv
theorem t : (litInt (0 * one) fun z => decide (z = 0)) = true := by decide +kernel

end Aporia
