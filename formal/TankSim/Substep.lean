module

public import TankSim.Nitrifier

@[expose] public noncomputable section
namespace TankSim

structure Mass where
  n : ℝ
  c : ℝ
  p : ℝ

def Mass.ok (m : Mass) := 0 ≤ m.n ∧ 0 ≤ m.c ∧ 0 ≤ m.p

def transfer (src dst : Mass) (f : ℝ) : Mass × Mass :=
  (⟨src.n-src.n*f, src.c-src.c*f, src.p-src.p*f⟩,
   ⟨dst.n+src.n*f, dst.c+src.c*f, dst.p+src.p*f⟩)

theorem transfer_ok (a b : Mass) (f : ℝ) (ha : a.ok) (hb : b.ok)
    (hf : 0 ≤ f ∧ f ≤ 1) : (transfer a b f).1.ok ∧ (transfer a b f).2.ok := by
  obtain ⟨an,ac,ap⟩ := ha
  obtain ⟨bn,bc,bp⟩ := hb
  obtain ⟨lo,hi⟩ := hf
  exact ⟨⟨sub_nonneg.mpr (mul_le_of_le_one_right an hi),
           sub_nonneg.mpr (mul_le_of_le_one_right ac hi),
           sub_nonneg.mpr (mul_le_of_le_one_right ap hi)⟩,
         ⟨add_nonneg bn (mul_nonneg an lo), add_nonneg bc (mul_nonneg ac lo),
           add_nonneg bp (mul_nonneg ap lo)⟩⟩

structure Pools where
  feed : Mass
  fine : Mass
  water : Mass -- DON, DOC, phosphate
  tan : ℝ
  nitrite : ℝ
  nitrate : ℝ
  dic : ℝ
  gas : ℝ
  decomp : ℝ
  aob : ℝ
  com : ℝ
  nob : ℝ
  oxygen : ℝ
  alk : ℝ

structure Pools.Ok (s : Pools) : Prop where
  feed : s.feed.ok
  fine : s.fine.ok
  water : s.water.ok
  tan : 0 ≤ s.tan
  nitrite : 0 ≤ s.nitrite
  nitrate : 0 ≤ s.nitrate
  dic : 0 ≤ s.dic
  gas : 0 ≤ s.gas
  decomp : 0 ≤ s.decomp
  aob : 0 ≤ s.aob
  com : 0 ≤ s.com
  nob : 0 ≤ s.nob
  oxygen : 0 ≤ s.oxygen
  alk : 0 ≤ s.alk

def total (s : Pools) : Mass :=
  let bio := s.decomp + s.aob + s.com + s.nob
  ⟨s.feed.n + s.fine.n + s.water.n + s.tan + s.nitrite + s.nitrate + s.gas + bio*nG,
   s.feed.c + s.fine.c + s.water.c + s.dic + bio*cG,
   s.feed.p + s.fine.p + s.water.p + bio*pG⟩

def particles (s : Pools) (l d : ℝ) : Pools :=
  let (feed,fine) := transfer s.feed s.fine l
  let (dust,water) := transfer fine s.water d
  { s with feed, fine := dust, water }

structure Decomposition where
  don : ℝ
  doc : ℝ
  growth : ℝ
  decay : ℝ

structure Decomposition.Valid (d : Decomposition) (s : Pools) : Prop where
  don : d.don ≤ s.water.n
  doc : d.doc ≤ s.water.c
  grow : 0 ≤ d.growth
  n : d.growth*nG ≤ d.don
  c : d.growth*cG ≤ d.doc
  p : d.growth*pG ≤ s.water.p
  decay : 0 ≤ d.decay
  stock : d.decay ≤ s.decomp + d.growth

def mineralize (s : Pools) (d : Decomposition) : Pools :=
  let released := d.don - d.growth*nG
  { s with
    water := ⟨s.water.n - d.don + d.decay*nG, s.water.c - d.doc + d.decay*cG,
              s.water.p - d.growth*pG + d.decay*pG⟩
    tan := s.tan + released
    dic := s.dic + (d.doc - d.growth*cG)
    decomp := s.decomp + d.growth - d.decay
    alk := s.alk + released / 14.007 }

theorem mineralize_ok (s : Pools) (d : Decomposition) (hs : s.Ok) (hd : d.Valid s) :
    (mineralize s d).Ok := by
  have hn := sub_nonneg.mpr hd.n
  have h := hd.decay
  refine ⟨hs.feed, hs.fine, ⟨add_nonneg (sub_nonneg.mpr hd.don) ?_,
    add_nonneg (sub_nonneg.mpr hd.doc) ?_, add_nonneg (sub_nonneg.mpr hd.p) ?_⟩,
    add_nonneg hs.tan hn, hs.nitrite, hs.nitrate, add_nonneg hs.dic (sub_nonneg.mpr hd.c),
    hs.gas, sub_nonneg.mpr hd.stock, hs.aob, hs.com, hs.nob, hs.oxygen,
    add_nonneg hs.alk (div_nonneg hn (by norm_num))⟩
  all_goals simp only [nG, cG, pG]; positivity

