module

public import Mathlib.Analysis.Real.Sqrt
public import Mathlib.Tactic.FieldSimp
public import Mathlib.Tactic.Linarith
public import Mathlib.Tactic.Ring

@[expose] public noncomputable section
namespace TankSim

def largerRoot (a b c d : ℝ) : ℝ :=
  if b > 0 ∧ |d - b| ≤ b * Real.sqrt (1 / 2^52) then
    -2 * c / (d + b)
  else (d - b) / (2 * a)

theorem quadratic (a b c : ℝ) (ha : 0 < a) (hc : c < 0) :
    let Δ := b^2 - 4*a*c
    let d := Real.sqrt Δ
    let h := largerRoot a b c d
    0 < Δ ∧ (-b - d) / (2*a) < 0 ∧
    -2*c / (d+b) = (d-b) / (2*a) ∧ h = (d-b) / (2*a) ∧
    0 < h ∧ a*h^2 + b*h + c = 0 ∧
    ∃! x : ℝ, 0 < x ∧ a*x^2 + b*x + c = 0 := by
  intro Δ d h
  have gap : b^2 < Δ := by
    unfold Δ
    nlinarith [mul_neg_of_pos_of_neg ha hc]
  have pos := lt_of_le_of_lt (sq_nonneg b) gap
  have ds : d^2 = Δ := Real.sq_sqrt pos.le
  have dn : 0 ≤ d := Real.sqrt_nonneg _
  have plus : 0 < d+b := by nlinarith
  have minus : 0 < d-b := by nlinarith
  have rat : -2*c / (d+b) = (d-b) / (2*a) := by
    apply (div_eq_div_iff (ne_of_gt plus) (by positivity)).mpr
    unfold Δ at ds
    nlinarith
  have eq : h = (d-b) / (2*a) := by
    unfold h largerRoot
    split
    · exact rat
    · rfl
  have hp : 0 < h := eq.symm ▸ div_pos minus (by positivity)
  have root : a*h^2 + b*h + c = 0 := by
    rw [eq]
    field_simp
    unfold Δ at ds
    nlinarith
  refine ⟨pos, div_neg_of_neg_of_pos (by linarith) (by positivity), rat, eq, hp, root,
    h, ⟨hp, root⟩, ?_⟩
  rintro x ⟨xp, xr⟩
  have factor : (x-h) * (a*x*h-c) = 0 := by
    calc
      _ = h * (a*x^2 + b*x + c) - x * (a*h^2 + b*h + c) := by ring
      _ = 0 := by rw [xr, root]; ring
  exact sub_eq_zero.mp ((mul_eq_zero.mp factor).resolve_right
    (ne_of_gt (sub_pos.mpr (lt_trans hc (by positivity)))))

theorem carbonate (dic alk k₁ k₂ : ℝ) (ha : 0 < alk) (hr : alk < 2*dic)
    (hk : 0 < k₁) (hl : 0 < k₂) :
    let a := alk
    let b := k₁ * (alk - dic)
    let c := k₁ * k₂ * (alk - 2*dic)
    let d := Real.sqrt (b^2 - 4*a*c)
    let h := largerRoot a b c d
    h = (d-b) / (2*a) ∧ 0 < h ∧ a*h^2 + b*h + c = 0 ∧
      ∃! x : ℝ, 0 < x ∧ a*x^2 + b*x + c = 0 := by
  exact (quadratic alk (k₁ * (alk - dic)) _ ha
    (mul_neg_of_pos_of_neg (mul_pos hk hl) (sub_neg.mpr hr))).2.2.2

end TankSim
