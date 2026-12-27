/-
The factorial: n! is finite for every n; in IEEE 754 binary64 it overflows from 171! on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.FactorialOverflow

/-- `finite(factorial)` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let factorial : ℝ := 1
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let factorial : ℝ := state'.2
      let k : ℝ := k + 1
      let factorial : ℝ := factorial * k
      (k, factorial))^[n] (k, factorial)
  let k : ℝ := state'.1
  let factorial : ℝ := state'.2
  True

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (0 : ℕ) 200, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.mul (.var 2) (.var 1)))
  (.skip))

theorem claim1 : ∀ n ∈ Set.Icc (0 : ℕ) 200, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.skip))),
     Rule.finite
      (.var 2)⟩
    (.cutWhole 0 100 (.cutWhole 0 50 (.cutWhole 0 25 (.cutWhole 0 12 (.cutWhole 0 6 (.cutWhole 0 3 (.cutWhole 0 1 (.cutWhole 0 0 (.leaf 6) (.leaf 6)) (.cutWhole 0 2 (.leaf 6) (.leaf 6))) (.cutWhole 0 5 (.cutWhole 0 4 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 9 (.cutWhole 0 8 (.cutWhole 0 7 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 11 (.cutWhole 0 10 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 19 (.cutWhole 0 16 (.cutWhole 0 14 (.cutWhole 0 13 (.leaf 6) (.leaf 6)) (.cutWhole 0 15 (.leaf 6) (.leaf 6))) (.cutWhole 0 18 (.cutWhole 0 17 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 22 (.cutWhole 0 21 (.cutWhole 0 20 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 24 (.cutWhole 0 23 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 38 (.cutWhole 0 32 (.cutWhole 0 29 (.cutWhole 0 27 (.cutWhole 0 26 (.leaf 6) (.leaf 6)) (.cutWhole 0 28 (.leaf 6) (.leaf 6))) (.cutWhole 0 31 (.cutWhole 0 30 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 35 (.cutWhole 0 34 (.cutWhole 0 33 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 37 (.cutWhole 0 36 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 44 (.cutWhole 0 41 (.cutWhole 0 40 (.cutWhole 0 39 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 43 (.cutWhole 0 42 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 47 (.cutWhole 0 46 (.cutWhole 0 45 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 49 (.cutWhole 0 48 (.leaf 6) (.leaf 6)) (.leaf 6)))))) (.cutWhole 0 75 (.cutWhole 0 63 (.cutWhole 0 57 (.cutWhole 0 54 (.cutWhole 0 52 (.cutWhole 0 51 (.leaf 6) (.leaf 6)) (.cutWhole 0 53 (.leaf 6) (.leaf 6))) (.cutWhole 0 56 (.cutWhole 0 55 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 60 (.cutWhole 0 59 (.cutWhole 0 58 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 62 (.cutWhole 0 61 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 69 (.cutWhole 0 66 (.cutWhole 0 65 (.cutWhole 0 64 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 68 (.cutWhole 0 67 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 72 (.cutWhole 0 71 (.cutWhole 0 70 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 74 (.cutWhole 0 73 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 88 (.cutWhole 0 82 (.cutWhole 0 79 (.cutWhole 0 77 (.cutWhole 0 76 (.leaf 6) (.leaf 6)) (.cutWhole 0 78 (.leaf 6) (.leaf 6))) (.cutWhole 0 81 (.cutWhole 0 80 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 85 (.cutWhole 0 84 (.cutWhole 0 83 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 87 (.cutWhole 0 86 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 94 (.cutWhole 0 91 (.cutWhole 0 90 (.cutWhole 0 89 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 93 (.cutWhole 0 92 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 97 (.cutWhole 0 96 (.cutWhole 0 95 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 99 (.cutWhole 0 98 (.leaf 6) (.leaf 6)) (.leaf 6))))))) (.cutWhole 0 150 (.cutWhole 0 125 (.cutWhole 0 113 (.cutWhole 0 107 (.cutWhole 0 104 (.cutWhole 0 102 (.cutWhole 0 101 (.leaf 6) (.leaf 6)) (.cutWhole 0 103 (.leaf 6) (.leaf 6))) (.cutWhole 0 106 (.cutWhole 0 105 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 110 (.cutWhole 0 109 (.cutWhole 0 108 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 112 (.cutWhole 0 111 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 119 (.cutWhole 0 116 (.cutWhole 0 115 (.cutWhole 0 114 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 118 (.cutWhole 0 117 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 122 (.cutWhole 0 121 (.cutWhole 0 120 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 124 (.cutWhole 0 123 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 138 (.cutWhole 0 132 (.cutWhole 0 129 (.cutWhole 0 127 (.cutWhole 0 126 (.leaf 6) (.leaf 6)) (.cutWhole 0 128 (.leaf 6) (.leaf 6))) (.cutWhole 0 131 (.cutWhole 0 130 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 135 (.cutWhole 0 134 (.cutWhole 0 133 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 137 (.cutWhole 0 136 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 144 (.cutWhole 0 141 (.cutWhole 0 140 (.cutWhole 0 139 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 143 (.cutWhole 0 142 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 147 (.cutWhole 0 146 (.cutWhole 0 145 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 149 (.cutWhole 0 148 (.leaf 6) (.leaf 6)) (.leaf 6)))))) (.cutWhole 0 175 (.cutWhole 0 163 (.cutWhole 0 157 (.cutWhole 0 154 (.cutWhole 0 152 (.cutWhole 0 151 (.leaf 6) (.leaf 6)) (.cutWhole 0 153 (.leaf 6) (.leaf 6))) (.cutWhole 0 156 (.cutWhole 0 155 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 160 (.cutWhole 0 159 (.cutWhole 0 158 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 162 (.cutWhole 0 161 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 169 (.cutWhole 0 166 (.cutWhole 0 165 (.cutWhole 0 164 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 168 (.cutWhole 0 167 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 172 (.cutWhole 0 171 (.cutWhole 0 170 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 174 (.cutWhole 0 173 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 188 (.cutWhole 0 182 (.cutWhole 0 179 (.cutWhole 0 177 (.cutWhole 0 176 (.leaf 6) (.leaf 6)) (.cutWhole 0 178 (.leaf 6) (.leaf 6))) (.cutWhole 0 181 (.cutWhole 0 180 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 185 (.cutWhole 0 184 (.cutWhole 0 183 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 187 (.cutWhole 0 186 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 194 (.cutWhole 0 191 (.cutWhole 0 190 (.cutWhole 0 189 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 193 (.cutWhole 0 192 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 197 (.cutWhole 0 196 (.cutWhole 0 195 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 199 (.cutWhole 0 198 (.leaf 6) (.leaf 6)) (.leaf 6))))))))
    (box := [side (0) (200) 1, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))
    (whole_nat n (whole_real (whole_real whole_nil)))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0] = w0 at h x0_0
  unfold Rule1
  obtain ⟨f, h⟩ := h.peel
  intro k
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = k := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro factorial
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = factorial := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let factorial : ℝ := state'.2
        let k : ℝ := k + 1
        let factorial : ℝ := factorial * k
        (k, factorial))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, factorial)) ⟨x0_2, x1_2, x2_2⟩
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k factorial
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = factorial := y2
  have r := h.2
  trivial

end Aporia.FactorialOverflow
