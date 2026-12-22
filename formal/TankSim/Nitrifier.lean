module

public import Mathlib.Analysis.Real.Sqrt
public import Mathlib.Tactic.Linarith
public import Mathlib.Tactic.Ring
public import Mathlib.Tactic.Positivity

@[expose] public noncomputable section
namespace TankSim

-- mg per gram of live biomass, from 0.20 organic fraction and N:C = 0.16.
def nG : ℝ := 800 / 29
def cG : ℝ := 5000 / 29
def pG : ℝ := 7.4
def eps : ℝ := 1 / 2^52

structure Step where
  ox : ℝ
  grow : ℝ

def nutrientGrowth (potential cap : ℝ) :=
  if potential ≤ eps then 0 else min potential cap

def resolve (top n c p y : ℝ) : Step :=
  let cap := min (c / cG) (p / pG)
  let g := nutrientGrowth (y * top) cap
  if top ≤ eps then ⟨0, 0⟩
  else if y ≤ eps then ⟨top, 0⟩
  else if top + g * nG ≤ n then ⟨top, g⟩
  else
    let x := min (max (max (n / (1 + y*nG)) (n - cap*nG)) (eps/y)) top
    ⟨x, min (nutrientGrowth (y*x) cap) ((n-x)/nG)⟩

def Fits (s : Step) (top n c p : ℝ) : Prop :=
  0 ≤ s.ox ∧ 0 ≤ s.grow ∧ s.ox ≤ top ∧ s.ox + s.grow*nG ≤ n ∧
  s.grow*cG ≤ c ∧ s.grow*pG ≤ p

theorem resolve_fits (top n c p y : ℝ) (ht : 0 ≤ top) (hn : top ≤ n)
    (hc : 0 ≤ c) (hp : 0 ≤ p) : Fits (resolve top n c p y) top n c p := by
  have hnG : 0 < nG := by unfold nG; positivity
  have hcG : 0 < cG := by unfold cG; positivity
  have hpG : 0 < pG := by unfold pG; norm_num
  have he : 0 < eps := by unfold eps; positivity
  let cap := min (c / cG) (p / pG)
  have hcap : 0 ≤ cap := by unfold cap; positivity
  have growth (u : ℝ) : 0 ≤ nutrientGrowth u cap ∧ nutrientGrowth u cap ≤ cap := by
    unfold nutrientGrowth
    split
    · exact ⟨le_rfl, hcap⟩
    · exact ⟨le_min (by linarith) hcap, min_le_right ..⟩
  have fits (x g : ℝ) (hx : 0 ≤ x) (hg : 0 ≤ g) (hxt : x ≤ top)
      (hxn : x + g*nG ≤ n) (hgc : g ≤ cap) : Fits ⟨x,g⟩ top n c p :=
    ⟨hx, hg, hxt, hxn, (le_div_iff₀ hcG).mp (hgc.trans (min_le_left ..)),
      (le_div_iff₀ hpG).mp (hgc.trans (min_le_right ..))⟩
  unfold resolve
  dsimp only
  split
  · exact fits 0 0 le_rfl le_rfl ht (by simpa using ht.trans hn) hcap
  split
  · exact fits top 0 ht le_rfl le_rfl (by simpa using hn) hcap
  split
  · exact fits _ _ ht (growth _).1 le_rfl (by assumption) (growth _).2
  have hy : 0 < y := by linarith
  let x := min (max (max (n / (1 + y*nG)) (n - cap*nG)) (eps/y)) top
  have hx : 0 ≤ x := le_min (le_max_of_le_right (by positivity)) ht
  have hxt : x ≤ top := min_le_right ..
  have left : 0 ≤ (n-x)/nG := div_nonneg (sub_nonneg.mpr (hxt.trans hn)) hnG.le
  refine fits x _ hx (le_min (growth _).1 left) hxt ?_
    ((min_le_left ..).trans (growth _).2)
  exact add_le_of_le_sub_left ((le_div_iff₀ hnG).mp (min_le_right ..))

-- A zero unit cost imposes no ceiling.
def limit (x stock rate : ℝ) := if 0 < rate then min x (stock/rate) else x

