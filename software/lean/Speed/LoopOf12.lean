import Aporia
namespace Aporia
open Iv
noncomputable def body : Step := .seq (.set 1 (.add (.var 1) (.num (1/10) 1 10 (by norm_num)))) (.seq (.set 2 (.add (.var 2) (.num (1/1) 1 1 (by norm_num)))) (.skip))
theorem t : Program.onBox ⟨.seq (.loop (.of (.var 0)) body) .skip, .le (.sub (.var 1) (.var 2)) (.num (1/1) 1 1 (by norm_num))⟩ [side 12 12 1, at' 0, at' 0] = true := by decide +kernel
end Aporia
