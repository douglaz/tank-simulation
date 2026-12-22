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

theorem food_conserves (mass carbon assimilation growth excretion respiration o₂ rate : ℝ)
    (partition : growth + excretion + respiration = 1) (isP : Bool) :
    let f := support o₂ (carbon * assimilation * respiration * rate)
    let r := routeFood mass assimilation growth excretion respiration f isP
    r.fine + r.retained + r.excreted + r.respired + r.phosphate = mass := by
  intro f r
  cases isP
  · simp only [r, routeFood, Bool.false_eq_true, ↓reduceIte]
    calc
      _ = mass + mass * assimilation * f * (growth + excretion + respiration - 1) := by ring
      _ = mass := by rw [partition]; ring
  · simp only [r, routeFood, ↓reduceIte]
    ring

end TankSim
