# Cherry shrimp live through 30 to 33 °C, without young

Direct heat stress came from a source, but the condition curve beside it did not, and it was the curve that killed: from about 30 °C on it held *Neocaridina* under the condition of 0.5 below which shrimp waste away. Of 400 fed hatchlings one lived for 90 nights at 32 °C. In life most do.

## What a keeper sees change

- **Months at 31 to 33 °C no longer kill nearly all cherry shrimp.** Of 400 fed hatchlings 219, 181 and 103 live for 90 nights at 31, 32 and 33 °C, where 27, 1 and 0 did, and they grow up there. A heat wave of ten days killed few before and does so now.
- **No colony grows at 32 °C.** Females carry eggs, and all are lost. At 33 °C none carries any. Moved to 28 °C they lay again within days.
- **The page says so** under the species from 32 °C on, and above 33 °C that water this warm kills. Of other species and of tanks saved before it says that by their own curve, of bee shrimp above 28 °C. The log of page, terminal and server says of a lost clutch that none hatches in water this warm.
- **At 34 °C and above they still die,** more slowly than before.

The Bee Tank, Sulawesi Tank, Nano Cycle and Medium Planted as shipped, and all 28 *Caridina*, go on bit for bit as before. In their saves only the two values of the species are new. A year costs as much computing as before, within 0.1%.

**A saved tank keeps its old curve,** since the values of the species lie in the save. 828 older saves run on to the same bit for ten days. Who wants the new one starts a new tank.

## The rule

**Heat alone brings condition to 0.5 at 34.2 °C,** the highest temperature that the species is said to live at. The best range ends at 26 °C, so `temp_condition_high_divisor_c` is 2 × 8.2 = 16.4 °C, where it was 8. With direct heat stress on top a body gets there near 33.6 °C.

The same value stands in two other places:

- **Failed molts:** the share of the heat in molt stress is (T − 26) / 16.4, at most a half. At 32 °C it is 0.37 where it was 0.5.
- **Pace above 33 °C:** broods age and shrimp molt there at the pace of the condition factor, 0.57 just above 33 °C where it was 0.2.

