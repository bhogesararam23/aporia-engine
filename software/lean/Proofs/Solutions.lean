/-
Equations with one solution: it exists because a continuous function takes every value in between, and there is no second one
because the function rises. The statements are those of the catalogue.
-/
import Laws.KeplerEquation
import Laws.OstwaldDilution

namespace Aporia

theorem OstwaldDilution.claim1 : OstwaldDilution.Claim1 := by
  intro k hk c hc
  have hk0 : 0 < k := by have := hk.1; norm_num at this; linarith
  have hc0 : 0 < c := by have := hc.1; linarith
  show {d : ℝ | d ∈ Set.Icc (0 : ℝ) 1 ∧ c * d * d = k * (1 - d)}.ncard = 1
  have cont : ContinuousOn (fun d : ℝ => c * d * d - k * (1 - d)) (Set.Icc 0 1) := by fun_prop
  have mem : (0 : ℝ) ∈ Set.Icc ((fun d : ℝ => c * d * d - k * (1 - d)) 0) ((fun d : ℝ => c * d * d - k * (1 - d)) 1) := by
    constructor <;> simp <;> linarith
  obtain ⟨d, hd, hz⟩ := intermediate_value_Icc (zero_le_one' ℝ) cont mem
  simp only at hz
  rw [Set.ncard_eq_one]
  refine ⟨d, Set.eq_singleton_iff_unique_mem.2 ⟨⟨hd, by linarith⟩, ?_⟩⟩
  rintro e ⟨he, hz'⟩
  have p : (e - d) * (c * (e + d) + k) = 0 := by linear_combination hz' - hz
  rcases mul_eq_zero.1 p with h | h
  · linarith
  · have : 0 ≤ c * (e + d) := mul_nonneg hc0.le (add_nonneg he.1 hd.1)
    linarith

theorem KeplerEquation.claim1 : KeplerEquation.Claim1 := by
  intro m hm e he
  show {x : ℝ | x ∈ Set.Icc (0 : ℝ) 6.283185307179586 ∧ x - e * Real.sin x = m}.ncard = 1
  have he1 : e < 1 := by have := he.2; norm_num at this; linarith
  have cont : ContinuousOn (fun x : ℝ => x - e * Real.sin x) (Set.Icc 0 6.283185307179586) := by fun_prop
  -- The end of the range is just below 2π, where the sine is not positive.
  have low : Real.sin 6.283185307179586 ≤ 0 := by
    have p1 := Real.pi_gt_d20
    have p2 := Real.pi_lt_d20
    rw [← Real.sin_sub_two_pi]
    apply Real.sin_nonpos_of_nonpos_of_neg_pi_le <;> norm_num at p1 p2 ⊢ <;> linarith
  have mem : m ∈ Set.Icc ((fun x : ℝ => x - e * Real.sin x) 0) ((fun x : ℝ => x - e * Real.sin x) 6.283185307179586) := by
    constructor
    · simpa using hm.1
    · have := mul_nonneg he.1 (neg_nonneg.2 low)
      have := hm.2
      simp only
      linarith
  obtain ⟨x, hx, hz⟩ := intermediate_value_Icc (by norm_num) cont mem
  simp only at hz
  rw [Set.ncard_eq_one]
  refine ⟨x, Set.eq_singleton_iff_unique_mem.2 ⟨⟨hx, hz⟩, ?_⟩⟩
  rintro y ⟨_, hy⟩
  have d : y - x = e * (Real.sin y - Real.sin x) := by linear_combination hy - hz
  have a : |y - x| ≤ e * |y - x| := by
    calc |y - x| = e * |Real.sin y - Real.sin x| := by rw [d, abs_mul, abs_of_nonneg he.1]
      _ ≤ e * |y - x| := mul_le_mul_of_nonneg_left (Iv.sin_near y x) he.1
  have z : |y - x| = 0 := le_antisymm (by nlinarith [abs_nonneg (y - x)]) (abs_nonneg _)
  linarith [abs_eq_zero.1 z]

-- Below half a turn the anomaly is below π, where the sine is not negative, so it is the mean anomaly and more.
theorem KeplerEquation.claim2 : KeplerEquation.Claim2 := by
  intro m hm e he
  unfold KeplerEquation.Rule2
  intro x hx heq hhalf
  have p1 := Real.pi_gt_d20
  have hx1 : x ≤ Real.pi := by
    by_contra h
    push_neg at h
    have s : Real.sin x ≤ 0 := by
      rw [← Real.sin_sub_two_pi]
      apply Real.sin_nonpos_of_nonpos_of_neg_pi_le
      · have := hx.2; norm_num at this p1 ⊢; linarith
      · linarith
    have := mul_nonneg he.1 (neg_nonneg.2 s)
    norm_num at hhalf p1
    linarith
  have s : 0 ≤ Real.sin x := Real.sin_nonneg_of_nonneg_of_le_pi hx.1 hx1
  have := mul_nonneg he.1 s
  linarith

end Aporia
