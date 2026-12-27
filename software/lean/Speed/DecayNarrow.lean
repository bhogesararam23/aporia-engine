import Aporia
namespace Aporia
open Iv
theorem t : (Rule.le (.num (1/1000) 1 1000 (by norm_num)) (.exp (.div (.mul (.neg (.log (.num (2/1) 2 1 (by norm_num)))) (.var 0)) (.num (2/1) 2 1 (by norm_num))))).onBox [side 1 2 1] = true := by decide +kernel
end Aporia
