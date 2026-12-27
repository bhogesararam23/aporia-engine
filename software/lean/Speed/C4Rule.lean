import Aporia
namespace Aporia
open Iv
theorem t : ((Rule.lt (.mul (.var 0) (.var 0)) (.num (5/1) 5 1 (by norm_num))).onBox [side 0 2 1]) = true := by decide +kernel

end Aporia
