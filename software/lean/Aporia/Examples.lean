/-
A few rules that the checker decides, each to see that a part of it works.
-/
import Aporia.Program

namespace Aporia

/-- `x² < 5` on [0, 2]. -/
theorem square_example (v : ℕ → ℝ) (w : Whole [] v) (h : Inside [side 0 2 1] v) :
    (Rule.lt (.pow (.var 0) 2) (.num 5 5 1 (by norm_num))).Holds v :=
  Rule.byTree _ (.leaf 0) h w (by decide +kernel)

/-- `√x · x < 3` on [1, 2]. -/
theorem root_example (v : ℕ → ℝ) (w : Whole [] v) (h : Inside [side 1 2 1] v) :
    (Rule.lt (.mul (.sqrt (.var 0)) (.var 0)) (.num 3 3 1 (by norm_num))).Holds v :=
  Rule.byTree _ (.leaf 4) h w (by decide +kernel)

/-- `1 + x < exp x` on [1/10, 1]. -/
theorem exp_example (v : ℕ → ℝ) (w : Whole [] v) (h : Inside [side 1 10 10] v) :
    (Rule.lt (.add (.num 1 1 1 (by norm_num)) (.var 0)) (.exp (.var 0))).Holds v :=
  Rule.byTree _ (.leaf 9) h w (by decide +kernel)

/-- `log (1 + x) < x` on [1/2, 2]. -/
theorem log_example (v : ℕ → ℝ) (w : Whole [] v) (h : Inside [side 1 4 2] v) :
    (Rule.lt (.log (.add (.num 1 1 1 (by norm_num)) (.var 0))) (.var 0)).Holds v :=
  Rule.byTree _ (.leaf 7) h w (by decide +kernel)

/-- `sin x < x` on [1/2, 3]. -/
theorem sin_example (v : ℕ → ℝ) (w : Whole [] v) (h : Inside [side 1 6 2] v) :
    (Rule.lt (.sin (.var 0)) (.var 0)).Holds v :=
  Rule.byTree _ (.leaf 9) h w (by decide +kernel)

/-- `tan x < 2` on [0, 1]. -/
theorem tan_example (v : ℕ → ℝ) (w : Whole [] v) (h : Inside [side 0 1 1] v) :
    (Rule.lt (.tan (.var 0)) (.num 2 2 1 (by norm_num))).Holds v :=
  Rule.byTree _ (.leaf 7) h w (by decide +kernel)

/-- The checker does not accept what is false: `1 < x` on [0, 2]. -/
example : (Tree.leaf 6).check (Rule.lt (.num 1 1 1 (by norm_num)) (.var 0)).onBox [] [side 0 2 1] = false := by decide +kernel

/-- Nor a formula that does not exist everywhere: `1 / x` on [-1, 1] and the root of what may be negative. -/
example : (Tree.leaf 6).check (Rule.lt (.div (.num 1 1 1 (by norm_num)) (.var 0)) (.num 1000000 1000000 1 (by norm_num))).onBox [] [side (-1) 1 1] = false := by
  decide +kernel
example : (Tree.leaf 6).check (Rule.lt (.sqrt (.var 0)) (.num 5 5 1 (by norm_num))).onBox [] [side (-1) 1 1] = false := by decide +kernel

#print axioms tan_example
#print axioms root_example

end Aporia
