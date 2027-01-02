/-
Equations with one solution: it exists because a continuous function takes every value in between, and there is no second one
because the function rises. Where there are two, both are written down and no third is possible. The statements are those of
the catalogue.
-/
import Laws.EuclidDiameter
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

theorem EuclidDiameter.claim1 : EuclidDiameter.Claim1 := by
  intro r hr t ht
  have hr1 : (1 : ℝ) ≤ r := hr.1
  have hr2 : r ≤ 2 := hr.2
  have hpos : (0 : ℝ) < 1 + t ^ 2 := by positivity
  obtain ⟨s, hs, hss⟩ : ∃ s : ℝ, 0 < s ∧ s ^ 2 = 1 + t ^ 2 :=
    ⟨Real.sqrt (1 + t ^ 2), Real.sqrt_pos.mpr hpos, Real.sq_sqrt hpos.le⟩
  obtain ⟨c, hc, hcs⟩ : ∃ c : ℝ, 0 < c ∧ c ^ 2 * (1 + t ^ 2) = r ^ 2 := by
    refine ⟨r / s, div_pos (by linarith) hs, ?_⟩
    have hs0 : s ≠ 0 := hs.ne'
    rw [← hss]
    field_simp
  have hc2 : c ^ 2 ≤ r ^ 2 := by nlinarith [sq_nonneg (t * c)]
  have htc2 : (t * c) ^ 2 ≤ r ^ 2 := by nlinarith [sq_nonneg c]
  have hr4 : r ^ 2 ≤ 4 := by nlinarith
  have hcb : c ≤ 3 := by nlinarith
  have htlo : -3 ≤ t * c := by nlinarith
  have hthi : t * c ≤ 3 := by nlinarith
  have hset : {point : ℝ × ℝ | let x : ℝ := point.1; let y : ℝ := point.2;
      x ∈ Set.Icc (-3 : ℝ) 3 ∧ y ∈ Set.Icc (-3 : ℝ) 3 ∧ x ^ 2 + y ^ 2 = r ^ 2 ∧ y = t * x}
      = {(c, t * c), (-c, -(t * c))} := by
    ext ⟨x, y⟩
    simp only [Set.mem_setOf_eq, Set.mem_insert_iff, Set.mem_singleton_iff, Prod.mk.injEq, Set.mem_Icc]
    constructor
    · rintro ⟨_, _, hcircle, hline⟩
      rw [hline] at hcircle
      have h : (x ^ 2 - c ^ 2) * (1 + t ^ 2) = 0 := by linear_combination hcircle - hcs
      have h' : x ^ 2 - c ^ 2 = 0 := (mul_eq_zero.mp h).resolve_right hpos.ne'
      have hx : (x - c) * (x + c) = 0 := by linear_combination h'
      rcases mul_eq_zero.mp hx with h1 | h1
      · have hxc : x = c := by linarith
        exact Or.inl ⟨hxc, by rw [hline, hxc]⟩
      · have hxc : x = -c := by linarith
        exact Or.inr ⟨hxc, by rw [hline, hxc]; ring⟩
    · rintro (⟨hx, hy⟩ | ⟨hx, hy⟩)
      · rw [hx, hy]
        exact ⟨⟨by linarith, hcb⟩, ⟨htlo, hthi⟩, by linear_combination hcs, rfl⟩
      · rw [hx, hy]
        exact ⟨⟨by linarith, by linarith⟩, ⟨by linarith, by linarith⟩, by linear_combination hcs, by ring⟩
  unfold EuclidDiameter.Rule1
  rw [hset]
  refine Set.ncard_pair ?_
  intro h
  have h1 : c = -c := congrArg Prod.fst h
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
