# Cherry shrimp breed at 28 °C as at 24, and warm water hatches their eggs sooner

Breeding of *Neocaridina* halved by 28 °C, where its best source has most females with eggs. Eggs took 21 days in any water. And since [M43](REALISM_M43.md) no egg hatched at 32 °C, also of those laid before it was warm, which in the source hatched as well as others.

## What a keeper sees change

- **Warm tanks fill.** The Warm Room, at 29 °C, has 153 shrimp on day 365 where it had 69, and at most 220 in its first year where it had 92. Three times as many hatch, 1197 in the first year where it was 394, and 1024 of them die young, 645 on nights with hunger. It is more crowded, not better off.
- **Eggs hatch after 14 nights at 28 °C** and after 12 at 32 °C, 20 at 24 °C as before, and 29 at 20 °C. So a colony at 20 °C has a fifth fewer young.
- **A slow heat wave no longer takes the broods that were laid before it.** A sudden one still does: water that warms by more than 2 °C in a day makes females drop their eggs, as before.
- **From 32 °C on the page says** that eggs laid in such water do not hatch, and of a tank saved before that none hatches in it. The log says of a lost clutch that it was laid in water too warm for any to hatch.

At 24 °C all that was measured of a year of Medium Planted is the same in 16 of 16 seeds. A saved tank keeps the rule that it was started with, as the values lie in the save.

## The rule

**Laying** is full up to 28 °C and falls from there in a straight line to nothing at 33 °C. `high_temp_repro_shoulder`, an optional value of the profile, says what is left at 28 °C: all, where it was a half. A profile without it keeps the half, and so does every *Caridina*.

**A clutch remembers the water in which it was laid** (`ripened_c`). Heat spoils it by that temperature and not by the one in which it hatches: up to 28 °C none, from 32 °C all, in between a straight line, which is a choice. Cold, oxygen, minerals, ammonia, nitrite and swings count as before.

| | 26 °C | 28 | 29 | 30 | 31 | 32 | 33 |
|---|---|---|---|---|---|---|---|
| Laying, before | 1 | 0.50 | 0.40 | 0.30 | 0.20 | 0.10 | 0 |
| Laying, now | 1 | 1 | 0.80 | 0.60 | 0.40 | 0.20 | 0 |
| Hatching, before: of eggs that hatch in it | 1 | 0.50 | 0.38 | 0.25 | 0.13 | 0 | 0 |
| Hatching, now: of eggs laid in it | 1 | 1 | 0.75 | 0.50 | 0.25 | 0 | |

The model keeps no mean of the temperature, so it takes that of the night of laying. A female that ripened her eggs in good water and lays them on the first hot night loses them, and one that ripened them in the heat and lays on the first cool night does not.

**The days to hatching** follow the water of each day. `egg_days_at_c` holds the three measured points. Between them the logarithm of the days goes straight. Below 24 °C it goes on in the same way to 18 °C, where cold slows laying no further, and holds there. Above 32 °C it holds too. `egg_duration_days` stays 21, the days at 24 °C.

| | 18 °C | 20 | 23 | 24 | 25 | 26 | 28 | 30 | 32 |
|---|---|---|---|---|---|---|---|---|---|
| Days by the curve | 35.5 | 29.7 | 22.8 | 20.8 | 19.1 | 17.5 | 14.6 | 13.5 | 12.4 |
| Measured by Tropea and others | | | | 20.84 | | | 14.62 | | 12.40 |
| By others | | about 32.5 | 29.4 | | 16 to 19 | | | about 10 | |
| Nights from laying to hatching in the model | 35 | 29 | 22 | 20 | 19 | 17 | 14 | 13 | 12 |

The night of laying counts as the first day, as before, so a clutch is up to a day early.

`types/growing.rs` still plans the food of a female for a clutch in 27.7 days. That is enough: females lay on the night of a molt, every 28 days, and lay no more often with a plan for a clutch in 21.7 days (3.57 in 100 days) than without (3.59).

## Against the sources

*Neocaridina*, sixteen seeds, clean water, all the food that they want. The marks and the curve were set before anything was measured, and no value was turned afterwards.