**Corrected by [M44](REALISM_M44.md#the-rule):** the temperature at laying counts and not that at hatching, breeding is full up to 28 °C, and warm water shortens the days to hatching. What follows is the rule of M43, which tanks saved with it keep.

**Eggs have a last temperature.** `no_hatch_from_c`, 32 °C, is an optional value of the profile, which only *Neocaridina* has. No value there was could carry it: the curve of breeding ends in a twentieth for every species, and six *Caridina* have the same two temperatures. With it both lines start from a half at 28 °C as before and end at nothing. Females that were ready before the heat came lay none at 33 °C either:

| Factor | 28 °C | 29 | 30 | 31 | 32 | 33 |
|---|---|---|---|---|---|---|
| Laying and hatching, before | 0.50 | 0.41 | 0.32 | 0.23 | 0.14 | 0.05 |
| Laying, now | 0.50 | 0.40 | 0.30 | 0.20 | 0.10 | 0 |
| Hatching, now | 0.50 | 0.38 | 0.25 | 0.13 | 0 | 0 |

The save has the value only where a profile sets it, so the schema stays 32. An older build that reads such a save passes over it.

## Against the sources

Sixteen seeds, clean water, all the food that they want. The marks were set before anything was measured, and no value was turned afterwards.

| Mark | Before | Now | |
|---|---|---|---|
| Of 400 hatchlings alive after 90 nights at 32 °C: fewer than at 28 °C (225), at least half | 1 | 181 | met. 0.81 of those at 28 °C, in the source 0.76 and 0.85 |
| First adult at 32 °C at most a week later than at 28 °C (night 59) | none | 59 | met |
| Adults alive after 12 days at 32 °C: 93 to 97% | 81% | 96% | met. 95.4% in the source |
| 33 °C from hatching for 200 days: some live, adult, without eggs | 0 | 38, all adult, no clutch | met |
| Those then moved to 28 °C: eggs within six weeks | | after 3 nights | met |
| Ten adults and usual care at 32 °C: none hatches, the colony dwindles, not dead in 90 days | 0.2 | 6.5, 3.7, 1.2 and 0.3 on days 90, 180, 270 and 365 | met |
| 36 °C: most dead within two weeks | 46 of 400 young and 33% of adults alive | 66 and 41% | met |
| 35 °C: most dead within two weeks | 86 of 400 and 47% | 136 of 400 and 61% | **missed by adults.** 26% live on day 30 |
| 24 and 26 °C | | | the same to the bit |

The pace of death at 35 °C is that of direct heat stress, which fits its own source at 32 °C and was left alone.

| Of 400 fed hatchlings alive after 90 nights | 28 °C | 29 | 30 | 31 | 32 | 33 | 34 | 35 |
|---|---|---|---|---|---|---|---|---|
| Before | 225 | 226 | 207 | 27 | 1 | 0 | 0 | 0 |
| Now | 225 | 225 | 225 | 219 | 181 | 103 | 17 | 0 |

Hunger at 32 and 33 °C is not milder than at 24 °C, with none, 0.2 or 0.4 of the food that they want. With 0.4 83 of 100 adults live for 60 nights at 24 °C, 72 at 32 °C and 54 at 33 °C.

## A year of usual care

Sixteen seeds. All shrimp on day 365:

| Medium Planted at | 28 °C | 30 | 31 | 32 | 33 |
|---|---|---|---|---|---|
| Before | 96 | 83 | 0 | 0 | 0 |
| Now | 97 | 71 | 42 | 0.3 | 0.1 |
| Born in the year, before | 771 | 398 | 16 | 0 | 0 |
| now | 778 | 303 | 87 | 0 | 0 |

At 30 °C the colony is smaller than before, since fewer eggs hatch.

| Warm Room, 29 °C | Before | Now | Seeds 17 to 32 before | now |
|---|---|---|---|---|
| All shrimp on day 90 | 22 | 21 | 21 | 21 |
| 180 | 62 | 58 | 57 | 48 |
| 270 | 61 | 56 | 52 | 48 |
| 365 | 73 | 69 | 64 | 72 |
| 730 | 64 | 69 | 66 | 60 |
| Born in the first year | 423 | 394 | 375 | 347 |
| Most alive in the first year | 95 | 92 | 90 | 88 |

It is no more crowded than before. Births fall by 7%, the other differences lie within the scatter of the seeds.

**A heat wave of ten days** in Medium Planted, days 181 to 190, in a room that has 24 °C before and after:

| | No wave | To 31 °C, before | now | To 33 °C, before | now |
|---|---|---|---|---|---|
| Dead, days 181 to 200 | 98 | 66 | 63 | 70 | 62 |
| Hatched, days 181 to 210 | 162 | 29 | 27 | 26 | 29 |

More die without a wave, since more young are born. By day 240 to 270 the colony is about where it would have been.

**Calibration:** none of 67 ratings changed. In VS05 fewer eggs hatch in the 31 °C arm, so it ends with 35 shrimp where it had 60, and the cool arm leads it by 100 young where it was 75 and by 0.71 in readiness to breed where it was 0.68. All reports in [experiments](experiments/README.md) are the same.

## Sources

All were read as excerpts of a search only.

| Found | What it does not say |
|---|---|
| *Neocaridina*, 90 days from hatching: 63 ± 5% and 72 ± 7% live at 32 °C, 83 ± 6% and 85 ± 3% at 28 °C, 82 ± 4% and 65 ± 5% at 24 °C. 95.4% of adults live for 12 days. At 32 °C all females that mated lost their eggs ([Tropea and others 2015](https://doi.org/10.1371/journal.pone.0119468)) | Nothing between 28 and 32 °C. The straight line of hatching there is a choice |
| *Neocaridina* kept at 28 or 33 °C from hatching: none with eggs at 33 °C. After 200 days half were moved to 28 °C and soon spawned ([Baliña and others 2018](https://doi.org/10.1086/698266)) | How many lived at 33 °C |
| 6 to 34.2 °C as the range of *Neocaridina*, in a later paper that cites Maciaszek and others 2021 and Weiperth and others 2019 | Where 34.2 °C was measured. The thermal pond of Weiperth had 24.1 to 31.6 °C. It is the end of a range and **no measured lethal limit** |

The range of the divisor, 14 to 20 °C, puts the limit at 33 to 36 °C.

## What is left

The first two were taken up in [M44](REALISM_M44.md).

- In the source most females that were seen with eggs were at 28 °C. The model already halves breeding there: 58% of adult females carry eggs, and 64% at 22 to 27 °C (tanksim-gdc4).
- *Caridina* keeps the old divisor of 8 °C, for which there is no source. *Caridina multidentata* lived for a month at up to 32 °C in Ravaux and others 2025 (J. Therm. Biol. 129, 104121), 96 to 100% of them. In the model it is 93% at 32 °C. In the weeks after it the source has 74% and the model 79%, so they got [no onset of their own](REALISM_M44.md#amano-shrimp-at-32-c) (tanksim-l5hn).
- Adults at 35 °C, the mark that was missed (tanksim-n8t2).
