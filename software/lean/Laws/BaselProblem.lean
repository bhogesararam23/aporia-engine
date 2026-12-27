/-
Euler's sum of the inverse squares (the Basel problem): 1 + 1/4 + 1/9 + … + 1/n² misses π²/6 by less than 1/n and by more than 1/(n + 1)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BaselProblem

/-- `missing < 1/n` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k * k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / (k * k)
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  let missing : ℝ := Real.pi * Real.pi / 6 - sum
  (n : ℝ) ≠ 0 ∧
  missing < 1 / (n : ℝ)

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.div (.num 1 1 1 (by norm_num)) (.mul (.var 1) (.var 1)))))
  (.skip))

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.seq (.set 3 (.sub (.div (.mul .pi .pi) (.num 6 6 1 (by norm_num))) (.var 2)))
      (.skip)))),
     Rule.lt
      (.var 3)
      (.div (.num 1 1 1 (by norm_num)) (.var 0))⟩
    (.cutWhole 0 150 (.cutWhole 0 75 (.cutWhole 0 38 (.cutWhole 0 19 (.cutWhole 0 10 (.cutWhole 0 5 (.cutWhole 0 3 (.cutWhole 0 2 (.cutWhole 0 1 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 4 (.leaf 6) (.leaf 6))) (.cutWhole 0 8 (.cutWhole 0 7 (.cutWhole 0 6 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 9 (.leaf 6) (.leaf 6)))) (.cutWhole 0 15 (.cutWhole 0 13 (.cutWhole 0 12 (.cutWhole 0 11 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 14 (.leaf 6) (.leaf 6))) (.cutWhole 0 17 (.cutWhole 0 16 (.leaf 6) (.leaf 6)) (.cutWhole 0 18 (.leaf 6) (.leaf 6))))) (.cutWhole 0 29 (.cutWhole 0 24 (.cutWhole 0 22 (.cutWhole 0 21 (.cutWhole 0 20 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 23 (.leaf 6) (.leaf 6))) (.cutWhole 0 27 (.cutWhole 0 26 (.cutWhole 0 25 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 28 (.leaf 6) (.leaf 6)))) (.cutWhole 0 34 (.cutWhole 0 32 (.cutWhole 0 31 (.cutWhole 0 30 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 33 (.leaf 6) (.leaf 6))) (.cutWhole 0 36 (.cutWhole 0 35 (.leaf 6) (.leaf 6)) (.cutWhole 0 37 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 57 (.cutWhole 0 48 (.cutWhole 0 43 (.cutWhole 0 41 (.cutWhole 0 40 (.cutWhole 0 39 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 42 (.leaf 6) (.leaf 6))) (.cutWhole 0 46 (.cutWhole 0 45 (.cutWhole 0 44 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 47 (.leaf 6) (.leaf 6)))) (.cutWhole 0 53 (.cutWhole 0 51 (.cutWhole 0 50 (.cutWhole 0 49 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 52 (.leaf 6) (.leaf 6))) (.cutWhole 0 55 (.cutWhole 0 54 (.leaf 6) (.leaf 6)) (.cutWhole 0 56 (.leaf 6) (.leaf 6))))) (.cutWhole 0 66 (.cutWhole 0 62 (.cutWhole 0 60 (.cutWhole 0 59 (.cutWhole 0 58 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 61 (.leaf 6) (.leaf 6))) (.cutWhole 0 64 (.cutWhole 0 63 (.leaf 6) (.leaf 6)) (.cutWhole 0 65 (.leaf 6) (.leaf 6)))) (.cutWhole 0 71 (.cutWhole 0 69 (.cutWhole 0 68 (.cutWhole 0 67 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 70 (.leaf 6) (.leaf 6))) (.cutWhole 0 73 (.cutWhole 0 72 (.leaf 6) (.leaf 6)) (.cutWhole 0 74 (.leaf 6) (.leaf 6))))))) (.cutWhole 0 113 (.cutWhole 0 94 (.cutWhole 0 85 (.cutWhole 0 80 (.cutWhole 0 78 (.cutWhole 0 77 (.cutWhole 0 76 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 79 (.leaf 6) (.leaf 6))) (.cutWhole 0 83 (.cutWhole 0 82 (.cutWhole 0 81 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 84 (.leaf 6) (.leaf 6)))) (.cutWhole 0 90 (.cutWhole 0 88 (.cutWhole 0 87 (.cutWhole 0 86 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 89 (.leaf 6) (.leaf 6))) (.cutWhole 0 92 (.cutWhole 0 91 (.leaf 6) (.leaf 6)) (.cutWhole 0 93 (.leaf 6) (.leaf 6))))) (.cutWhole 0 104 (.cutWhole 0 99 (.cutWhole 0 97 (.cutWhole 0 96 (.cutWhole 0 95 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 98 (.leaf 6) (.leaf 6))) (.cutWhole 0 102 (.cutWhole 0 101 (.cutWhole 0 100 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 103 (.leaf 6) (.leaf 6)))) (.cutWhole 0 109 (.cutWhole 0 107 (.cutWhole 0 106 (.cutWhole 0 105 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 108 (.leaf 6) (.leaf 6))) (.cutWhole 0 111 (.cutWhole 0 110 (.leaf 6) (.leaf 6)) (.cutWhole 0 112 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 132 (.cutWhole 0 123 (.cutWhole 0 118 (.cutWhole 0 116 (.cutWhole 0 115 (.cutWhole 0 114 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 117 (.leaf 6) (.leaf 6))) (.cutWhole 0 121 (.cutWhole 0 120 (.cutWhole 0 119 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 122 (.leaf 6) (.leaf 6)))) (.cutWhole 0 128 (.cutWhole 0 126 (.cutWhole 0 125 (.cutWhole 0 124 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 127 (.leaf 6) (.leaf 6))) (.cutWhole 0 130 (.cutWhole 0 129 (.leaf 6) (.leaf 6)) (.cutWhole 0 131 (.leaf 6) (.leaf 6))))) (.cutWhole 0 141 (.cutWhole 0 137 (.cutWhole 0 135 (.cutWhole 0 134 (.cutWhole 0 133 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 136 (.leaf 6) (.leaf 6))) (.cutWhole 0 139 (.cutWhole 0 138 (.leaf 6) (.leaf 6)) (.cutWhole 0 140 (.leaf 6) (.leaf 6)))) (.cutWhole 0 146 (.cutWhole 0 144 (.cutWhole 0 143 (.cutWhole 0 142 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 145 (.leaf 6) (.leaf 6))) (.cutWhole 0 148 (.cutWhole 0 147 (.leaf 6) (.leaf 6)) (.cutWhole 0 149 (.leaf 6) (.leaf 6)))))))) (.cutWhole 0 225 (.cutWhole 0 188 (.cutWhole 0 169 (.cutWhole 0 160 (.cutWhole 0 155 (.cutWhole 0 153 (.cutWhole 0 152 (.cutWhole 0 151 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 154 (.leaf 6) (.leaf 6))) (.cutWhole 0 158 (.cutWhole 0 157 (.cutWhole 0 156 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 159 (.leaf 6) (.leaf 6)))) (.cutWhole 0 165 (.cutWhole 0 163 (.cutWhole 0 162 (.cutWhole 0 161 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 164 (.leaf 6) (.leaf 6))) (.cutWhole 0 167 (.cutWhole 0 166 (.leaf 6) (.leaf 6)) (.cutWhole 0 168 (.leaf 6) (.leaf 6))))) (.cutWhole 0 179 (.cutWhole 0 174 (.cutWhole 0 172 (.cutWhole 0 171 (.cutWhole 0 170 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 173 (.leaf 6) (.leaf 6))) (.cutWhole 0 177 (.cutWhole 0 176 (.cutWhole 0 175 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 178 (.leaf 6) (.leaf 6)))) (.cutWhole 0 184 (.cutWhole 0 182 (.cutWhole 0 181 (.cutWhole 0 180 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 183 (.leaf 6) (.leaf 6))) (.cutWhole 0 186 (.cutWhole 0 185 (.leaf 6) (.leaf 6)) (.cutWhole 0 187 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 207 (.cutWhole 0 198 (.cutWhole 0 193 (.cutWhole 0 191 (.cutWhole 0 190 (.cutWhole 0 189 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 192 (.leaf 6) (.leaf 6))) (.cutWhole 0 196 (.cutWhole 0 195 (.cutWhole 0 194 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 197 (.leaf 6) (.leaf 6)))) (.cutWhole 0 203 (.cutWhole 0 201 (.cutWhole 0 200 (.cutWhole 0 199 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 202 (.leaf 6) (.leaf 6))) (.cutWhole 0 205 (.cutWhole 0 204 (.leaf 6) (.leaf 6)) (.cutWhole 0 206 (.leaf 6) (.leaf 6))))) (.cutWhole 0 216 (.cutWhole 0 212 (.cutWhole 0 210 (.cutWhole 0 209 (.cutWhole 0 208 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 211 (.leaf 6) (.leaf 6))) (.cutWhole 0 214 (.cutWhole 0 213 (.leaf 6) (.leaf 6)) (.cutWhole 0 215 (.leaf 6) (.leaf 6)))) (.cutWhole 0 221 (.cutWhole 0 219 (.cutWhole 0 218 (.cutWhole 0 217 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 220 (.leaf 6) (.leaf 6))) (.cutWhole 0 223 (.cutWhole 0 222 (.leaf 6) (.leaf 6)) (.cutWhole 0 224 (.leaf 6) (.leaf 6))))))) (.cutWhole 0 263 (.cutWhole 0 244 (.cutWhole 0 235 (.cutWhole 0 230 (.cutWhole 0 228 (.cutWhole 0 227 (.cutWhole 0 226 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 229 (.leaf 6) (.leaf 6))) (.cutWhole 0 233 (.cutWhole 0 232 (.cutWhole 0 231 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 234 (.leaf 6) (.leaf 6)))) (.cutWhole 0 240 (.cutWhole 0 238 (.cutWhole 0 237 (.cutWhole 0 236 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 239 (.leaf 6) (.leaf 6))) (.cutWhole 0 242 (.cutWhole 0 241 (.leaf 6) (.leaf 6)) (.cutWhole 0 243 (.leaf 6) (.leaf 6))))) (.cutWhole 0 254 (.cutWhole 0 249 (.cutWhole 0 247 (.cutWhole 0 246 (.cutWhole 0 245 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 248 (.leaf 6) (.leaf 6))) (.cutWhole 0 252 (.cutWhole 0 251 (.cutWhole 0 250 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 253 (.leaf 6) (.leaf 6)))) (.cutWhole 0 259 (.cutWhole 0 257 (.cutWhole 0 256 (.cutWhole 0 255 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 258 (.leaf 6) (.leaf 6))) (.cutWhole 0 261 (.cutWhole 0 260 (.leaf 6) (.leaf 6)) (.cutWhole 0 262 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 282 (.cutWhole 0 273 (.cutWhole 0 268 (.cutWhole 0 266 (.cutWhole 0 265 (.cutWhole 0 264 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 267 (.leaf 6) (.leaf 6))) (.cutWhole 0 271 (.cutWhole 0 270 (.cutWhole 0 269 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 272 (.leaf 6) (.leaf 6)))) (.cutWhole 0 278 (.cutWhole 0 276 (.cutWhole 0 275 (.cutWhole 0 274 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 277 (.leaf 6) (.leaf 6))) (.cutWhole 0 280 (.cutWhole 0 279 (.leaf 6) (.leaf 6)) (.cutWhole 0 281 (.leaf 6) (.leaf 6))))) (.cutWhole 0 291 (.cutWhole 0 287 (.cutWhole 0 285 (.cutWhole 0 284 (.cutWhole 0 283 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 286 (.leaf 6) (.leaf 6))) (.cutWhole 0 289 (.cutWhole 0 288 (.leaf 6) (.leaf 6)) (.cutWhole 0 290 (.leaf 6) (.leaf 6)))) (.cutWhole 0 296 (.cutWhole 0 294 (.cutWhole 0 293 (.cutWhole 0 292 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 295 (.leaf 6) (.leaf 6))) (.cutWhole 0 298 (.cutWhole 0 297 (.leaf 6) (.leaf 6)) (.cutWhole 0 299 (.leaf 6) (.leaf 6)))))))))
    (box := [side (1) (300) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
    (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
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
  intro sum
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = sum := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, sum)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body1_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k sum
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = sum := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = sum := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k sum
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = sum := y2
  obtain ⟨f, h⟩ := h.peel
  intro missing
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = sum := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = missing := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

/-- `missing > 1/n+1` -/
def Rule2 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k * k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / (k * k)
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  let missing : ℝ := Real.pi * Real.pi / 6 - sum
  (n : ℝ) + 1 ≠ 0 ∧
  missing > 1 / ((n : ℝ) + 1)

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule2 n

/-- One round of the loop, for the checker. -/
noncomputable def Body2_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.div (.num 1 1 1 (by norm_num)) (.mul (.var 1) (.var 1)))))
  (.skip))

theorem claim2 : ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule2 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body2_3)
      (.seq (.set 3 (.sub (.div (.mul .pi .pi) (.num 6 6 1 (by norm_num))) (.var 2)))
      (.skip)))),
     Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.add (.var 0) (.num 1 1 1 (by norm_num))))
      (.var 3)⟩
    (.cutWhole 0 150 (.cutWhole 0 75 (.cutWhole 0 38 (.cutWhole 0 19 (.cutWhole 0 10 (.cutWhole 0 5 (.cutWhole 0 3 (.cutWhole 0 2 (.cutWhole 0 1 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 4 (.leaf 6) (.leaf 6))) (.cutWhole 0 8 (.cutWhole 0 7 (.cutWhole 0 6 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 9 (.leaf 6) (.leaf 6)))) (.cutWhole 0 15 (.cutWhole 0 13 (.cutWhole 0 12 (.cutWhole 0 11 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 14 (.leaf 6) (.leaf 6))) (.cutWhole 0 17 (.cutWhole 0 16 (.leaf 6) (.leaf 6)) (.cutWhole 0 18 (.leaf 6) (.leaf 6))))) (.cutWhole 0 29 (.cutWhole 0 24 (.cutWhole 0 22 (.cutWhole 0 21 (.cutWhole 0 20 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 23 (.leaf 6) (.leaf 6))) (.cutWhole 0 27 (.cutWhole 0 26 (.cutWhole 0 25 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 28 (.leaf 6) (.leaf 6)))) (.cutWhole 0 34 (.cutWhole 0 32 (.cutWhole 0 31 (.cutWhole 0 30 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 33 (.leaf 6) (.leaf 6))) (.cutWhole 0 36 (.cutWhole 0 35 (.leaf 6) (.leaf 6)) (.cutWhole 0 37 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 57 (.cutWhole 0 48 (.cutWhole 0 43 (.cutWhole 0 41 (.cutWhole 0 40 (.cutWhole 0 39 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 42 (.leaf 6) (.leaf 6))) (.cutWhole 0 46 (.cutWhole 0 45 (.cutWhole 0 44 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 47 (.leaf 6) (.leaf 6)))) (.cutWhole 0 53 (.cutWhole 0 51 (.cutWhole 0 50 (.cutWhole 0 49 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 52 (.leaf 6) (.leaf 6))) (.cutWhole 0 55 (.cutWhole 0 54 (.leaf 6) (.leaf 6)) (.cutWhole 0 56 (.leaf 6) (.leaf 6))))) (.cutWhole 0 66 (.cutWhole 0 62 (.cutWhole 0 60 (.cutWhole 0 59 (.cutWhole 0 58 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 61 (.leaf 6) (.leaf 6))) (.cutWhole 0 64 (.cutWhole 0 63 (.leaf 6) (.leaf 6)) (.cutWhole 0 65 (.leaf 6) (.leaf 6)))) (.cutWhole 0 71 (.cutWhole 0 69 (.cutWhole 0 68 (.cutWhole 0 67 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 70 (.leaf 6) (.leaf 6))) (.cutWhole 0 73 (.cutWhole 0 72 (.leaf 6) (.leaf 6)) (.cutWhole 0 74 (.leaf 6) (.leaf 6))))))) (.cutWhole 0 113 (.cutWhole 0 94 (.cutWhole 0 85 (.cutWhole 0 80 (.cutWhole 0 78 (.cutWhole 0 77 (.cutWhole 0 76 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 79 (.leaf 6) (.leaf 6))) (.cutWhole 0 83 (.cutWhole 0 82 (.cutWhole 0 81 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 84 (.leaf 6) (.leaf 6)))) (.cutWhole 0 90 (.cutWhole 0 88 (.cutWhole 0 87 (.cutWhole 0 86 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 89 (.leaf 6) (.leaf 6))) (.cutWhole 0 92 (.cutWhole 0 91 (.leaf 6) (.leaf 6)) (.cutWhole 0 93 (.leaf 6) (.leaf 6))))) (.cutWhole 0 104 (.cutWhole 0 99 (.cutWhole 0 97 (.cutWhole 0 96 (.cutWhole 0 95 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 98 (.leaf 6) (.leaf 6))) (.cutWhole 0 102 (.cutWhole 0 101 (.cutWhole 0 100 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 103 (.leaf 6) (.leaf 6)))) (.cutWhole 0 109 (.cutWhole 0 107 (.cutWhole 0 106 (.cutWhole 0 105 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 108 (.leaf 6) (.leaf 6))) (.cutWhole 0 111 (.cutWhole 0 110 (.leaf 6) (.leaf 6)) (.cutWhole 0 112 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 132 (.cutWhole 0 123 (.cutWhole 0 118 (.cutWhole 0 116 (.cutWhole 0 115 (.cutWhole 0 114 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 117 (.leaf 6) (.leaf 6))) (.cutWhole 0 121 (.cutWhole 0 120 (.cutWhole 0 119 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 122 (.leaf 6) (.leaf 6)))) (.cutWhole 0 128 (.cutWhole 0 126 (.cutWhole 0 125 (.cutWhole 0 124 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 127 (.leaf 6) (.leaf 6))) (.cutWhole 0 130 (.cutWhole 0 129 (.leaf 6) (.leaf 6)) (.cutWhole 0 131 (.leaf 6) (.leaf 6))))) (.cutWhole 0 141 (.cutWhole 0 137 (.cutWhole 0 135 (.cutWhole 0 134 (.cutWhole 0 133 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 136 (.leaf 6) (.leaf 6))) (.cutWhole 0 139 (.cutWhole 0 138 (.leaf 6) (.leaf 6)) (.cutWhole 0 140 (.leaf 6) (.leaf 6)))) (.cutWhole 0 146 (.cutWhole 0 144 (.cutWhole 0 143 (.cutWhole 0 142 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 145 (.leaf 6) (.leaf 6))) (.cutWhole 0 148 (.cutWhole 0 147 (.leaf 6) (.leaf 6)) (.cutWhole 0 149 (.leaf 6) (.leaf 6)))))))) (.cutWhole 0 225 (.cutWhole 0 188 (.cutWhole 0 169 (.cutWhole 0 160 (.cutWhole 0 155 (.cutWhole 0 153 (.cutWhole 0 152 (.cutWhole 0 151 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 154 (.leaf 6) (.leaf 6))) (.cutWhole 0 158 (.cutWhole 0 157 (.cutWhole 0 156 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 159 (.leaf 6) (.leaf 6)))) (.cutWhole 0 165 (.cutWhole 0 163 (.cutWhole 0 162 (.cutWhole 0 161 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 164 (.leaf 6) (.leaf 6))) (.cutWhole 0 167 (.cutWhole 0 166 (.leaf 6) (.leaf 6)) (.cutWhole 0 168 (.leaf 6) (.leaf 6))))) (.cutWhole 0 179 (.cutWhole 0 174 (.cutWhole 0 172 (.cutWhole 0 171 (.cutWhole 0 170 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 173 (.leaf 6) (.leaf 6))) (.cutWhole 0 177 (.cutWhole 0 176 (.cutWhole 0 175 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 178 (.leaf 6) (.leaf 6)))) (.cutWhole 0 184 (.cutWhole 0 182 (.cutWhole 0 181 (.cutWhole 0 180 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 183 (.leaf 6) (.leaf 6))) (.cutWhole 0 186 (.cutWhole 0 185 (.leaf 6) (.leaf 6)) (.cutWhole 0 187 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 207 (.cutWhole 0 198 (.cutWhole 0 193 (.cutWhole 0 191 (.cutWhole 0 190 (.cutWhole 0 189 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 192 (.leaf 6) (.leaf 6))) (.cutWhole 0 196 (.cutWhole 0 195 (.cutWhole 0 194 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 197 (.leaf 6) (.leaf 6)))) (.cutWhole 0 203 (.cutWhole 0 201 (.cutWhole 0 200 (.cutWhole 0 199 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 202 (.leaf 6) (.leaf 6))) (.cutWhole 0 205 (.cutWhole 0 204 (.leaf 6) (.leaf 6)) (.cutWhole 0 206 (.leaf 6) (.leaf 6))))) (.cutWhole 0 216 (.cutWhole 0 212 (.cutWhole 0 210 (.cutWhole 0 209 (.cutWhole 0 208 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 211 (.leaf 6) (.leaf 6))) (.cutWhole 0 214 (.cutWhole 0 213 (.leaf 6) (.leaf 6)) (.cutWhole 0 215 (.leaf 6) (.leaf 6)))) (.cutWhole 0 221 (.cutWhole 0 219 (.cutWhole 0 218 (.cutWhole 0 217 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 220 (.leaf 6) (.leaf 6))) (.cutWhole 0 223 (.cutWhole 0 222 (.leaf 6) (.leaf 6)) (.cutWhole 0 224 (.leaf 6) (.leaf 6))))))) (.cutWhole 0 263 (.cutWhole 0 244 (.cutWhole 0 235 (.cutWhole 0 230 (.cutWhole 0 228 (.cutWhole 0 227 (.cutWhole 0 226 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 229 (.leaf 6) (.leaf 6))) (.cutWhole 0 233 (.cutWhole 0 232 (.cutWhole 0 231 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 234 (.leaf 6) (.leaf 6)))) (.cutWhole 0 240 (.cutWhole 0 238 (.cutWhole 0 237 (.cutWhole 0 236 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 239 (.leaf 6) (.leaf 6))) (.cutWhole 0 242 (.cutWhole 0 241 (.leaf 6) (.leaf 6)) (.cutWhole 0 243 (.leaf 6) (.leaf 6))))) (.cutWhole 0 254 (.cutWhole 0 249 (.cutWhole 0 247 (.cutWhole 0 246 (.cutWhole 0 245 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 248 (.leaf 6) (.leaf 6))) (.cutWhole 0 252 (.cutWhole 0 251 (.cutWhole 0 250 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 253 (.leaf 6) (.leaf 6)))) (.cutWhole 0 259 (.cutWhole 0 257 (.cutWhole 0 256 (.cutWhole 0 255 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 258 (.leaf 6) (.leaf 6))) (.cutWhole 0 261 (.cutWhole 0 260 (.leaf 6) (.leaf 6)) (.cutWhole 0 262 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 282 (.cutWhole 0 273 (.cutWhole 0 268 (.cutWhole 0 266 (.cutWhole 0 265 (.cutWhole 0 264 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 267 (.leaf 6) (.leaf 6))) (.cutWhole 0 271 (.cutWhole 0 270 (.cutWhole 0 269 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 272 (.leaf 6) (.leaf 6)))) (.cutWhole 0 278 (.cutWhole 0 276 (.cutWhole 0 275 (.cutWhole 0 274 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 277 (.leaf 6) (.leaf 6))) (.cutWhole 0 280 (.cutWhole 0 279 (.leaf 6) (.leaf 6)) (.cutWhole 0 281 (.leaf 6) (.leaf 6))))) (.cutWhole 0 291 (.cutWhole 0 287 (.cutWhole 0 285 (.cutWhole 0 284 (.cutWhole 0 283 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 286 (.leaf 6) (.leaf 6))) (.cutWhole 0 289 (.cutWhole 0 288 (.leaf 6) (.leaf 6)) (.cutWhole 0 290 (.leaf 6) (.leaf 6)))) (.cutWhole 0 296 (.cutWhole 0 294 (.cutWhole 0 293 (.cutWhole 0 292 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 295 (.leaf 6) (.leaf 6))) (.cutWhole 0 298 (.cutWhole 0 297 (.leaf 6) (.leaf 6)) (.cutWhole 0 299 (.leaf 6) (.leaf 6)))))))))
    (box := [side (1) (300) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
    (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
  unfold Rule2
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
  intro sum
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = sum := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body2_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body2_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, sum)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body2_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k sum
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = sum := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = sum := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body2_3) w2 = (Step.exec Body2_3)^[n] w2 := by
    show (Step.exec Body2_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body2_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k sum
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = sum := y2
  obtain ⟨f, h⟩ := h.peel
  intro missing
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = sum := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = missing := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

end Aporia.BaselProblem
