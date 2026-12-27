import Aporia
namespace Aporia
open Iv
theorem t : ((Tree.leaf 0).check (Rule.lt (.mul (.var 0) (.var 0)) (.num (5/1) 5 1 (by norm_num))).onBox [false] [side 1 2 1]) = true := by decide +kernel

end Aporia
