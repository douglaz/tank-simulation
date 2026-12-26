# Water hour by hour

Three terms worked on whole days or on the start of an hour, and pH showed it. Shrimp breathed out the CO₂ of a day in the
hour of midnight. Plants and algae took carbon by the pH at the start of an hour, and went past the point at
which they should stop. Attached algae grew by carbon that plants had already taken.

| Term | Before | Now |
|---|---|---|
| [Breathing](#breathing) of shrimp and microfauna | A day's meal is digested in the hour of midnight | An equal part of it in each of the 24 hours after |
| [Carbon](#carbon) for plants and algae | By the pH at the start of the hour, with no end within it | Together no more than brings the water to pH 8.75 |
| [Order](#order) of plants and algae | Attached algae grow by the CO₂ before plants drew on it | By the carbon that is left to them, and all share what runs short |

A rule of ours about [cardinals and bee shrimp](#cardinals-and-bee-shrimp) had no source. It is replaced.

## What a keeper sees change

- **The night is calm.** pH falls slowly from dusk to dawn and is lowest just before the lamp comes on, as in a real tank.
  There is no dip at midnight. In a nano tank stocked on day 60 no hour of the night moves pH by more than 0.03; it was 0.25.
- **pH by day tops out near 8.7** in planted tanks with buffered water. A nano tank without shrimp no longer sits at 9.0,
  the most the model allows. It did so for 339 hours of its first year.
- **The day swings less.** The widest swing of the stocked nano tank goes from 1.84 to 1.17 pH.
- **More oxygen at the worst hour,** by up to 0.9 mg/L in tanks with shrimp.
- **Less algae** where the water used to pass pH 8.75: a quarter to a third less growth over a year in Medium Planted and the
  Warm Room. Glass without shrimp takes about a month longer to become a quarter green.
- **Plants grow as before or a little more.** Colonies after a year are 8% smaller in Medium Planted and 15% smaller in the Warm Room,
  since they graze on those algae.

## Breathing

Shrimp and microfauna still eat once a day, at midnight. What they cannot assimilate becomes detritus at once. The
rest now waits in a pool, `digesting`, which every budget counts, and each hour digests an equal part of it: 1/24 in the first
hour, then 1/23 of what is left, and so on. CO₂, ammonium and oxygen use follow that hour by hour, and so do the
reserves from which shrimp grow. An hour still uses no more oxygen than there is.

**An even spread is a choice.** Dwarf shrimp may well breathe more at one time of day than at another. No measured rhythm for
*Caridina* or *Neocaridina* was used, so none is claimed.

Shrimp that die or are taken out carry their share of the meal with them, by what each would have eaten. Shrimp
that are added bring none and eat at the next midnight. If nobody is left, the rest becomes fine detritus.
[Mass flow](MASS_FLOW.md#6-consumers-partition-ingested-food) has the terms.

## Carbon

Plants and attached algae use bicarbonate less and less from pH 8.30 on, and not at all from 8.75. The model judged that
by the pH at the start of an hour. One hour of strong light could then take the water far past 8.75. The start and the end of the taper are those
of [M9](REALISM_M9.md) and did not change.

Now the producers of an hour together take at most the carbon whose loss brings the water to 8.75. This has a
[closed form](carbonate_state_contract.md#where-uptake-ends), since at a given pH each milliequivalent of alkalinity holds a fixed amount of
carbon. The nitrogen taken along counts too, as nitrate raises alkalinity and ammonium lowers it. Gas
exchange and the bacteria may still move pH past that point, by a little.

**It costs little time.** A year takes 1.6 to 3.0% more instructions than before M26, 1.1 to 1.5% of them for the breathing.

**The end holds for free CO₂ too.** That is a simplification. It leaves little out, since at pH 8.75 less than
half a percent of the carbon in the water is free CO₂.

**Growth in buffered tanks moved by more than the 2% we had aimed at.** Where a tank stayed below 8.75 before, it holds: over a year the Sulawesi Tank and the
Warm Room, left alone, grow within 0.6% of what they did. Where uptake ran past 8.75, it cannot
hold, because the growth beyond that point was the fault:

| Tank, a year | Plants, mg C | Algae, mg C |
|---|---:|---:|
| Medium Planted | 19017 → 18674 (−2%) | 4198 → 3111 (−26%) |
| Medium Planted, no shrimp | 16192 → 17057 (+5%) | 7559 → 5148 (−32%) |
| Sulawesi Tank | 1783 → 1821 (+2%) | 5701 → 5538 (−3%) |
| Warm Room | 7574 → 7917 (+5%) | 4733 → 3230 (−32%) |
| Nano Cycle, stocked on day 60 | 3495 → 3387 (−3%) | 1440 → 1262 (−12%) |

Each figure is the mean of 16 seeds, before and after this term and the order, with the breathing the same in both.

**What an hour still leaves out.** We ran the old equations in 60 steps an hour as a reference. The highest pH is then 8.75, as with the
bound. But plants take 15200 mg C a year in Medium Planted and algae 5200, against 18700 and 3100 with the bound.
Within an hour the free CO₂ runs down and slows both, plants first, and the model sees that only at
the next hour. Following it would take many times the work or an implicit solution. A solution of that kind was tried. It came close to the
reference, but stems then fell below the mass they start with, which [M16](REALISM_M16.md) rules out, so plant growth would need a new
balance first (tanksim-81gp).

## Order

Plants still run first in an hour. Each producer now first says what it would take if it were alone, and the
carbon up to the end is shared in that proportion. So it does not matter who runs first. When the end is reached, plants and algae take
the same amounts in either order, to within a thousandth.

How fast attached algae grow also follows the carbon that plants and drifting algae have left, not what
there was before them.

**Glass without shrimp greens more slowly:** 1.4 g/m² on day 90 instead of 1.8 in the tank of our test, further from the
42 to 98 days in which growth on glass slides peaked in [the study M24 cites](REALISM_M24.md#biofilm). The growth rate of M24 was not raised to make up for it.

## Cardinals and bee shrimp

Our care test asked that cardinals (*Caridina dennerli*) stay fewer than bee shrimp (*C. logemanni*), since keepers
call them the more delicate. With the water as it is now they are still level on day 180, 178 and 167, and after a year there are 507 cardinals
and 138 bee shrimp. Of all that hatched by day 180, 86% of the cardinals live and 56% of the bee shrimp.

**Food decides it.** Each term was given the value of the other species, one at a time, with 16 seeds, routine care and each species in its own tank:

| Term with the other's value | Cardinals alive, day 180 | Day 365 | Bee shrimp alive, day 180 | Day 365 |
|---|---:|---:|---:|---:|
| None | 178 (86%) | 507 | 167 (56%) | 138 |
| Food by body mass | 189 (78%) | **141** | 271 (84%) | **290** |
| Clutch of 12 or 24 | 406 (87%) | 457 | 133 (78%) | 134 |
| Rate of spawning | 206 (86%) | 510 | 163 (59%) | 142 |
| Days as an egg | 164 (85%) | 507 | 161 (53%) | 127 |
| Pace of wasting and hunger | 178 (86%) | 537 | 148 (52%) | 130 |
| Time between molts | 178 (86%) | 506 | 167 (56%) | 131 |
| Days to grow up | 178 (86%) | 507 | 167 (56%) | 138 |
| Crowding by mass | 178 (86%) | 508 | 166 (56%) | 142 |
| No limits on pH, KH, GH, calcium and magnesium | 185 (86%) | 530 | 167 (56%) | 138 |

A cardinal of 13 mg eats 0.28 of what a bee shrimp of 75 mg eats, by body mass to the power 0.72
([Glazier 2005](REALISM_M19.md#food-by-size)). The same ration feeds 3.5 times as many cardinals, and after a year there are 3.7
times as many. Young bee shrimp die of hunger from the third month on, when their colony has outgrown its food. The cardinal colony
gets there in the second half of the year.

**Days to grow up change nothing because of an older fault.** A young shrimp must store the body it gains, and even
fully fed it would take 202 days for a cardinal and 333 for a bee shrimp instead of the 55 and 45 of their profiles. So colonies are mostly
young: Medium Planted holds 336 juveniles, 11 sub-adults and 4 adults after a year. This was so before M26, it does not explain
the gap between the two species, and mending it would move every figure of the shrimp. It is left for a stage of its own (tanksim-j98n).

No fault was found in the food by body mass, and it rests on a source. Across species, too, small animals live at higher densities
in proportion to what each needs ([Damuth 1981](https://doi.org/10.1038/290699a0), for mammals). So nothing was tuned.

**No source supports "cardinals stay fewer".** We searched for survival, growth and colony size of both species and
found none that was measured. What is published is the brood:

- *C. dennerli*: 8 to 14 eggs, seven females
  ([von Rintelen and Cai 2009](https://lkcnhm.nus.edu.sg/wp-content/uploads/sites/11/app/uploads/2017/06/57rbz343-452.pdf)). The model has 12.
- Bee shrimp: no count was found. The [description](https://zenodo.org/records/5693640) of *C. logemanni* says "few eggs". Most sellers
  and breeders give [20 to 30](https://www.aquaempire.co.za/product/crystal-red-caridina/), some as few as 10 or as
  many as [50](https://www.azaqua.nl/en/shrimps/caridina-logemanni-panda). The model has 24.
- *C. cantonensis* in Hong Kong streams: broods differ by 25 to 28% between streams, larger where more algae grow
  ([Yam and Dudgeon 2005](https://doi.org/10.1111/j.1365-2427.2005.01464.x)). In the model a species has one size of clutch.

We know these figures from excerpts and have not read the papers in full. The two species' counts are of unequal worth.

The test now asks for what the counts support: **by day 90, when all young are still those of the first shrimp, fewer cardinals
hatch than bee shrimp, on every seed.** It is 72 to 84 against 120 to 168. Which colony is larger later
is an outcome of the model, not a rule.
