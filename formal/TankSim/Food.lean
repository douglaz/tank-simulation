module

public import Mathlib.Analysis.Real.Sqrt
public import Mathlib.Tactic.Ring

@[expose] public noncomputable section
namespace TankSim

def support (oxygen demand : ℝ) :=
  if 0 < demand then min (max oxygen 0) demand / demand else 1

structure Routing where
  fine : ℝ
  retained : ℝ
  excreted : ℝ
  respired : ℝ
  phosphate : ℝ

-- Applied once per element. Both nitrogen releases enter TAN.
def routeFood (mass assimilation growth excretion respiration fraction : ℝ)
    (isP : Bool) : Routing :=
  let available := mass * assimilation
  let used := available * fraction
  let kept := used * growth
  let fine := mass * (1-assimilation) + available * (1-fraction)
  if isP then ⟨fine, kept, 0, 0, used-kept⟩
  else ⟨fine, kept, used * excretion, used * respiration, 0⟩

-- P uses the retained remainder. Only N and C depend on the share sum.
theorem food_error (mass carbon assimilation growth excretion respiration o₂ rate : ℝ)
    (isP : Bool) :
    let f := support o₂ (carbon * assimilation * respiration * rate)
    let r := routeFood mass assimilation growth excretion respiration f isP
    r.fine + r.retained + r.excreted + r.respired + r.phosphate - mass =
      if isP then 0 else mass * assimilation * f * (growth + excretion + respiration - 1) := by
  intro f r
  cases isP <;> simp [r, routeFood] <;> ring

theorem food_error_bound (mass carbon assimilation growth excretion respiration o₂ rate : ℝ)
    (isP : Bool) :
    let f := support o₂ (carbon * assimilation * respiration * rate)
    let r := routeFood mass assimilation growth excretion respiration f isP
    |r.fine + r.retained + r.excreted + r.respired + r.phosphate - mass| ≤
      |mass * assimilation * f| * |growth + excretion + respiration - 1| := by
  intro f r
  rw [food_error mass carbon assimilation growth excretion respiration o₂ rate isP]
  split
  · rw [abs_zero]
    exact mul_nonneg (abs_nonneg _) (abs_nonneg _)
  · exact (abs_mul _ _).le

theorem food_conserves (mass carbon assimilation growth excretion respiration o₂ rate : ℝ)
    (partition : growth + excretion + respiration = 1) (isP : Bool) :
    let f := support o₂ (carbon * assimilation * respiration * rate)
    let r := routeFood mass assimilation growth excretion respiration f isP
    r.fine + r.retained + r.excreted + r.respired + r.phosphate = mass := by
  intro f r
  apply sub_eq_zero.mp
  rw [food_error mass carbon assimilation growth excretion respiration o₂ rate isP]
  simp [partition]

end TankSim