structure Rates where
  potential : ℝ
  yieldG : ℝ
  oxygen : ℝ
  oxidation : ℝ
  uptake : ℝ

def Rates.ok (r : Rates) := 0 ≤ r.potential ∧ 0 ≤ r.oxygen

-- Each guild reads the budgets immediately before its debit.
def guild (s : Pools) (source : ℝ) (r : Rates) :=
  nitrify r.potential source s.dic s.water.p s.oxygen s.alk
    r.yieldG r.oxygen r.oxidation r.uptake

def spend (s : Pools) (v : Step) (r : Rates) : Pools :=
  { s with
    water := { s.water with p := s.water.p - v.grow*pG }
    dic := s.dic - v.grow*cG
    oxygen := s.oxygen - v.ox*r.oxygen
    alk := s.alk - charge v r.oxidation r.uptake }

theorem spend_ok (s : Pools) (source : ℝ) (r : Rates) (hs : s.Ok) (hn : 0 ≤ source)
    (hr : r.ok) :
    let v := guild s source r
    (spend s v r).Ok ∧ 0 ≤ source - v.grow*nG - v.ox ∧ 0 ≤ v.ox ∧ 0 ≤ v.grow := by
  obtain ⟨⟨hx,hg,_,hN,hC,hP⟩,hO,hA⟩ := five_budgets _ _ _ _ _ _ r.yieldG _
    r.oxidation r.uptake hr.1 hn hs.dic hs.water.2.2 hs.oxygen hs.alk hr.2
  exact ⟨⟨hs.feed,hs.fine,⟨hs.water.1,hs.water.2.1,sub_nonneg.mpr hP⟩,hs.tan,hs.nitrite,
    hs.nitrate,sub_nonneg.mpr hC,hs.gas,hs.decomp,hs.aob,hs.com,hs.nob,
    sub_nonneg.mpr hO,sub_nonneg.mpr hA⟩,
    sub_nonneg.mpr (le_sub_iff_add_le.mpr hN),hx,hg⟩

def aobStep (s : Pools) (r : Rates) : Pools :=
  let v := guild s s.tan r
  { spend s v r with
    tan := s.tan - v.grow*nG - v.ox,
    nitrite := s.nitrite + v.ox, aob := s.aob + v.grow }

def comStep (s : Pools) (r : Rates) : Pools :=
  let v := guild s s.tan r
  { spend s v r with
    tan := s.tan - v.grow*nG - v.ox,
    nitrate := s.nitrate + v.ox, com := s.com + v.grow }

def nobStep (s : Pools) (r : Rates) : Pools :=
  let v := guild s s.nitrite r
  { spend s v r with
    nitrite := s.nitrite - v.grow*nG - v.ox,
    nitrate := s.nitrate + v.ox, nob := s.nob + v.grow,
    alk := (spend s v r).alk + v.grow*nG / 14.007 }

theorem guilds_ok (s : Pools) (a m b : Rates) (hs : s.Ok) (ha : a.ok) (hm : m.ok)
    (hb : b.ok) : (nobStep (comStep (aobStep s a) m) b).Ok := by
  let t := aobStep s a
  let u := comStep t m
  obtain ⟨s₁,n₁,x₁,g₁⟩ := spend_ok s _ a hs hs.tan ha
  have ht : t.Ok := { s₁ with
    tan := n₁, nitrite := add_nonneg hs.nitrite x₁,
    aob := add_nonneg hs.aob g₁ }
  obtain ⟨s₂,n₂,x₂,g₂⟩ := spend_ok t _ m ht ht.tan hm
  have hu : u.Ok := { s₂ with
    tan := n₂, nitrate := add_nonneg ht.nitrate x₂,
    com := add_nonneg ht.com g₂ }
  obtain ⟨s₃,n₃,x₃,g₃⟩ := spend_ok u _ b hu hu.nitrite hb
  exact { s₃ with
    nitrite := n₃, nitrate := add_nonneg hu.nitrate x₃,
    nob := add_nonneg hu.nob g₃, alk := add_nonneg s₃.alk
      (div_nonneg (mul_nonneg g₃ (by unfold nG; positivity)) (by norm_num)) }

structure Decay where
  a : ℝ
  m : ℝ
  b : ℝ

def Decay.valid (d : Decay) (s : Pools) :=
  (0 ≤ d.a ∧ d.a ≤ s.aob) ∧ (0 ≤ d.m ∧ d.m ≤ s.com) ∧ (0 ≤ d.b ∧ d.b ≤ s.nob)

def recycle (s : Pools) (d : Decay) : Pools :=
  let loss := d.a + d.m + d.b
  { s with
    aob := s.aob - d.a, com := s.com - d.m, nob := s.nob - d.b
    water := ⟨s.water.n + loss*nG, s.water.c + loss*cG, s.water.p + loss*pG⟩ }

def ratio : ℝ := 5 / 4 * 12 / 14.007

