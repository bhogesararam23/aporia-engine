/-
Fermat's primality test and its liars: that 2^(n - 1) leaves the remainder 1 does not prove that n is prime

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.FermatPseudoprimes

/-- `passes <= prime` -/
def Rule1 (n : ℕ) : Prop :=
  let power : ℝ := 1
  (∀ round < ⌊(n : ℝ) - 1⌋₊,
    let power : ℝ := (fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)^[round] power
    (n : ℝ) ≠ 0) ∧
  let power : ℝ := (fun power : ℝ =>
      let power : ℝ := remainder (power * 2) (n : ℝ)
      power)^[⌊(n : ℝ) - 1⌋₊] power
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < 24,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
      let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
      (divisor, smallest))^[24] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  let passes : ℝ := 1 - min |power - 1| 1
  let prime : ℝ := min smallest 1
  passes ≤ prime

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 600, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_2 : Step :=
  .seq (.set 1 (.rem (.mul (.var 1) (.num 2 2 1 (by norm_num))) (.var 0)))
  (.skip)

/-- One round of the loop, for the checker. -/
noncomputable def Body1_5 : Step :=
  .seq (.set 2 (.add (.var 2) (.num 1 1 1 (by norm_num))))
  (.seq (.set 4 (.min (.max (.sub (.var 0) (.var 2)) (.num 0 0 1 (by norm_num))) (.num 1 1 1 (by norm_num))))
  (.seq (.set 3 (.min (.var 3) (.max (.rem (.var 0) (.var 2)) (.sub (.num 1 1 1 (by norm_num)) (.var 4)))))
  (.skip)))

/-- The opposite of `Rule1`, with everything it needs. -/
def Broken1 (n : ℕ) : Prop :=
  let power : ℝ := 1
  (∀ round < ⌊(n : ℝ) - 1⌋₊,
    let power : ℝ := (fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)^[round] power
    (n : ℝ) ≠ 0) ∧
  let power : ℝ := (fun power : ℝ =>
      let power : ℝ := remainder (power * 2) (n : ℝ)
      power)^[⌊(n : ℝ) - 1⌋₊] power
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < 24,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
      let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
      (divisor, smallest))^[24] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  let passes : ℝ := 1 - min |power - 1| 1
  let prime : ℝ := min smallest 1
  passes > prime

