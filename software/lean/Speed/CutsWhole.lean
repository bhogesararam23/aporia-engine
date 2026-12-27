import Aporia
namespace Aporia
open Iv
theorem t : (Tree.cutWhole 0 3 (.leaf 2) (.leaf 2)).check (Rule.lt (.mul (.var 0) (.var 0)) (.num (50/1) 50 1 (by norm_num))).onBox [true] [side 0 7 1] = true := by decide +kernel
end Aporia