def exportN (s : Pools) (potential : ℝ) :=
  let x := min (min potential s.nitrate) (s.water.c / ratio)
  if eps < x then x else 0

def denitrify (s : Pools) (potential : ℝ) : Pools :=
  let x := exportN s potential
  { s with
    nitrate := s.nitrate - x, gas := s.gas + x
    water := { s.water with c := s.water.c - x*ratio }
    dic := s.dic + x*ratio, alk := s.alk + x / 14.007 }

theorem finish_ok (s : Pools) (d : Decay) (potential : ℝ) (hs : s.Ok) (hd : d.valid s) :
    (denitrify (recycle s d) potential).Ok := by
  let t := recycle s d
  have loss := add_nonneg (add_nonneg hd.1.1 hd.2.1.1) hd.2.2.1
  have ht : t.Ok := by
    refine { hs with
      water := ⟨add_nonneg hs.water.1 ?_, add_nonneg hs.water.2.1 ?_, add_nonneg hs.water.2.2 ?_⟩
      aob := sub_nonneg.mpr hd.1.2, com := sub_nonneg.mpr hd.2.1.2,
      nob := sub_nonneg.mpr hd.2.2.2 }
    all_goals exact mul_nonneg loss (by simp only [nG, cG, pG]; positivity)
  have hr : 0 < ratio := by unfold ratio; norm_num
  have bounds : 0 ≤ exportN t potential ∧ exportN t potential ≤ t.nitrate ∧
      exportN t potential * ratio ≤ t.water.c := by
    dsimp only [exportN]
    split
    · exact ⟨le_trans (show 0 ≤ eps by unfold eps; positivity) (le_of_lt (by assumption)),
        (min_le_left ..).trans (min_le_right ..), (le_div_iff₀ hr).mp (min_le_right ..)⟩
    · exact ⟨le_rfl, ht.nitrate, by simpa using ht.water.2.1⟩
  obtain ⟨hx,hn,hc⟩ := bounds
  exact { ht with
    water := ⟨ht.water.1, sub_nonneg.mpr hc, ht.water.2.2⟩
    nitrate := sub_nonneg.mpr hn, gas := add_nonneg ht.gas hx
    dic := add_nonneg ht.dic (mul_nonneg hx hr.le)
    alk := add_nonneg ht.alk (div_nonneg hx (by norm_num)) }

def cascade (s : Pools) (l f : ℝ) (d : Decomposition) (a m b : Rates) :=
  nobStep (comStep (aobStep (mineralize (particles s l f) d) a) m) b

def nitrogenSubstep (s : Pools) (l f : ℝ) (d : Decomposition) (a m b : Rates)
    (loss : Decay) (potential : ℝ) :=
  denitrify (recycle (cascade s l f d a m b) loss) potential

theorem nitrogen_substep (s : Pools) (l f : ℝ) (d : Decomposition) (a m b : Rates)
    (loss : Decay) (potential : ℝ) (hs : s.Ok) (hl : 0 ≤ l ∧ l ≤ 1) (hf : 0 ≤ f ∧ f ≤ 1)
    (hd : d.Valid (particles s l f)) (ha : a.ok) (hm : m.ok) (hb : b.ok)
    (hloss : loss.valid (cascade s l f d a m b)) :
    let t := nitrogenSubstep s l f d a m b loss potential
    total t = total s ∧ t.Ok := by
  obtain ⟨hfeed,hfine⟩ := transfer_ok _ _ _ hs.feed hs.fine hl
  obtain ⟨hdust,hwater⟩ := transfer_ok _ _ _ hfine hs.water hf
  have hw : (particles s l f).Ok := { hs with feed := hfeed, fine := hdust, water := hwater }
  refine ⟨?_, finish_ok _ _ _ (guilds_ok _ _ _ _ (mineralize_ok _ _ hw hd) ha hm hb) hloss⟩
  have h₁ (z : Pools) : total (particles z l f) = total z := by
    dsimp only [total, particles, transfer]
    congr 1 <;> ring
  have h₂ (z : Pools) : total (mineralize z d) = total z := by
    dsimp only [total, mineralize]
    congr 1 <;> ring
  have h₃ (z : Pools) : total (aobStep z a) = total z := by
    dsimp only [total, aobStep, spend]
    congr 1 <;> ring
  have h₄ (z : Pools) : total (comStep z m) = total z := by
    dsimp only [total, comStep, spend]
    congr 1 <;> ring
  have h₅ (z : Pools) : total (nobStep z b) = total z := by
    dsimp only [total, nobStep, spend]
    congr 1 <;> ring
  have h₆ (z : Pools) : total (recycle z loss) = total z := by
    dsimp only [total, recycle]
    congr 1 <;> ring
  have h₇ (z : Pools) : total (denitrify z potential) = total z := by
    dsimp only [total, denitrify]
    congr 1 <;> ring
  unfold nitrogenSubstep cascade
  rw [h₇, h₆, h₅, h₄, h₃, h₂, h₁]

end TankSim