theorem limit_bounds (x stock rate : ℝ) (hx : 0 ≤ x) (hs : 0 ≤ stock) :
    0 ≤ limit x stock rate ∧ limit x stock rate ≤ x ∧ limit x stock rate * rate ≤ stock := by
  unfold limit
  split
  · exact ⟨by positivity, min_le_left .., (le_div_iff₀ (by assumption)).mp (min_le_right ..)⟩
  · exact ⟨hx, le_rfl, (mul_nonpos_of_nonneg_of_nonpos hx (by linarith)).trans hs⟩

def charge (s : Step) (oxidation uptake : ℝ) :=
  s.ox * oxidation + s.grow * nG * uptake

def limitCharge (s : Step) (alk oxidation uptake : ℝ) : Step :=
  let cost := charge s oxidation uptake
  if alk < cost then ⟨s.ox * (alk/cost), s.grow * (alk/cost)⟩ else s

theorem scaled_fits (s : Step) (top n c p alk r u : ℝ) (ha : 0 ≤ alk)
    (hs : Fits s top n c p) :
    Fits (limitCharge s alk r u) top n c p ∧ charge (limitCharge s alk r u) r u ≤ alk := by
  unfold limitCharge
  dsimp only
  split
  · rename_i h
    let f := alk / charge s r u
    have hf : 0 ≤ f := div_nonneg ha (ha.trans h.le)
    have hf' : f ≤ 1 := (div_le_one (ha.trans_lt h)).mpr h.le
    obtain ⟨hx,hg,hxt,hn,hc,hp⟩ := hs
    have xx := mul_le_of_le_one_right hx hf'
    have gg := mul_le_of_le_one_right hg hf'
    have nn : 0 ≤ nG := by unfold nG; positivity
    have cc : 0 ≤ cG := by unfold cG; positivity
    have pp : 0 ≤ pG := by unfold pG; norm_num
    refine ⟨⟨mul_nonneg hx hf, mul_nonneg hg hf, xx.trans hxt,
      (add_le_add xx (mul_le_mul_of_nonneg_right gg nn)).trans hn,
      (mul_le_mul_of_nonneg_right gg cc).trans hc,
      (mul_le_mul_of_nonneg_right gg pp).trans hp⟩, ?_⟩
    calc
      _ = f * charge s r u := by change s.ox*f*r + s.grow*f*nG*u = _; unfold charge; ring
      _ ≤ alk := (div_mul_cancel₀ _ (ha.trans_lt h).ne').le
  · exact ⟨hs, le_of_not_gt (by assumption)⟩

def nitrify (potential n c p oxygen alk y o r u : ℝ) : Step :=
  let top := limit (limit (min potential n) oxygen o) alk r
  limitCharge (resolve top n c p y) alk r u

theorem five_budgets (potential n c p oxygen alk y o r u : ℝ)
    (hv : 0 ≤ potential) (hn : 0 ≤ n) (hc : 0 ≤ c) (hp : 0 ≤ p)
    (ho : 0 ≤ oxygen) (ha : 0 ≤ alk) (hu : 0 ≤ o) :
    let s := nitrify potential n c p oxygen alk y o r u
    Fits s potential n c p ∧ s.ox * o ≤ oxygen ∧ charge s r u ≤ alk := by
  obtain ⟨hz,hz',hzO⟩ := limit_bounds _ _ o (le_min hv hn) ho
  obtain ⟨ht,ht',_⟩ := limit_bounds _ _ r hz ha
  have raw := resolve_fits _ _ _ _ y ht ((ht'.trans hz').trans (min_le_right ..)) hc hp
  obtain ⟨⟨hx,hg,hxt,hN,hC,hP⟩,hA⟩ := scaled_fits _ _ _ _ _ _ r u ha raw
  exact ⟨⟨hx,hg,((hxt.trans ht').trans hz').trans (min_le_left ..),hN,hC,hP⟩,
    (mul_le_mul_of_nonneg_right (hxt.trans ht') hu).trans hzO, hA⟩

end TankSim
