import Aporia
namespace Aporia
open Iv
theorem t : ((Tree.cut 0 (3 * 2 ^ 127) (.leaf 0) (.leaf 0)).check (Rule.lt (.mul (.var 0) (.var 0)) (.num (5/1) 5 1 (by norm_num))).onBox [false] [side 1 2 1]) = true := by decide +kernel

end Aporia