theorem holds1_1 : ∀ n ∈ Set.Icc (3 : ℕ) 340, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 24) Body1_5)
      (.seq (.set 5 (.sub (.num 1 1 1 (by norm_num)) (.min (.abs (.sub (.var 1) (.num 1 1 1 (by norm_num)))) (.num 1 1 1 (by norm_num)))))
      (.seq (.set 6 (.min (.var 3) (.num 1 1 1 (by norm_num))))
      (.skip))))))),
     Rule.le
      (.var 5)
      (.var 6)⟩
    (.cutWhole 0 171 (.cutWhole 0 87 (.cutWhole 0 45 (.cutWhole 0 24 (.cutWhole 0 13 (.cutWhole 0 8 (.cutWhole 0 5 (.cutWhole 0 4 (.cutWhole 0 3 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 7 (.cutWhole 0 6 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 11 (.cutWhole 0 10 (.cutWhole 0 9 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 12 (.leaf 6) (.leaf 6)))) (.cutWhole 0 19 (.cutWhole 0 16 (.cutWhole 0 15 (.cutWhole 0 14 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 18 (.cutWhole 0 17 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 22 (.cutWhole 0 21 (.cutWhole 0 20 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 23 (.leaf 6) (.leaf 6))))) (.cutWhole 0 35 (.cutWhole 0 30 (.cutWhole 0 27 (.cutWhole 0 26 (.cutWhole 0 25 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 29 (.cutWhole 0 28 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 33 (.cutWhole 0 32 (.cutWhole 0 31 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 34 (.leaf 6) (.leaf 6)))) (.cutWhole 0 40 (.cutWhole 0 38 (.cutWhole 0 37 (.cutWhole 0 36 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 39 (.leaf 6) (.leaf 6))) (.cutWhole 0 43 (.cutWhole 0 42 (.cutWhole 0 41 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 44 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 66 (.cutWhole 0 56 (.cutWhole 0 51 (.cutWhole 0 48 (.cutWhole 0 47 (.cutWhole 0 46 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 50 (.cutWhole 0 49 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 54 (.cutWhole 0 53 (.cutWhole 0 52 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 55 (.leaf 6) (.leaf 6)))) (.cutWhole 0 61 (.cutWhole 0 59 (.cutWhole 0 58 (.cutWhole 0 57 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 60 (.leaf 6) (.leaf 6))) (.cutWhole 0 64 (.cutWhole 0 63 (.cutWhole 0 62 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 65 (.leaf 6) (.leaf 6))))) (.cutWhole 0 77 (.cutWhole 0 72 (.cutWhole 0 69 (.cutWhole 0 68 (.cutWhole 0 67 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 71 (.cutWhole 0 70 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 75 (.cutWhole 0 74 (.cutWhole 0 73 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 76 (.leaf 6) (.leaf 6)))) (.cutWhole 0 82 (.cutWhole 0 80 (.cutWhole 0 79 (.cutWhole 0 78 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 81 (.leaf 6) (.leaf 6))) (.cutWhole 0 85 (.cutWhole 0 84 (.cutWhole 0 83 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 86 (.leaf 6) (.leaf 6))))))) (.cutWhole 0 129 (.cutWhole 0 108 (.cutWhole 0 98 (.cutWhole 0 93 (.cutWhole 0 90 (.cutWhole 0 89 (.cutWhole 0 88 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 92 (.cutWhole 0 91 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 96 (.cutWhole 0 95 (.cutWhole 0 94 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 97 (.leaf 6) (.leaf 6)))) (.cutWhole 0 103 (.cutWhole 0 101 (.cutWhole 0 100 (.cutWhole 0 99 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 102 (.leaf 6) (.leaf 6))) (.cutWhole 0 106 (.cutWhole 0 105 (.cutWhole 0 104 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 107 (.leaf 6) (.leaf 6))))) (.cutWhole 0 119 (.cutWhole 0 114 (.cutWhole 0 111 (.cutWhole 0 110 (.cutWhole 0 109 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 113 (.cutWhole 0 112 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 117 (.cutWhole 0 116 (.cutWhole 0 115 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 118 (.leaf 6) (.leaf 6)))) (.cutWhole 0 124 (.cutWhole 0 122 (.cutWhole 0 121 (.cutWhole 0 120 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 123 (.leaf 6) (.leaf 6))) (.cutWhole 0 127 (.cutWhole 0 126 (.cutWhole 0 125 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 128 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 150 (.cutWhole 0 140 (.cutWhole 0 135 (.cutWhole 0 132 (.cutWhole 0 131 (.cutWhole 0 130 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 134 (.cutWhole 0 133 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 138 (.cutWhole 0 137 (.cutWhole 0 136 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 139 (.leaf 6) (.leaf 6)))) (.cutWhole 0 145 (.cutWhole 0 143 (.cutWhole 0 142 (.cutWhole 0 141 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 144 (.leaf 6) (.leaf 6))) (.cutWhole 0 148 (.cutWhole 0 147 (.cutWhole 0 146 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 149 (.leaf 6) (.leaf 6))))) (.cutWhole 0 161 (.cutWhole 0 156 (.cutWhole 0 153 (.cutWhole 0 152 (.cutWhole 0 151 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 155 (.cutWhole 0 154 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 159 (.cutWhole 0 158 (.cutWhole 0 157 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 160 (.leaf 6) (.leaf 6)))) (.cutWhole 0 166 (.cutWhole 0 164 (.cutWhole 0 163 (.cutWhole 0 162 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 165 (.leaf 6) (.leaf 6))) (.cutWhole 0 169 (.cutWhole 0 168 (.cutWhole 0 167 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 170 (.leaf 6) (.leaf 6)))))))) (.cutWhole 0 256 (.cutWhole 0 214 (.cutWhole 0 193 (.cutWhole 0 182 (.cutWhole 0 177 (.cutWhole 0 174 (.cutWhole 0 173 (.cutWhole 0 172 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 176 (.cutWhole 0 175 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 180 (.cutWhole 0 179 (.cutWhole 0 178 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 181 (.leaf 6) (.leaf 6)))) (.cutWhole 0 188 (.cutWhole 0 185 (.cutWhole 0 184 (.cutWhole 0 183 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 187 (.cutWhole 0 186 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 191 (.cutWhole 0 190 (.cutWhole 0 189 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 192 (.leaf 6) (.leaf 6))))) (.cutWhole 0 204 (.cutWhole 0 199 (.cutWhole 0 196 (.cutWhole 0 195 (.cutWhole 0 194 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 198 (.cutWhole 0 197 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 202 (.cutWhole 0 201 (.cutWhole 0 200 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 203 (.leaf 6) (.leaf 6)))) (.cutWhole 0 209 (.cutWhole 0 207 (.cutWhole 0 206 (.cutWhole 0 205 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 208 (.leaf 6) (.leaf 6))) (.cutWhole 0 212 (.cutWhole 0 211 (.cutWhole 0 210 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 213 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 235 (.cutWhole 0 225 (.cutWhole 0 220 (.cutWhole 0 217 (.cutWhole 0 216 (.cutWhole 0 215 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 219 (.cutWhole 0 218 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 223 (.cutWhole 0 222 (.cutWhole 0 221 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 224 (.leaf 6) (.leaf 6)))) (.cutWhole 0 230 (.cutWhole 0 228 (.cutWhole 0 227 (.cutWhole 0 226 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 229 (.leaf 6) (.leaf 6))) (.cutWhole 0 233 (.cutWhole 0 232 (.cutWhole 0 231 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 234 (.leaf 6) (.leaf 6))))) (.cutWhole 0 246 (.cutWhole 0 241 (.cutWhole 0 238 (.cutWhole 0 237 (.cutWhole 0 236 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 240 (.cutWhole 0 239 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 244 (.cutWhole 0 243 (.cutWhole 0 242 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 245 (.leaf 6) (.leaf 6)))) (.cutWhole 0 251 (.cutWhole 0 249 (.cutWhole 0 248 (.cutWhole 0 247 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 250 (.leaf 6) (.leaf 6))) (.cutWhole 0 254 (.cutWhole 0 253 (.cutWhole 0 252 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 255 (.leaf 6) (.leaf 6))))))) (.cutWhole 0 298 (.cutWhole 0 277 (.cutWhole 0 267 (.cutWhole 0 262 (.cutWhole 0 259 (.cutWhole 0 258 (.cutWhole 0 257 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 261 (.cutWhole 0 260 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 265 (.cutWhole 0 264 (.cutWhole 0 263 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 266 (.leaf 6) (.leaf 6)))) (.cutWhole 0 272 (.cutWhole 0 270 (.cutWhole 0 269 (.cutWhole 0 268 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 271 (.leaf 6) (.leaf 6))) (.cutWhole 0 275 (.cutWhole 0 274 (.cutWhole 0 273 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 276 (.leaf 6) (.leaf 6))))) (.cutWhole 0 288 (.cutWhole 0 283 (.cutWhole 0 280 (.cutWhole 0 279 (.cutWhole 0 278 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 282 (.cutWhole 0 281 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 286 (.cutWhole 0 285 (.cutWhole 0 284 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 287 (.leaf 6) (.leaf 6)))) (.cutWhole 0 293 (.cutWhole 0 291 (.cutWhole 0 290 (.cutWhole 0 289 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 292 (.leaf 6) (.leaf 6))) (.cutWhole 0 296 (.cutWhole 0 295 (.cutWhole 0 294 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 297 (.leaf 6) (.leaf 6)))))) (.cutWhole 0 319 (.cutWhole 0 309 (.cutWhole 0 304 (.cutWhole 0 301 (.cutWhole 0 300 (.cutWhole 0 299 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 303 (.cutWhole 0 302 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 307 (.cutWhole 0 306 (.cutWhole 0 305 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 308 (.leaf 6) (.leaf 6)))) (.cutWhole 0 314 (.cutWhole 0 312 (.cutWhole 0 311 (.cutWhole 0 310 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 313 (.leaf 6) (.leaf 6))) (.cutWhole 0 317 (.cutWhole 0 316 (.cutWhole 0 315 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 318 (.leaf 6) (.leaf 6))))) (.cutWhole 0 330 (.cutWhole 0 325 (.cutWhole 0 322 (.cutWhole 0 321 (.cutWhole 0 320 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 324 (.cutWhole 0 323 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 328 (.cutWhole 0 327 (.cutWhole 0 326 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 329 (.leaf 6) (.leaf 6)))) (.cutWhole 0 335 (.cutWhole 0 333 (.cutWhole 0 332 (.cutWhole 0 331 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 334 (.leaf 6) (.leaf 6))) (.cutWhole 0 338 (.cutWhole 0 337 (.cutWhole 0 336 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 339 (.leaf 6) (.leaf 6)))))))))
    (box := [side (3) (340) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule1
  obtain ⟨f, h⟩ := h.peel
  intro power
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = power := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) = ⌊(n : ℝ) - 1⌋₊ := by simp only [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := power) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below power
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = power := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2
  have all : Step.exec (Step.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2) w1 = (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key (⌊(n : ℝ) - 1⌋₊)
  generalize (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 = w101 at h y0 y1
  clear all key count
  intro power
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = power := y1
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = power := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = divisor := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = power := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = divisor := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = smallest := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w103 (.fix 24) = 24 := by rfl
  have key := iterate_same (f := Step.exec Body1_5)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = power ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_5, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w103) (t := (divisor, smallest)) ⟨x0_103, x1_103, x2_103, x3_103⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_5)^[round] w103 = w104 at f y0 y1 y2 y3
    have x0_104 : w104 0 = (n : ℝ) := y0
    have x1_104 : w104 1 = power := y1
    intro divisor smallest
    have x2_104 : w104 2 = divisor := y2
    have x3_104 : w104 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w104 = w105 at g
    have x0_105 : w105 0 = (n : ℝ) := by rw [← hw]; exact x0_104
    have x1_105 : w105 1 = power := by rw [← hw]; exact x1_104
    have x3_105 : w105 3 = smallest := by rw [← hw]; exact x3_104
    have x2_105 : w105 2 = divisor := by
      rw [← hw]
      show Ex.eval w104 _ = _
      simp only [Ex.eval, x0_104, x1_104, x2_104, x3_104] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro proper
    generalize hw : Step.exec (Step.set _ _) w105 = w106 at g
    have x0_106 : w106 0 = (n : ℝ) := by rw [← hw]; exact x0_105
    have x1_106 : w106 1 = power := by rw [← hw]; exact x1_105
    have x3_106 : w106 3 = smallest := by rw [← hw]; exact x3_105
    have x2_106 : w106 2 = divisor := by rw [← hw]; exact x2_105
    have x4_106 : w106 4 = proper := by
      rw [← hw]
      show Ex.eval w105 _ = _
      simp only [Ex.eval, x0_105, x1_105, x3_105, x2_105] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_106, x1_106, x3_106, x2_106, x4_106] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix 24) Body1_5) w103 = (Step.exec Body1_5)^[24] w103 := by
    show (Step.exec Body1_5)^[_] w103 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 24
  generalize (Step.exec Body1_5)^[24] w103 = w203 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_203 : w203 0 = (n : ℝ) := y0
  have x1_203 : w203 1 = power := y1
  intro divisor smallest
  have x2_203 : w203 2 = divisor := y2
  have x3_203 : w203 3 = smallest := y3
  obtain ⟨f, h⟩ := h.peel
  intro passes
  generalize hw : Step.exec (Step.set _ _) w203 = w204 at h
  have x0_204 : w204 0 = (n : ℝ) := by rw [← hw]; exact x0_203
  have x1_204 : w204 1 = power := by rw [← hw]; exact x1_203
  have x2_204 : w204 2 = divisor := by rw [← hw]; exact x2_203
  have x3_204 : w204 3 = smallest := by rw [← hw]; exact x3_203
  have x5_204 : w204 5 = passes := by
    rw [← hw]
    show Ex.eval w203 _ = _
    simp only [Ex.eval, x0_203, x1_203, x2_203, x3_203] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro prime
  generalize hw : Step.exec (Step.set _ _) w204 = w205 at h
  have x0_205 : w205 0 = (n : ℝ) := by rw [← hw]; exact x0_204
  have x1_205 : w205 1 = power := by rw [← hw]; exact x1_204
  have x2_205 : w205 2 = divisor := by rw [← hw]; exact x2_204
  have x3_205 : w205 3 = smallest := by rw [← hw]; exact x3_204
  have x5_205 : w205 5 = passes := by rw [← hw]; exact x5_204
  have x6_205 : w205 6 = prime := by
    rw [← hw]
    show Ex.eval w204 _ = _
    simp only [Ex.eval, x0_204, x1_204, x2_204, x3_204, x5_204] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_205, x1_205, x2_205, x3_205, x5_205, x6_205] using r.2.2

theorem oppositebroken1_2 : ∀ n ∈ Set.Icc (341 : ℕ) 341, Broken1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 24) Body1_5)
      (.seq (.set 5 (.sub (.num 1 1 1 (by norm_num)) (.min (.abs (.sub (.var 1) (.num 1 1 1 (by norm_num)))) (.num 1 1 1 (by norm_num)))))
      (.seq (.set 6 (.min (.var 3) (.num 1 1 1 (by norm_num))))
      (.skip))))))),
     Rule.lt
      (.var 6)
      (.var 5)⟩
    (.leaf 6)
    (box := [side (341) (341) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0, 0] = w0 at h x0_0
  unfold Broken1
  obtain ⟨f, h⟩ := h.peel
  intro power
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = power := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) = ⌊(n : ℝ) - 1⌋₊ := by simp only [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := power) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below power
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = power := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2
  have all : Step.exec (Step.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2) w1 = (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key (⌊(n : ℝ) - 1⌋₊)
  generalize (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 = w101 at h y0 y1
  clear all key count
  intro power
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = power := y1
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = power := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = divisor := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = power := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = divisor := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = smallest := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w103 (.fix 24) = 24 := by rfl
  have key := iterate_same (f := Step.exec Body1_5)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = power ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_5, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w103) (t := (divisor, smallest)) ⟨x0_103, x1_103, x2_103, x3_103⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_5)^[round] w103 = w104 at f y0 y1 y2 y3
    have x0_104 : w104 0 = (n : ℝ) := y0
    have x1_104 : w104 1 = power := y1
    intro divisor smallest
    have x2_104 : w104 2 = divisor := y2
    have x3_104 : w104 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w104 = w105 at g
    have x0_105 : w105 0 = (n : ℝ) := by rw [← hw]; exact x0_104
    have x1_105 : w105 1 = power := by rw [← hw]; exact x1_104
    have x3_105 : w105 3 = smallest := by rw [← hw]; exact x3_104
    have x2_105 : w105 2 = divisor := by
      rw [← hw]
      show Ex.eval w104 _ = _
      simp only [Ex.eval, x0_104, x1_104, x2_104, x3_104] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro proper
    generalize hw : Step.exec (Step.set _ _) w105 = w106 at g
    have x0_106 : w106 0 = (n : ℝ) := by rw [← hw]; exact x0_105
    have x1_106 : w106 1 = power := by rw [← hw]; exact x1_105
    have x3_106 : w106 3 = smallest := by rw [← hw]; exact x3_105
    have x2_106 : w106 2 = divisor := by rw [← hw]; exact x2_105
    have x4_106 : w106 4 = proper := by
      rw [← hw]
      show Ex.eval w105 _ = _
      simp only [Ex.eval, x0_105, x1_105, x3_105, x2_105] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_106, x1_106, x3_106, x2_106, x4_106] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix 24) Body1_5) w103 = (Step.exec Body1_5)^[24] w103 := by
    show (Step.exec Body1_5)^[_] w103 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 24
  generalize (Step.exec Body1_5)^[24] w103 = w203 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_203 : w203 0 = (n : ℝ) := y0
  have x1_203 : w203 1 = power := y1
  intro divisor smallest
  have x2_203 : w203 2 = divisor := y2
  have x3_203 : w203 3 = smallest := y3
  obtain ⟨f, h⟩ := h.peel
  intro passes
  generalize hw : Step.exec (Step.set _ _) w203 = w204 at h
  have x0_204 : w204 0 = (n : ℝ) := by rw [← hw]; exact x0_203
  have x1_204 : w204 1 = power := by rw [← hw]; exact x1_203
  have x2_204 : w204 2 = divisor := by rw [← hw]; exact x2_203
  have x3_204 : w204 3 = smallest := by rw [← hw]; exact x3_203
  have x5_204 : w204 5 = passes := by
    rw [← hw]
    show Ex.eval w203 _ = _
    simp only [Ex.eval, x0_203, x1_203, x2_203, x3_203] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro prime
  generalize hw : Step.exec (Step.set _ _) w204 = w205 at h
  have x0_205 : w205 0 = (n : ℝ) := by rw [← hw]; exact x0_204
  have x1_205 : w205 1 = power := by rw [← hw]; exact x1_204
  have x2_205 : w205 2 = divisor := by rw [← hw]; exact x2_204
  have x3_205 : w205 3 = smallest := by rw [← hw]; exact x3_204
  have x5_205 : w205 5 = passes := by rw [← hw]; exact x5_204
  have x6_205 : w205 6 = prime := by
    rw [← hw]
    show Ex.eval w204 _ = _
    simp only [Ex.eval, x0_204, x1_204, x2_204, x3_204, x5_204] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_205, x1_205, x2_205, x3_205, x5_205, x6_205] using r.2.2

theorem broken1_2 : ∀ n ∈ Set.Icc (341 : ℕ) 341, ¬ Rule1 n := by
  intro n h1 told
  exact absurd told.2.2 (not_le.2 (oppositebroken1_2 _ h1).2.2)

theorem holds1_3 : ∀ n ∈ Set.Icc (342 : ℕ) 560, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 24) Body1_5)
      (.seq (.set 5 (.sub (.num 1 1 1 (by norm_num)) (.min (.abs (.sub (.var 1) (.num 1 1 1 (by norm_num)))) (.num 1 1 1 (by norm_num)))))
      (.seq (.set 6 (.min (.var 3) (.num 1 1 1 (by norm_num))))
      (.skip))))))),
     Rule.le
      (.var 5)
      (.var 6)⟩
    (.cutWhole 0 451 (.cutWhole 0 396 (.cutWhole 0 369 (.cutWhole 0 355 (.cutWhole 0 348 (.cutWhole 0 345 (.cutWhole 0 343 (.cutWhole 0 342 (.leaf 6) (.leaf 6)) (.cutWhole 0 344 (.leaf 6) (.leaf 6))) (.cutWhole 0 347 (.cutWhole 0 346 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 352 (.cutWhole 0 350 (.cutWhole 0 349 (.leaf 6) (.leaf 6)) (.cutWhole 0 351 (.leaf 6) (.leaf 6))) (.cutWhole 0 354 (.cutWhole 0 353 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 362 (.cutWhole 0 359 (.cutWhole 0 357 (.cutWhole 0 356 (.leaf 6) (.leaf 6)) (.cutWhole 0 358 (.leaf 6) (.leaf 6))) (.cutWhole 0 361 (.cutWhole 0 360 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 366 (.cutWhole 0 364 (.cutWhole 0 363 (.leaf 6) (.leaf 6)) (.cutWhole 0 365 (.leaf 6) (.leaf 6))) (.cutWhole 0 368 (.cutWhole 0 367 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 383 (.cutWhole 0 376 (.cutWhole 0 373 (.cutWhole 0 371 (.cutWhole 0 370 (.leaf 6) (.leaf 6)) (.cutWhole 0 372 (.leaf 6) (.leaf 6))) (.cutWhole 0 375 (.cutWhole 0 374 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 380 (.cutWhole 0 378 (.cutWhole 0 377 (.leaf 6) (.leaf 6)) (.cutWhole 0 379 (.leaf 6) (.leaf 6))) (.cutWhole 0 382 (.cutWhole 0 381 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 390 (.cutWhole 0 387 (.cutWhole 0 385 (.cutWhole 0 384 (.leaf 6) (.leaf 6)) (.cutWhole 0 386 (.leaf 6) (.leaf 6))) (.cutWhole 0 389 (.cutWhole 0 388 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 393 (.cutWhole 0 392 (.cutWhole 0 391 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 395 (.cutWhole 0 394 (.leaf 6) (.leaf 6)) (.leaf 6)))))) (.cutWhole 0 424 (.cutWhole 0 410 (.cutWhole 0 403 (.cutWhole 0 400 (.cutWhole 0 398 (.cutWhole 0 397 (.leaf 6) (.leaf 6)) (.cutWhole 0 399 (.leaf 6) (.leaf 6))) (.cutWhole 0 402 (.cutWhole 0 401 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 407 (.cutWhole 0 405 (.cutWhole 0 404 (.leaf 6) (.leaf 6)) (.cutWhole 0 406 (.leaf 6) (.leaf 6))) (.cutWhole 0 409 (.cutWhole 0 408 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 417 (.cutWhole 0 414 (.cutWhole 0 412 (.cutWhole 0 411 (.leaf 6) (.leaf 6)) (.cutWhole 0 413 (.leaf 6) (.leaf 6))) (.cutWhole 0 416 (.cutWhole 0 415 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 421 (.cutWhole 0 419 (.cutWhole 0 418 (.leaf 6) (.leaf 6)) (.cutWhole 0 420 (.leaf 6) (.leaf 6))) (.cutWhole 0 423 (.cutWhole 0 422 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 438 (.cutWhole 0 431 (.cutWhole 0 428 (.cutWhole 0 426 (.cutWhole 0 425 (.leaf 6) (.leaf 6)) (.cutWhole 0 427 (.leaf 6) (.leaf 6))) (.cutWhole 0 430 (.cutWhole 0 429 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 435 (.cutWhole 0 433 (.cutWhole 0 432 (.leaf 6) (.leaf 6)) (.cutWhole 0 434 (.leaf 6) (.leaf 6))) (.cutWhole 0 437 (.cutWhole 0 436 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 445 (.cutWhole 0 442 (.cutWhole 0 440 (.cutWhole 0 439 (.leaf 6) (.leaf 6)) (.cutWhole 0 441 (.leaf 6) (.leaf 6))) (.cutWhole 0 444 (.cutWhole 0 443 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 448 (.cutWhole 0 447 (.cutWhole 0 446 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 450 (.cutWhole 0 449 (.leaf 6) (.leaf 6)) (.leaf 6))))))) (.cutWhole 0 506 (.cutWhole 0 479 (.cutWhole 0 465 (.cutWhole 0 458 (.cutWhole 0 455 (.cutWhole 0 453 (.cutWhole 0 452 (.leaf 6) (.leaf 6)) (.cutWhole 0 454 (.leaf 6) (.leaf 6))) (.cutWhole 0 457 (.cutWhole 0 456 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 462 (.cutWhole 0 460 (.cutWhole 0 459 (.leaf 6) (.leaf 6)) (.cutWhole 0 461 (.leaf 6) (.leaf 6))) (.cutWhole 0 464 (.cutWhole 0 463 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 472 (.cutWhole 0 469 (.cutWhole 0 467 (.cutWhole 0 466 (.leaf 6) (.leaf 6)) (.cutWhole 0 468 (.leaf 6) (.leaf 6))) (.cutWhole 0 471 (.cutWhole 0 470 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 476 (.cutWhole 0 474 (.cutWhole 0 473 (.leaf 6) (.leaf 6)) (.cutWhole 0 475 (.leaf 6) (.leaf 6))) (.cutWhole 0 478 (.cutWhole 0 477 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 493 (.cutWhole 0 486 (.cutWhole 0 483 (.cutWhole 0 481 (.cutWhole 0 480 (.leaf 6) (.leaf 6)) (.cutWhole 0 482 (.leaf 6) (.leaf 6))) (.cutWhole 0 485 (.cutWhole 0 484 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 490 (.cutWhole 0 488 (.cutWhole 0 487 (.leaf 6) (.leaf 6)) (.cutWhole 0 489 (.leaf 6) (.leaf 6))) (.cutWhole 0 492 (.cutWhole 0 491 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 500 (.cutWhole 0 497 (.cutWhole 0 495 (.cutWhole 0 494 (.leaf 6) (.leaf 6)) (.cutWhole 0 496 (.leaf 6) (.leaf 6))) (.cutWhole 0 499 (.cutWhole 0 498 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 503 (.cutWhole 0 502 (.cutWhole 0 501 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 505 (.cutWhole 0 504 (.leaf 6) (.leaf 6)) (.leaf 6)))))) (.cutWhole 0 533 (.cutWhole 0 520 (.cutWhole 0 513 (.cutWhole 0 510 (.cutWhole 0 508 (.cutWhole 0 507 (.leaf 6) (.leaf 6)) (.cutWhole 0 509 (.leaf 6) (.leaf 6))) (.cutWhole 0 512 (.cutWhole 0 511 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 517 (.cutWhole 0 515 (.cutWhole 0 514 (.leaf 6) (.leaf 6)) (.cutWhole 0 516 (.leaf 6) (.leaf 6))) (.cutWhole 0 519 (.cutWhole 0 518 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 527 (.cutWhole 0 524 (.cutWhole 0 522 (.cutWhole 0 521 (.leaf 6) (.leaf 6)) (.cutWhole 0 523 (.leaf 6) (.leaf 6))) (.cutWhole 0 526 (.cutWhole 0 525 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 530 (.cutWhole 0 529 (.cutWhole 0 528 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 532 (.cutWhole 0 531 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 547 (.cutWhole 0 540 (.cutWhole 0 537 (.cutWhole 0 535 (.cutWhole 0 534 (.leaf 6) (.leaf 6)) (.cutWhole 0 536 (.leaf 6) (.leaf 6))) (.cutWhole 0 539 (.cutWhole 0 538 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 544 (.cutWhole 0 542 (.cutWhole 0 541 (.leaf 6) (.leaf 6)) (.cutWhole 0 543 (.leaf 6) (.leaf 6))) (.cutWhole 0 546 (.cutWhole 0 545 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 554 (.cutWhole 0 551 (.cutWhole 0 549 (.cutWhole 0 548 (.leaf 6) (.leaf 6)) (.cutWhole 0 550 (.leaf 6) (.leaf 6))) (.cutWhole 0 553 (.cutWhole 0 552 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 557 (.cutWhole 0 556 (.cutWhole 0 555 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 559 (.cutWhole 0 558 (.leaf 6) (.leaf 6)) (.leaf 6))))))))
    (box := [side (342) (560) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule1
  obtain ⟨f, h⟩ := h.peel
  intro power
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = power := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) = ⌊(n : ℝ) - 1⌋₊ := by simp only [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := power) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below power
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = power := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2
  have all : Step.exec (Step.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2) w1 = (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key (⌊(n : ℝ) - 1⌋₊)
  generalize (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 = w101 at h y0 y1
  clear all key count
  intro power
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = power := y1
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = power := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = divisor := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = power := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = divisor := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = smallest := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w103 (.fix 24) = 24 := by rfl
  have key := iterate_same (f := Step.exec Body1_5)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = power ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_5, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w103) (t := (divisor, smallest)) ⟨x0_103, x1_103, x2_103, x3_103⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_5)^[round] w103 = w104 at f y0 y1 y2 y3
    have x0_104 : w104 0 = (n : ℝ) := y0
    have x1_104 : w104 1 = power := y1
    intro divisor smallest
    have x2_104 : w104 2 = divisor := y2
    have x3_104 : w104 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w104 = w105 at g
    have x0_105 : w105 0 = (n : ℝ) := by rw [← hw]; exact x0_104
    have x1_105 : w105 1 = power := by rw [← hw]; exact x1_104
    have x3_105 : w105 3 = smallest := by rw [← hw]; exact x3_104
    have x2_105 : w105 2 = divisor := by
      rw [← hw]
      show Ex.eval w104 _ = _
      simp only [Ex.eval, x0_104, x1_104, x2_104, x3_104] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro proper
    generalize hw : Step.exec (Step.set _ _) w105 = w106 at g
    have x0_106 : w106 0 = (n : ℝ) := by rw [← hw]; exact x0_105
    have x1_106 : w106 1 = power := by rw [← hw]; exact x1_105
    have x3_106 : w106 3 = smallest := by rw [← hw]; exact x3_105
    have x2_106 : w106 2 = divisor := by rw [← hw]; exact x2_105
    have x4_106 : w106 4 = proper := by
      rw [← hw]
      show Ex.eval w105 _ = _
      simp only [Ex.eval, x0_105, x1_105, x3_105, x2_105] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_106, x1_106, x3_106, x2_106, x4_106] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix 24) Body1_5) w103 = (Step.exec Body1_5)^[24] w103 := by
    show (Step.exec Body1_5)^[_] w103 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 24
  generalize (Step.exec Body1_5)^[24] w103 = w203 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_203 : w203 0 = (n : ℝ) := y0
  have x1_203 : w203 1 = power := y1
  intro divisor smallest
  have x2_203 : w203 2 = divisor := y2
  have x3_203 : w203 3 = smallest := y3
  obtain ⟨f, h⟩ := h.peel
  intro passes
  generalize hw : Step.exec (Step.set _ _) w203 = w204 at h
  have x0_204 : w204 0 = (n : ℝ) := by rw [← hw]; exact x0_203
  have x1_204 : w204 1 = power := by rw [← hw]; exact x1_203
  have x2_204 : w204 2 = divisor := by rw [← hw]; exact x2_203
  have x3_204 : w204 3 = smallest := by rw [← hw]; exact x3_203
  have x5_204 : w204 5 = passes := by
    rw [← hw]
    show Ex.eval w203 _ = _
    simp only [Ex.eval, x0_203, x1_203, x2_203, x3_203] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro prime
  generalize hw : Step.exec (Step.set _ _) w204 = w205 at h
  have x0_205 : w205 0 = (n : ℝ) := by rw [← hw]; exact x0_204
  have x1_205 : w205 1 = power := by rw [← hw]; exact x1_204
  have x2_205 : w205 2 = divisor := by rw [← hw]; exact x2_204
  have x3_205 : w205 3 = smallest := by rw [← hw]; exact x3_204
  have x5_205 : w205 5 = passes := by rw [← hw]; exact x5_204
  have x6_205 : w205 6 = prime := by
    rw [← hw]
    show Ex.eval w204 _ = _
    simp only [Ex.eval, x0_204, x1_204, x2_204, x3_204, x5_204] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_205, x1_205, x2_205, x3_205, x5_205, x6_205] using r.2.2

theorem oppositebroken1_4 : ∀ n ∈ Set.Icc (561 : ℕ) 561, Broken1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 24) Body1_5)
      (.seq (.set 5 (.sub (.num 1 1 1 (by norm_num)) (.min (.abs (.sub (.var 1) (.num 1 1 1 (by norm_num)))) (.num 1 1 1 (by norm_num)))))
      (.seq (.set 6 (.min (.var 3) (.num 1 1 1 (by norm_num))))
      (.skip))))))),
     Rule.lt
      (.var 6)
      (.var 5)⟩
    (.leaf 6)
    (box := [side (561) (561) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0, 0] = w0 at h x0_0
  unfold Broken1
  obtain ⟨f, h⟩ := h.peel
  intro power
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = power := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) = ⌊(n : ℝ) - 1⌋₊ := by simp only [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := power) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below power
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = power := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2
  have all : Step.exec (Step.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2) w1 = (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key (⌊(n : ℝ) - 1⌋₊)
  generalize (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 = w101 at h y0 y1
  clear all key count
  intro power
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = power := y1
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = power := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = divisor := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = power := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = divisor := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = smallest := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w103 (.fix 24) = 24 := by rfl
  have key := iterate_same (f := Step.exec Body1_5)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = power ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_5, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w103) (t := (divisor, smallest)) ⟨x0_103, x1_103, x2_103, x3_103⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_5)^[round] w103 = w104 at f y0 y1 y2 y3
    have x0_104 : w104 0 = (n : ℝ) := y0
    have x1_104 : w104 1 = power := y1
    intro divisor smallest
    have x2_104 : w104 2 = divisor := y2
    have x3_104 : w104 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w104 = w105 at g
    have x0_105 : w105 0 = (n : ℝ) := by rw [← hw]; exact x0_104
    have x1_105 : w105 1 = power := by rw [← hw]; exact x1_104
    have x3_105 : w105 3 = smallest := by rw [← hw]; exact x3_104
    have x2_105 : w105 2 = divisor := by
      rw [← hw]
      show Ex.eval w104 _ = _
      simp only [Ex.eval, x0_104, x1_104, x2_104, x3_104] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro proper
    generalize hw : Step.exec (Step.set _ _) w105 = w106 at g
    have x0_106 : w106 0 = (n : ℝ) := by rw [← hw]; exact x0_105
    have x1_106 : w106 1 = power := by rw [← hw]; exact x1_105
    have x3_106 : w106 3 = smallest := by rw [← hw]; exact x3_105
    have x2_106 : w106 2 = divisor := by rw [← hw]; exact x2_105
    have x4_106 : w106 4 = proper := by
      rw [← hw]
      show Ex.eval w105 _ = _
      simp only [Ex.eval, x0_105, x1_105, x3_105, x2_105] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_106, x1_106, x3_106, x2_106, x4_106] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix 24) Body1_5) w103 = (Step.exec Body1_5)^[24] w103 := by
    show (Step.exec Body1_5)^[_] w103 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 24
  generalize (Step.exec Body1_5)^[24] w103 = w203 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_203 : w203 0 = (n : ℝ) := y0
  have x1_203 : w203 1 = power := y1
  intro divisor smallest
  have x2_203 : w203 2 = divisor := y2
  have x3_203 : w203 3 = smallest := y3
  obtain ⟨f, h⟩ := h.peel
  intro passes
  generalize hw : Step.exec (Step.set _ _) w203 = w204 at h
  have x0_204 : w204 0 = (n : ℝ) := by rw [← hw]; exact x0_203
  have x1_204 : w204 1 = power := by rw [← hw]; exact x1_203
  have x2_204 : w204 2 = divisor := by rw [← hw]; exact x2_203
  have x3_204 : w204 3 = smallest := by rw [← hw]; exact x3_203
  have x5_204 : w204 5 = passes := by
    rw [← hw]
    show Ex.eval w203 _ = _
    simp only [Ex.eval, x0_203, x1_203, x2_203, x3_203] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro prime
  generalize hw : Step.exec (Step.set _ _) w204 = w205 at h
  have x0_205 : w205 0 = (n : ℝ) := by rw [← hw]; exact x0_204
  have x1_205 : w205 1 = power := by rw [← hw]; exact x1_204
  have x2_205 : w205 2 = divisor := by rw [← hw]; exact x2_204
  have x3_205 : w205 3 = smallest := by rw [← hw]; exact x3_204
  have x5_205 : w205 5 = passes := by rw [← hw]; exact x5_204
  have x6_205 : w205 6 = prime := by
    rw [← hw]
    show Ex.eval w204 _ = _
    simp only [Ex.eval, x0_204, x1_204, x2_204, x3_204, x5_204] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_205, x1_205, x2_205, x3_205, x5_205, x6_205] using r.2.2

theorem broken1_4 : ∀ n ∈ Set.Icc (561 : ℕ) 561, ¬ Rule1 n := by
  intro n h1 told
  exact absurd told.2.2 (not_le.2 (oppositebroken1_4 _ h1).2.2)

theorem holds1_5 : ∀ n ∈ Set.Icc (562 : ℕ) 600, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 24) Body1_5)
      (.seq (.set 5 (.sub (.num 1 1 1 (by norm_num)) (.min (.abs (.sub (.var 1) (.num 1 1 1 (by norm_num)))) (.num 1 1 1 (by norm_num)))))
      (.seq (.set 6 (.min (.var 3) (.num 1 1 1 (by norm_num))))
      (.skip))))))),
     Rule.le
      (.var 5)
      (.var 6)⟩
    (.cutWhole 0 581 (.cutWhole 0 571 (.cutWhole 0 566 (.cutWhole 0 564 (.cutWhole 0 563 (.cutWhole 0 562 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 565 (.leaf 6) (.leaf 6))) (.cutWhole 0 569 (.cutWhole 0 568 (.cutWhole 0 567 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 570 (.leaf 6) (.leaf 6)))) (.cutWhole 0 576 (.cutWhole 0 574 (.cutWhole 0 573 (.cutWhole 0 572 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 575 (.leaf 6) (.leaf 6))) (.cutWhole 0 579 (.cutWhole 0 578 (.cutWhole 0 577 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 580 (.leaf 6) (.leaf 6))))) (.cutWhole 0 591 (.cutWhole 0 586 (.cutWhole 0 584 (.cutWhole 0 583 (.cutWhole 0 582 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 585 (.leaf 6) (.leaf 6))) (.cutWhole 0 589 (.cutWhole 0 588 (.cutWhole 0 587 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 590 (.leaf 6) (.leaf 6)))) (.cutWhole 0 596 (.cutWhole 0 594 (.cutWhole 0 593 (.cutWhole 0 592 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 595 (.leaf 6) (.leaf 6))) (.cutWhole 0 598 (.cutWhole 0 597 (.leaf 6) (.leaf 6)) (.cutWhole 0 599 (.leaf 6) (.leaf 6))))))
    (box := [side (562) (600) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule1
  obtain ⟨f, h⟩ := h.peel
  intro power
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = power := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) = ⌊(n : ℝ) - 1⌋₊ := by simp only [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := power) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below power
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = power := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2
  have all : Step.exec (Step.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2) w1 = (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key (⌊(n : ℝ) - 1⌋₊)
  generalize (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 = w101 at h y0 y1
  clear all key count
  intro power
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = power := y1
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = power := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = divisor := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = power := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = divisor := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = smallest := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w103 (.fix 24) = 24 := by rfl
  have key := iterate_same (f := Step.exec Body1_5)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = power ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_5, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w103) (t := (divisor, smallest)) ⟨x0_103, x1_103, x2_103, x3_103⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_5)^[round] w103 = w104 at f y0 y1 y2 y3
    have x0_104 : w104 0 = (n : ℝ) := y0
    have x1_104 : w104 1 = power := y1
    intro divisor smallest
    have x2_104 : w104 2 = divisor := y2
    have x3_104 : w104 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w104 = w105 at g
    have x0_105 : w105 0 = (n : ℝ) := by rw [← hw]; exact x0_104
    have x1_105 : w105 1 = power := by rw [← hw]; exact x1_104
    have x3_105 : w105 3 = smallest := by rw [← hw]; exact x3_104
    have x2_105 : w105 2 = divisor := by
      rw [← hw]
      show Ex.eval w104 _ = _
      simp only [Ex.eval, x0_104, x1_104, x2_104, x3_104] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro proper
    generalize hw : Step.exec (Step.set _ _) w105 = w106 at g
    have x0_106 : w106 0 = (n : ℝ) := by rw [← hw]; exact x0_105
    have x1_106 : w106 1 = power := by rw [← hw]; exact x1_105
    have x3_106 : w106 3 = smallest := by rw [← hw]; exact x3_105
    have x2_106 : w106 2 = divisor := by rw [← hw]; exact x2_105
    have x4_106 : w106 4 = proper := by
      rw [← hw]
      show Ex.eval w105 _ = _
      simp only [Ex.eval, x0_105, x1_105, x3_105, x2_105] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_106, x1_106, x3_106, x2_106, x4_106] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix 24) Body1_5) w103 = (Step.exec Body1_5)^[24] w103 := by
    show (Step.exec Body1_5)^[_] w103 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 24
  generalize (Step.exec Body1_5)^[24] w103 = w203 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_203 : w203 0 = (n : ℝ) := y0
  have x1_203 : w203 1 = power := y1
  intro divisor smallest
  have x2_203 : w203 2 = divisor := y2
  have x3_203 : w203 3 = smallest := y3
  obtain ⟨f, h⟩ := h.peel
  intro passes
  generalize hw : Step.exec (Step.set _ _) w203 = w204 at h
  have x0_204 : w204 0 = (n : ℝ) := by rw [← hw]; exact x0_203
  have x1_204 : w204 1 = power := by rw [← hw]; exact x1_203
  have x2_204 : w204 2 = divisor := by rw [← hw]; exact x2_203
  have x3_204 : w204 3 = smallest := by rw [← hw]; exact x3_203
  have x5_204 : w204 5 = passes := by
    rw [← hw]
    show Ex.eval w203 _ = _
    simp only [Ex.eval, x0_203, x1_203, x2_203, x3_203] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro prime
  generalize hw : Step.exec (Step.set _ _) w204 = w205 at h
  have x0_205 : w205 0 = (n : ℝ) := by rw [← hw]; exact x0_204
  have x1_205 : w205 1 = power := by rw [← hw]; exact x1_204
  have x2_205 : w205 2 = divisor := by rw [← hw]; exact x2_204
  have x3_205 : w205 3 = smallest := by rw [← hw]; exact x3_204
  have x5_205 : w205 5 = passes := by rw [← hw]; exact x5_204
  have x6_205 : w205 6 = prime := by
    rw [← hw]
    show Ex.eval w204 _ = _
    simp only [Ex.eval, x0_204, x1_204, x2_204, x3_204, x5_204] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_205, x1_205, x2_205, x3_205, x5_205, x6_205] using r.2.2

end Aporia.FermatPseudoprimes
