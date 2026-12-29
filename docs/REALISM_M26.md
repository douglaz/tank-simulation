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
  A tank that is fed by day can reach its low some hours earlier [since M36](REALISM_M36.md#what-still-looks-wrong).
  Only in the acid Bee Tank, where it hardly moves by night, does the low come by day. There is no dip at midnight.
  In a nano tank stocked on day 60 no hour of the night moves pH by more than 0.03; it was 0.25.
- **pH by day tops out near 8.7** in planted tanks with buffered water. A nano tank without shrimp no longer sits at 9.0,
  the most the model allows. It did so for 339 hours of its first year.
- **The day swings less.** The widest swing of the stocked nano tank goes from 1.84 to 1.17 pH.
- **More oxygen at the worst hour,** by up to 0.9 mg/L in tanks with shrimp.
- **Less algae** where the water used to pass pH 8.75: a quarter to a third less growth over a year in Medium Planted and the
  Warm Room. Glass without shrimp takes about a month longer to become a quarter green.
- **Plants change less than algae:** between 3% less and 6% more over a year, and 14% more in the Warm Room with care.
  Colonies after a year are 8% smaller in Medium Planted and 15% smaller in the Warm Room,
  since they graze on those algae.

## Breathing

Shrimp and microfauna still eat once a day, at midnight. What they cannot assimilate becomes detritus at once. The
rest now waits in a pool, `digesting`, which every budget counts, and each hour digests an equal part of it: 1/24 in the first
hour, then 1/23 of what is left, and so on. CO₂, ammonium and oxygen use follow that hour by hour, and so do the
reserves from which shrimp grow. An hour still uses no more oxygen than there is. Food given by hand has [its own time](REALISM_M36.md).

**An even spread is a choice.** Dwarf shrimp may well breathe more at one time of day than at another. No measured rhythm for
*Caridina* or *Neocaridina* was used, so none is claimed.

Shrimp that die or are taken out carry their share of the meal with them, by the weight of their stage in feeding. Shrimp
that are added bring none and eat at the next midnight. The meal is one pool for the whole colony, so until then they share in
what the others have left to digest, a small simplification. If nobody is left, the rest becomes fine detritus.
[Mass flow](MASS_FLOW.md#6-consumers-partition-ingested-food) has the terms.

## Carbon

Plants and attached algae use bicarbonate less and less from pH 8.30 on, and not at all from 8.75. The model judged that
by the pH at the start of an hour. One hour of strong light could then take the water far past 8.75. The start and the end of the taper are those
of [M9](REALISM_M9.md) and did not change.

Now the producers of an hour together take at most the carbon whose loss brings the water to 8.75. This has a
[closed form](carbonate_state_contract.md#where-uptake-ends), since at a given pH each milliequivalent of alkalinity holds a fixed amount of
carbon. The nitrogen taken along counts too, as nitrate raises alkalinity and ammonium lowers it.

Other terms may still move pH past that point, by a little: gas exchange, the bacteria, and the [basic photosynthesis](MASS_FLOW.md#7-plant-uptake-gas-exchange-and-oxygen)
that plants and algae do in the light whether they grow or not. All starting tanks stay below 8.75 as they come. In 240 days in each of four source waters,
also with 14 hours of full light and no air pump, the highest was 8.76, in the hard one.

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
Within an hour the carbon that they can reach runs down and slows both, plants first, and the model sees that only at
the next hour. Following it would take many times the work or an implicit solution. A solution of that kind was tried. It came close to the
reference, but stems then fell below the mass they start with, which [M16](REALISM_M16.md) rules out. [M28](REALISM_M28.md) found two
wrong terms behind that and follows the hour.

## Order

This section holds until [M28](REALISM_M28.md#the-hour), where all share the hour as it goes. Plants still ran first in M26. Each producer now first says what it would take if it were alone, and the
carbon up to the end is shared in that proportion. So it matters little who runs first. When the end is reached and nitrogen and phosphorus last, plants and algae take
the same amounts in either order, to within a thousandth. **Drifting algae are the exception.** They use only free CO₂, and
plants, which run first, can use up all of it within an hour. That was so before.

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
the gap between the two species, and mending it would move every figure of the shrimp. [M27](REALISM_M27.md) mended it.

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

## Saves

Save files have schema 25, since the meal that is being digested is part of the state. Files of schema 19 to 24 load and start with
nothing to digest: their tank had breathed the whole day at the last midnight, so none is skipped or repeated. The clock says how
much of a meal is left to do, and a tank saved in the middle of a day goes on as if it had never been saved.

## Measures

A year of each starting tank before and after M26, 16 seeds. Unless stated otherwise each day brings 0.02 g of food and each week
25% new water. The lowest, highest and widest are over all seeds, the rest are means. The nano tank starts without shrimp; "stocked" adds
ten on day 60.

| Tank | Lowest pH | Highest pH | Hours above 8.5 | Hours at 9.0 | Mean daily swing | Widest | Widest step at night | Lowest O₂, mg/L |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Medium Planted | 7.27 | 8.80 → 8.73 | 3748 → 3560 | 0 | 0.80 → 0.74 | 0.88 → 0.81 | 0.215 → 0.082 | 7.80 → 8.16 |
| Bee Tank | 5.96 → 5.98 | 6.61 | 0 | 0 | 0.22 → 0.18 | 0.27 → 0.22 | 0.086 → 0.014 | 8.52 → 8.72 |
| Sulawesi Tank | 8.03 | 8.78 → 8.72 | 2226 → 2030 | 0 | 0.48 → 0.40 | 0.62 → 0.47 | 0.155 → 0.025 | 7.42 → 7.82 |
| Nano Cycle | 6.98 | 9.00 → 8.64 | 1231 → 1028 | 339 → 0 | 1.56 → 1.12 | 1.71 → 1.17 | 0.017 → 0.013 | 8.28 → 8.30 |
| Warm Room | 7.48 | 8.82 → 8.70 | 2804 → 2616 | 0 | 0.84 → 0.58 | 0.94 → 0.64 | 0.259 → 0.029 | 6.95 → 7.63 |
| Nano Cycle, stocked on day 60 | 6.94 → 6.98 | 9.00 → 8.64 | 690 → 491 | 83 → 0 | 1.41 → 1.04 | 1.84 → 1.17 | 0.251 → 0.022 | 7.23 → 8.10 |
| Medium Planted, no shrimp | 7.27 | 8.84 → 8.73 | 3767 → 3575 | 0 | 0.84 → 0.75 | 0.91 → 0.79 | 0.096 → 0.081 | 8.19 → 8.21 |
| Sulawesi Tank, no shrimp | 8.03 | 8.78 → 8.72 | 2307 → 2074 | 0 | 0.46 → 0.43 | 0.53 → 0.47 | 0.030 → 0.025 | 7.83 → 7.84 |
| Warm Room, no shrimp | 7.48 | 8.82 → 8.71 | 2851 → 2830 | 0 | 0.69 → 0.59 | 0.74 → 0.61 | 0.035 → 0.029 | 7.63 → 7.66 |
| Medium Planted, left alone | 7.27 | 8.79 → 8.73 | 4135 → 3817 | 0 | 0.68 → 0.63 | 0.71 → 0.68 | 0.175 → 0.073 | 7.99 → 8.25 |
| Bee Tank, left alone | 6.03 → 6.07 | 6.42 → 6.40 | 0 | 0 | 0.28 → 0.22 | 0.33 → 0.25 | 0.112 → 0.016 | 8.43 → 8.72 |
| Sulawesi Tank, left alone | 8.03 | 8.54 | 1934 → 1758 | 0 | 0.10 → 0.09 | 0.10 | 0.024 → 0.005 | 7.82 → 7.89 |
| Nano Cycle, left alone | 6.98 | 8.82 → 8.67 | 1564 → 1519 | 0 | 0.81 → 0.70 | 0.85 → 0.71 | 0.034 → 0.021 | 8.44 → 8.45 |
| Warm Room, left alone | 7.48 | 8.74 → 8.71 | 2506 → 2329 | 0 | 0.43 → 0.36 | 0.51 → 0.44 | 0.129 → 0.032 | 7.43 → 7.70 |

pH by the hour of the clock. The lamp comes on between 07:00 and 09:00.

| Tank | Day | 00:00 | 03:00 | 06:00 | 09:00 | 12:00 | 15:00 | 18:00 | 21:00 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Medium Planted | 30 | 8.13 → 8.19 | 8.09 → 8.11 | 8.06 → 8.07 | 8.53 | 8.77 → 8.73 | 8.77 → 8.73 | 8.69 → 8.64 | 8.43 → 8.37 |
| Medium Planted | 100 | 8.06 → 8.15 | 8.03 → 8.07 | 8.02 → 8.03 | 8.40 | 8.77 → 8.73 | 8.77 → 8.73 | 8.68 → 8.63 | 8.39 → 8.33 |
| Medium Planted | 200 | 7.99 → 8.11 | 7.98 → 8.03 | 7.97 → 7.99 | 8.34 | 8.77 → 8.73 | 8.78 → 8.73 | 8.68 → 8.62 | 8.36 → 8.29 |
| Bee Tank | 30 | 6.01 → 6.08 | 6.12 → 6.10 | 6.11 → 6.10 | 6.23 → 6.22 | 6.19 | 6.16 | 6.05 | 6.05 |
| Bee Tank | 100 | 6.04 → 6.12 | 6.16 → 6.14 | 6.15 → 6.14 | 6.25 → 6.24 | 6.21 | 6.19 | 6.09 | 6.10 |
| Bee Tank | 200 | 6.04 → 6.13 | 6.16 → 6.14 | 6.15 → 6.14 | 6.25 | 6.21 | 6.19 | 6.09 | 6.10 |
| Sulawesi Tank | 30 | 8.32 → 8.35 | 8.33 → 8.34 | 8.33 → 8.34 | 8.33 | 8.48 → 8.47 | 8.56 → 8.55 | 8.44 → 8.43 | 8.38 → 8.37 |
| Sulawesi Tank | 100 | 8.23 → 8.31 | 8.27 → 8.29 | 8.28 → 8.29 | 8.29 → 8.28 | 8.56 → 8.55 | 8.74 → 8.72 | 8.52 → 8.50 | 8.38 → 8.36 |
| Sulawesi Tank | 200 | 8.16 → 8.28 | 8.24 → 8.27 | 8.26 | 8.26 | 8.58 → 8.56 | 8.77 → 8.71 | 8.52 → 8.47 | 8.36 → 8.32 |
| Nano Cycle, stocked on day 60 | 30 | 7.65 | 7.66 → 7.65 | 7.65 → 7.64 | 7.64 → 7.63 | 8.40 → 8.37 | 8.86 → 8.63 | 7.86 → 7.79 | 7.68 → 7.67 |
| Nano Cycle, stocked on day 60 | 100 | 7.20 → 7.40 | 7.35 → 7.42 | 7.39 → 7.41 | 7.40 → 7.39 | 8.15 → 8.02 | 8.85 → 8.51 | 7.56 → 7.51 | 7.43 → 7.42 |
| Nano Cycle, stocked on day 60 | 200 | 7.22 → 7.34 | 7.36 → 7.40 | 7.38 → 7.37 | 7.37 → 7.35 | 7.95 → 7.86 | 8.39 → 8.20 | 7.48 → 7.44 | 7.39 → 7.36 |
| Warm Room | 30 | 8.12 → 8.19 | 8.17 → 8.18 | 8.18 | 8.33 → 8.32 | 8.64 → 8.62 | 8.75 → 8.70 | 8.51 → 8.45 | 8.26 → 8.24 |
| Warm Room | 100 | 7.93 → 8.14 | 8.10 → 8.13 | 8.12 → 8.13 | 8.33 → 8.32 | 8.77 → 8.70 | 8.79 → 8.70 | 8.49 → 8.39 | 8.20 → 8.17 |
| Warm Room | 200 | 7.89 → 8.12 | 8.08 → 8.11 | 8.10 → 8.11 | 8.32 → 8.31 | 8.77 → 8.69 | 8.79 → 8.69 | 8.46 → 8.37 | 8.17 → 8.15 |

Carbon taken up in a year:

| Tank | Plants, mg C | Algae, mg C |
|---|---:|---:|
| Medium Planted | 17782 → 18674 (+5%) | 4078 → 3111 (−24%) |
| Bee Tank | 5140 → 5243 (+2%) | 1253 → 1228 (−2%) |
| Sulawesi Tank | 1720 → 1821 (+6%) | 5673 → 5538 (−2%) |
| Nano Cycle | 2971 → 2895 (−3%) | 2462 → 2029 (−18%) |
| Warm Room | 6924 → 7917 (+14%) | 4608 → 3230 (−30%) |
| Nano Cycle, stocked on day 60 | 3394 → 3387 (−0%) | 1398 → 1262 (−10%) |
| Medium Planted, no shrimp | 16170 → 17057 (+5%) | 7549 → 5148 (−32%) |
| Sulawesi Tank, no shrimp | 1701 → 1745 (+3%) | 6581 → 6135 (−7%) |
| Warm Room, no shrimp | 6692 → 6909 (+3%) | 5837 → 4453 (−24%) |
| Medium Planted, left alone | 13730 → 14587 (+6%) | 3686 → 2677 (−27%) |
| Bee Tank, left alone | 2155 → 2204 (+2%) | 6468 → 6404 (−1%) |
| Sulawesi Tank, left alone | 247 → 246 (−0%) | 1453 → 1448 (−0%) |
| Nano Cycle, left alone | 1283 → 1338 (+4%) | 1677 → 1400 (−17%) |
| Warm Room, left alone | 1914 → 1918 (+0%) | 4143 → 4132 (−0%) |

Shrimp alive at a day, and all that hatched and died until then:

| Tank | Alive 90 | 180 | 365 | Hatched 90 | 180 | 365 | Dead 90 | 180 | 365 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Medium Planted | 209 → 212 | 328 → 316 | 384 → 352 | 217 → 220 | 408 → 417 | 734 → 712 | 18 | 90 → 112 | 360 → 371 |
| Bee Tank | 133 | 167 | 134 → 138 | 142 | 288 | 411 → 422 | 19 | 131 | 287 → 293 |
| Sulawesi Tank | 73 | 179 → 178 | 488 → 507 | 70 | 199 → 197 | 790 → 778 | 7 | 30 | 312 → 281 |
| Warm Room | 26 | 63 → 58 | 123 → 104 | 25 | 72 → 67 | 167 → 144 | 4 | 14 | 49 → 45 |
| Nano Cycle, stocked on day 60 | 33 | 90 | 36 → 32 | 25 | 134 | 198 → 191 | 2 | 55 | 173 → 168 |
| Medium Planted, left alone | 194 → 193 | 268 → 257 | 244 → 241 | 203 | 403 → 397 | 628 → 583 | 19 → 20 | 145 → 150 | 394 → 352 |
| Bee Tank, left alone | 123 → 121 | 191 → 188 | 213 → 220 | 148 | 290 → 284 | 441 → 446 | 36 → 37 | 109 → 105 | 238 → 236 |
| Sulawesi Tank, left alone | 76 | 137 | 105 | 74 | 157 | 242 → 241 | 7 | 30 | 147 → 146 |
| Warm Room, left alone | 26 | 58 | 54 | 25 | 67 | 94 | 4 | 14 | 44 |

Dissolved nutrients in mg N/L and mg P/L:

| Tank | Day | TAN | Nitrite | Nitrate | Phosphate |
|---|---:|---:|---:|---:|---:|
| Medium Planted | 90 | 0.038 → 0.026 | 0.053 → 0.052 | 6.3 → 6.4 | 0.28 → 0.29 |
| Medium Planted | 180 | 0.047 → 0.030 | 0.054 → 0.052 | 6.2 | 0.25 → 0.26 |
| Medium Planted | 365 | 0.045 → 0.030 | 0.043 → 0.046 | 6.2 | 0.24 |
| Bee Tank | 90 | 0.039 → 0.032 | 0.084 → 0.085 | 3.3 | 0.41 |
| Bee Tank | 180 | 0.040 → 0.034 | 0.073 → 0.075 | 2.6 | 0.39 |
| Bee Tank | 365 | 0.039 → 0.033 | 0.060 → 0.062 | 2.1 → 2.2 | 0.25 |
| Sulawesi Tank | 90 | 0.042 → 0.031 | 0.068 → 0.069 | 1.8 | 0.18 |
| Sulawesi Tank | 180 | 0.051 → 0.029 | 0.053 → 0.056 | 2.2 → 2.3 | 0.24 → 0.25 |
| Sulawesi Tank | 365 | 0.032 → 0.023 | 0.039 → 0.042 | 1.7 | 0.18 |
| Nano Cycle | 90 | 0.031 → 0.030 | 0.077 → 0.074 | 7.1 → 7.3 | 0.70 → 0.73 |
| Nano Cycle | 180 | 0.023 → 0.022 | 0.059 → 0.058 | 7.8 | 0.80 |
| Nano Cycle | 365 | 0.021 → 0.020 | 0.054 → 0.053 | 6.7 | 0.70 |
| Warm Room | 90 | 0.053 → 0.031 | 0.064 | 7.4 → 7.5 | 0.33 → 0.35 |
| Warm Room | 180 | 0.058 → 0.028 | 0.049 → 0.053 | 8.0 → 7.9 | 0.42 → 0.41 |
| Warm Room | 365 | 0.047 → 0.026 | 0.043 → 0.047 | 7.5 | 0.37 |
| Nano Cycle, stocked on day 60 | 90 | 0.080 → 0.036 | 0.083 → 0.090 | 8.2 → 8.3 | 0.83 |
| Nano Cycle, stocked on day 60 | 180 | 0.046 → 0.023 | 0.050 → 0.057 | 8.1 | 0.83 → 0.82 |
| Nano Cycle, stocked on day 60 | 365 | 0.048 → 0.023 | 0.054 → 0.057 | 6.5 → 6.6 | 0.67 → 0.68 |

TAN reads lower, by up to a half, because these days end at midnight, when a whole day's ammonium used to enter at once.

## Figures that moved elsewhere

No rating of the [calibration](validation_scenarios.md) changed, out of 67. 41 of its values moved.

| Figure | Before | Now | Why | Against its source |
|---|---:|---:|---|---|
| Day and night swing of pH, VS03 | 1.38 | 1.30 | Uptake stops at pH 8.75 | Within 0.2–2.0, nearer the middle |
| TAN after 2 weeks in a crowded tank, VS08 | 9.24 | 9.42 | Ammonium comes through the day | Within 3–60, a little nearer the middle |
| Survivors after 2 weeks in the same tank, mean of 41 seeds | 2.20 | 2.12 | More ammonia there | Within 0–15 on every seed |
| Clearance of nitrite in the [cycling study](experiments/biofilter-cycling.md) | day 40.8–48.9 | day 40.8–48.9 | | The same to within an hour |
| pH range of Medium Planted in the [proxy study](experiments/realism-proxies.md) | 1.64 | 1.60 | Uptake stops at pH 8.75 | None named |
| Final pH, three days with strong air and soft water, in the [CO₂ study](experiments/co2-exchange.md) | 6.49 | 6.90 | The study ends at midnight, when shrimp used to breathe out | None named |
| Nitrate on active soil in hard water, in the [soil study](experiments/aquasoil-leaching.md) | 11.2 | 11.9 | Fewer algae take it up | None named |
| Algae on glass without shrimp, day 90 | 1.8 g/m² | 1.4 g/m² | Uptake stops at pH 8.75 | Further from its source, see [order](#order) |

Scores of the [comparison with measured aquaria](EMPIRICAL_DATA.md) move by at most 0.00005.

Routine care now holds the whole day's swing of pH to 1.2. The wider allowance of 1.5, taken from ponds, is gone.