| Mark | Before | Now | |
|---|---|---|---|
| Nights to hatching at 24, 28, 32 °C: 20.84, 14.62, 12.40, within a day | 20, 20, 20 | 20, 14, 12 | met |
| Laid at 27 °C, then moved by 1 °C a day to 24, 28 or 32 °C: as many hatch, within 5 points | 54, 35 and 0% of 336 clutches | 55, 55 and 55% | met |
| At 32 °C from hatching on: none hatches | 0 of 481 clutches | 0 of 918 | met |
| Clutches of a female in 100 days: at 28 °C at least as many as at 24 | 2.93 and 3.35 | 3.59 and 3.35 | met |
| 33 °C: none lays | none | none | met |
| 90 days from hatching, females with eggs: most at 28 °C. Counted here on the last day, in the source [most likely once in the 90 days](REALISM_M53.md#what-the-study-counted) | 70, 57 and 23% at 24, 28 and 32 °C | 70, 55 and 25% | **missed** |

**The miss was expected.** Shrimp of the model are adult on the same night at 24 and at 28 °C, so by day 90 all have laid. Those that hatch their eggs in 14 nights carry for a smaller part of the time: in settled colonies 51% of females carry at 28 °C and 67% at 24 °C, though they lay more often. In the source 25 and 27% were seen with eggs at 24 °C in the 90 days, so there most had not matured yet. [M53](REALISM_M53.md) lets juveniles grow by the warmth of the water. No figure for the age of maturity by temperature was found, and no rule was made up for it (tanksim-w8l5).

## A year of usual care

Sixteen seeds. All shrimp on day 365, and born in the year:

| Medium Planted at | 20 °C | 24 | 26 | 28 | 30 | 31 | 32 |
|---|---|---|---|---|---|---|---|
| Before | 98 | same | 217 | 97 | 71 | 42 | 0.3 |
| Now | 99 | same | 256 | 229 | 95 | 79 | 0.4 |
| Born, before | 708 | same | 1689 | 778 | 303 | 87 | 0 |
| now | 567 | same | 1907 | 1918 | 972 | 435 | 0 |

| Warm Room, 29 °C | Before | Now | Seeds 17 to 32 before | now |
|---|---|---|---|---|
| All shrimp on day 90 | 21 | 50 | 21 | 41 |
| 180 | 58 | 87 | 48 | 84 |
| 270 | 56 | 133 | 48 | 123 |
| 365 | 69 | 153 | 72 | 146 |
| 730 | 69 | 121 | 60 | 116 |
| Most alive in the first year | 92 | 220 | 88 | 211 |
| Of them full grown on day 365 | 18.6 | 16.2 | 18.1 | 16.1 |
| Under 5 mm on day 365 | 31 | 97 | 34 | 93 |
| Born in the first year | 394 | 1197 | 347 | 1159 |
| Dead young in the first year | 307 | 1024 | 258 | 995 |
| Clutches of a female in 100 days | 2.62 | 3.64 | 2.51 | 3.57 |
| Share of its appetite that the colony gets, day 365 | 0.84 | 0.61 | 0.82 | 0.63 |

Ammonia, nitrite, nitrate and oxygen stay as they were, plants gain 0.5 g. An increase by a fifth to a half had been expected.

| Other tanks, day 365 | Before | Now | |
|---|---|---|---|
| Medium Planted | 249 | 262 | within the scatter |
| Nano Cycle | 65 | 60 | within the scatter |
| Bee Tank, Sulawesi Tank | | | 16 of 16 seeds the same |

**Heat waves** in Medium Planted, in a room that has 24 °C before and after. Clutches that hatched on days 181 to 200, where without a wave 5.6 do (4.8 before):

| | Before | Now | Dropped, before and now |
|---|---|---|---|
| To 31 °C at once, for ten days | 0.3 | 1.2 | 9.2 and 9.7 |
| To 31 °C by 1 °C a day | 1.6 | 6.1 | 0 |
| To 33 °C at once | 0.4 | 1.2 | 8.2 and 9.0 |
| To 33 °C by 1 °C a day | 0.9 | 5.9 | 0 |

**The waves of the first year** stay. From its peak the Warm Room loses 57% of its shrimp at some time where it lost 56%, Medium Planted 46% as before. At 30 °C Medium Planted loses 59% where it lost 42%, and at 20, 26, 28 and 31 °C 1 to 7 points less than before. The share of young in it swings by 74 points from month to month where it was 75, so the check for that stays red. The mix of sizes moves toward the small.

**More of the shrimp in sight are young.** Medium Planted, at 25 °C, should have 15 to 40% young among its shrimp over 5 mm on day 365, by one keeper's estimate of two or three in ten. It is near the end of that band:

| Young, share of those over 5 mm | Before | Now |
|---|---|---|
| Seeds 1 to 64 | 36.3% | **40.25%** |
| 65 to 128 | 34.2% | 35.2% |
| 129 to 192 | 34.8% | 43.5% |
| 193 to 256 | 36.7% | 38.7% |
| 257 to 320 | 32.9% | 36.4% |
| 321 to 384 | 30.8% | 35.0% |
| Mean of the six | 34.3% | 38.2% |
| 385 to 768 | | 38.8% |
| 769 to 1152 | | 39.3% |

**The check asked 64 seeds and now asks 384.** With 64 it failed by a quarter of a point, while such groups differ by 3 points from each other for no reason but chance. The bands are as they were. Before the last two rows were run it was written down that the check would ask more seeds only if young, medium and large lay in their bands in both. They do: 36.9 and 36.5% are medium, of which 35% is the least, and 24.3 and 24.2% large. The colony still leans to the young (tanksim-7fjn).

Six times as many years are quick enough because tests are now built with `opt-level = 1`. All tests of the workspace ran in 50 seconds, where the one of the sizes alone took over six minutes without it. Debug checks stay on.

**Calibration.** Two figures of one scenario moved and no rating changed. In VS05 a tank at 31 °C holds 60 shrimp where it held 35, and its readiness to lay on the last day is 0.40 where it was 0.20, since laying at 31 °C is 0.4 and not 0.2. The other tank, at 25 °C, still has 100 young more. Three of the ten reports of experiments moved, with three seeds a case, and were written again by their own command: `biofilter-cycling` (highest nitrite by at most 0.02%, last nitrate by at most 0.4%), `osmotic-acclimation` and `realism-proxies` (how many shrimp live, up and down).

**One expectation was turned round.** A test wanted fewer days with hatching in the Warm Room at 29 °C than at 24 °C, and fewer shrimp on day 180. That was the halved breeding. In 19 seeds there are now 14 to 23 such days at 29 °C and 12 to 22 at 24 °C. The test asks the same of 31 °C, where laying is 0.4: 3 to 5 days.

**Older saves:** of 828, 603 run on for ten days to the same state as before, and 225 are refused before and now. And 28 *Caridina* at 15 temperatures from 20 to 34 °C are the same. A year of the Warm Room takes 5% more instructions, for twice as many shrimp, and the four other tanks at most 0.5% more.

## Amano shrimp at 32 °C

Nothing was changed. Of 1469 settled adults, in 160 tanks of ten, 98.1% live for 30 nights at 26, 28 and 30 °C and 92.9% at 32 °C. In the source 96 to 100% lived for a month at 14 to 32 °C.

| Left out at 32 °C | Alive after 30 nights |
|---|---|
| Nothing | 92.9% |
| Failed molts | 93.1% |
| The condition curve | 93.3% |
| Direct heat stress and what poor condition adds | 97.7% |
| The baseline | 94.8% |

It is the direct heat stress, which all species share and which fits its own source for *Neocaridina*. The condition curve keeps them at 0.63 and kills only below 0.5, so a divisor of their own would not help. The shared rule was not bent for 5 points. For the divisor of 8 °C no source was found for any *Caridina*, and each profile says so.

**Why they have no onset of their own.** The same study followed its shrimp for longer. After the good first month those at 32 °C fell to 74% in the weeks that followed, those at 14 and 29 °C to 83%, while 92 to 100% lived for three months at 17 to 26 °C. In the model, measured again in M52 on 1469 adults:

| Alive at 32 °C | After 30 nights | 60 | 90 |
|---|---|---|---|
| In the source | 96 to 100% | | 74% |
| Heat stress above 30 °C, as it is | 93.3% | 86.0% | 79.0% |
| Above 32 °C, tried and not taken | 98.1% | 96.0% | 93.6% |

The excerpts do not tell the day on which the 74% were counted; the table takes it for the end of the three months. Then an onset of 32 °C would mend the month and miss the time after it by 20 points, where the shared one misses it by 5. At 29 °C 93.6% live for 90 nights, more than in the source. Shrimp of the source die late, those of the model evenly. Harm that comes late would need a state of its own in the save and two values, tuned to two figures, of which one is clouded: of ten that were tested for their critical maximum at 29 and at 32 °C three died a day later and count among the dead. So nothing was built (tanksim-l5hn).

## Sources

All were read as excerpts of a search only.

| Found | What it does not say |
|---|---|
| Eggs laid at 27 °C, females then at 24, 28 or 32 °C (19, 26 and 20): 20.84 ± 0.26, 14.62 ± 0.19 and 12.40 ± 0.28 days, and 24.16, 24.35 and 24.05 young of a female. Raised for 90 days, 25 and 27% of females were seen with eggs at 24 °C, 100 and 73% at 28 °C, 14 and 25% at 32 °C, in two experiments. All that matured and mated at 32 °C lost their eggs ([Tropea and others 2015](https://doi.org/10.1371/journal.pone.0119468)) | That a grown female lays more often at 28 than at 24 °C: the 90 days mix the age of maturity with the pace of laying. So the model has 28 °C as good as 24 °C and no better. Read in full since [M53](REALISM_M53.md) |
| **Against 28 °C:** wild *Neocaridina* of central Europe, 61.5% of females with eggs in water of 15 to 20 °C and 14.6% above 25 °C ([Prati and others 2024](https://doi.org/10.1007/s10530-024-03324-3)) | Season, size and food are mixed in. The number of females, 316, came garbled, and nothing was found on their food. If it is temperature itself, the model breeds too well in the warm |
| None with eggs at 33 °C, and eggs again soon at 28 °C ([Baliña and others 2018](https://doi.org/10.1086/698266)) | Eggs laid before the heat |
| 16 to 19 days to hatching at 25 °C (Pantaleão and others 2017, as a later paper cites it) | How it was measured |
| About 32.5 days at 20 °C and 29.4 at 23 °C (Serezli and others 2017), and 30 to 10 days between 20.3 and 30.0 °C (paper not named). A second search did not find the figures again | Why they differ. At 23 °C the model is 6.6 days shorter than the first, at 30 °C 3.5 days longer than the second |
| *Caridina multidentata*: 96 to 100% alive after a month at 14 to 32 °C, 74% in the weeks after it at 32 °C, 83% at 14 and 29 °C, 92 to 100% over three months at 17 to 26 °C. Critical maximum 31.5 °C when kept at 14 °C to 40.1 °C when kept at 32 °C (Ravaux and others 2025, J. Therm. Biol. 129, 104121) | Deaths by days, the size of the batches, and whether the 74 and 83% are of the end of the three months, as the table above takes them. Another excerpt gives 36.9 to 41.9 °C |
| *Caridina multidentata* kept at 23 °C: lethal at 37.2 to 37.4 °C, *Caridina typus* at 36.6 °C (Kobayashi and others 2024, Biogeography 26, as a table of Ravaux cites it) | Where slow harm begins. These are limits of hours |
| *Caridina multidentata* hatch poorly at 26 °C, and at that temperature 10 to 40% of females lived in one experiment and 85 to 90% in another (Ohara and others 2024, Aquatic Animals, AA2024-5) | Days to hatching. The ranges are too wide for a curve, so *Caridina* keep fixed days |

No survival of eggs by temperature, laying interval by temperature or days to hatching of *Caridina* by temperature was found beyond these.

## What is left

- The age of maturity does not depend on temperature between 22 and 30 °C (tanksim-w8l5). It does since [M53](REALISM_M53.md).
- 38 to 39% of the shrimp in sight in Medium Planted are young, where a keeper sees two or three in ten (tanksim-7fjn). [M45](REALISM_M45.md) tried a ration for the colony, slower growth in a crowd and fairer shares, and took none.
- Amano shrimp at 29 and 32 °C die evenly, where in the source they die after the first month (tanksim-l5hn).
- The water of the days before laying does not count, only that of the night.
- Adults at 35 °C (tanksim-n8t2).
