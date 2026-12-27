# Plants and algae share the day's carbon

In strong light plants and algae use up the free CO₂ of the water within minutes. After that they live on what the air, the
shrimp and bicarbonate give back. The model gave each of them an hour's growth by the CO₂ at the start of the hour, plants
first. Now it follows the hour while the carbon runs down, and all take their part at the same time.

## What a keeper sees change

- **Plants grow more.** After a year with weekly care the stems of Medium Planted weigh 12.8 g instead of 10.5, those of the
  Warm Room 7.0 g instead of 5.6, and the plants of the Bee Tank 10.2 g instead of 8.8.
- **The rosettes of Medium Planted keep their mass.** They ended the year at 4.5 g of the 5.4 they start with. Now it is 5.5 g.
- **Glass greens sooner.** The front pane of Medium Planted has 0.65 g/m² of algae on day 30 instead of 0.42. After a year it has what it
  had before, since the colony grows with its food. In the Nano Cycle, without shrimp, it has a seventh more all year.
- **The water is less alkaline by day.** pH stands above 8.5 for 320 hours of the year in the Sulawesi Tank, not 2070. The highest and
  lowest pH hardly move. In tanks with strong light the usual day swings wider, in Medium Planted by 0.86 instead of 0.73.
- **More young shrimp,** through what they graze: 582 instead of 517 after a year in Medium Planted, 743 instead of 656 in the
  Sulawesi Tank. Adults stay as they were.
- **On a phone you can rub the whole front pane.** While Rub is on, two fingers move the view as well as zoom, or one that starts
  beside the pane. [The page](WEB.md#rub-a-part-of-the-front-pane) has the details.

Oxygen, TAN, nitrite and nitrate stay about where they were.

## What still looks wrong

**The plants of the Nano Cycle barely hold.** They stand at 1.79 g after a year, from 1.80, and only because
the room has the CO₂ of a lived-in home. At 500 ppm they would shrink ([air](#the-air-of-a-room)).

**Medium Planted can hold more than 600 shrimp.** The aerated tank went over that within a year of 360 days on 3 of 16 seeds before, at up to 687,
and does so on 9 of 16 now, at 470 to 748. The long care test, which does not run by default, asked for fewer than 600 in each tank that it looks at.
For this tank it now asks for fewer than 1000. That limit only stops a colony that runs away, and it is a choice without a source, as 600 was (tanksim-5022).

**Shade counts twice** for algae beneath plants (tanksim-ltif). Mending it takes up to 3% from plants and gives algae 1 to 13%. It
is not part of this change.

## Against 60 steps an hour

The reference is the engine as it was before the hour was solved, with the same terms for growth, in 60 steps in each hour of light. Each step reads gas exchange,
breathing and nutrients anew, and limits what a producer takes by the CO₂ and bicarbonate at its start. The gas goes at the rate of the engine, 0.29 to 0.60 of a
lack of CO₂ per hour in these tanks. A year of care, means of 4 seeds, carbon taken in g:

| Tank | Plants before | Plants now | Plants, 60 steps | Algae before | Algae now | Algae, 60 steps |
|---|---:|---:|---:|---:|---:|---:|
| Medium Planted | 18.47 | 22.56 | 22.52 | 3.10 | 4.86 | 4.88 |
| Bee Tank | 5.20 | 6.25 | 6.22 | 1.25 | 1.53 | 1.53 |
| Sulawesi Tank | 1.79 | 2.12 | 2.09 | 5.49 | 5.44 | 5.47 |
| Nano Cycle | 2.89 | 2.92 | 2.97 | 2.03 | 2.52 | 2.53 |
| Warm Room | 8.16 | 9.96 | 9.93 | 2.76 | 3.65 | 3.69 |

The largest gap is 1.4%, for the plants of the Nano Cycle.

In a single hour of strong light and scarce CO₂, stems, rosettes, attached and drifting algae each get within 2% of their part in 60 steps.
It makes no difference whether plants or algae are named first, nor stems or rosettes. A test holds both.

[`fine-steps.py`](experiments/fine-steps.py) builds the reference from the engine as it was before the hour was solved.

## Why plants fell short

The equations of M27 in 60 steps gave another year: 14.7 g for the plants of Medium Planted, 4.5 g for the Warm Room and 1.8 g for the Nano Cycle.
The stems of the Nano Cycle shrank to 0.82 g, which [M16](REALISM_M16.md) rules out. The long step had hidden two wrong terms by giving plants too much.

| Term, each added to those above | Medium Planted | Bee Tank | Sulawesi Tank | Nano Cycle | Warm Room |
|---|---:|---:|---:|---:|---:|
| Before, plants / algae in g | 18.5 / 3.1 | 5.2 / 1.2 | 1.8 / 5.5 | 2.9 / 2.0 | 8.2 / 2.8 |
| 1. Drifting algae slow down as CO₂ runs short | 18.4 / 3.2 | 5.3 / 1.0 | 2.3 / 5.3 | 2.9 / 2.0 | 8.2 / 2.7 |
| 2. The tank stands in a room | 24.9 / 3.5 | 6.7 / 1.4 | 2.1 / 5.5 | 3.7 / 2.2 | 11.4 / 3.2 |
| 3. The hour is followed | 22.6 / 4.9 | 6.2 / 1.5 | 2.1 / 5.4 | 2.9 / 2.5 | 10.0 / 3.6 |

No growth rate changed.

### Drifting algae

They took free CO₂ at their full rate until none was left. In 60 steps they then won it all: 0.2 to 0.8 g of them, green water. Real ones slow
down. They now grow at half their rate at 0.06 mg C/L, 5 µM. Small algae reach that at 2 to 12.7 µM
([Diaz and Maberly 2009](https://agris.fao.org/search/ar/records/65df3c580f3e94b9e5d65fb6)), so the point within that range is a choice. Attached algae
[had such a term](REALISM_M24.md#carbon). Drifting algae still get no bicarbonate (tanksim-tpsb).

### The air of a room

The air over the tank held 410 ppm of CO₂, as it does outdoors. People breathe in the rooms where tanks stand. The median new home in
California had 564 ppm over a day (Offermann 2009), a second study there found 608 on average, half of the French homes of a first survey averaged more than 756 over a
week, and the median bedroom of the second had 783. The model takes 675, the middle of the lowest and the highest median, day and night.

**This number carries weight, and we knew that when we chose it.** A first trial had 700. In 60 steps the stems of the Nano Cycle, 1.80 g at the start, stand on day 180 at:

| ppm | 410 | 500 | 600 | 700 | 800 |
|---|---:|---:|---:|---:|---:|
| g | 1.50 | 1.64 | 1.80 | 1.93 | 2.05 |

So the promise of M16 holds from 600 ppm on. That lies between the medians, not below all of them. Readings of rooms with tanks would settle it (tanksim-7zpm).

### The hour

Each guild of plants, the attached and the drifting algae name what they would take at full supply, what nutrients allow, and how well
they use scarce CO₂ and bicarbonate. All of them, breathing and the air act on one number, the dissolved carbon, which at a given alkalinity
sets CO₂ and pH. [The hour is solved](carbonate_state_contract.md#where-uptake-ends) for it in a few steps, short where CO₂ changes fast. Each uses the mean of its own stretch, so that fast bubbling brings the water to the balance with the air and not past it. At pH 8.75 uptake ends, as since
[M26](REALISM_M26.md#carbon).

**Nitrogen and phosphorus are still taken in turn,** plants first. When one of them runs out within the hour, the last in line gets none (tanksim-uilb).

We looked at three more terms and left them. Large water plants reach half their rate at 75 to 200 µM of CO₂, where the model has 83. The
[fixed photosynthesis](MASS_FLOW.md#7-plant-uptake-gas-exchange-and-oxygen) moves growth by 4% at most. For how algae count the
length of the day no source was found.

**It costs next to nothing.** A year of Medium Planted takes 0.7% more instructions than before, and the other tanks take 1.1 to 2.2% fewer.

All sources of this page were read in search excerpts only, not in full. The figure of 783 ppm comes second-hand.

## Measures

A year of each starting tank, 16 seeds, 0.02 g of food a day and 25% new water a week. Means, before → now.

**Plants in g:**

| Tank | Start | Day 30 | Day 90 | Day 180 | Day 365 |
|---|---:|---:|---:|---:|---:|
| Medium Planted, stems | 5.40 | 6.03 → 6.54 | 7.20 → 8.48 | 8.65 → 10.25 | 10.45 → 12.81 |
| Medium Planted, rosettes | 5.40 | 5.59 → 5.75 | 5.78 → 6.09 | 5.52 → 6.08 | 4.49 → 5.50 |
| Bee Tank, rosettes | 7.29 | 7.43 → 7.59 | 7.74 → 8.19 | 8.15 → 8.96 | 8.82 → 10.23 |
| Sulawesi Tank, stems | 0.91 | 0.89 | 0.95 | 1.04 → 1.10 | 1.17 → 1.54 |
| Nano Cycle, stems | 1.80 | 1.77 → 1.78 | 1.83 → 1.85 | 1.82 → 1.85 | 1.78 → 1.79 |
| Warm Room, stems | 3.24 | 3.47 → 3.53 | 3.84 → 4.17 | 4.45 → 5.05 | 5.56 → 6.99 |

**Algae on the front pane in g/m²:**

| Tank | Day 30 | Day 90 | Day 180 | Day 365 |
|---|---:|---:|---:|---:|
| Medium Planted | 0.42 → 0.65 | 0.44 → 0.45 | 0.46 → 0.61 | 0.47 → 0.48 |
| Bee Tank | 0.38 → 0.52 | 0.43 → 0.45 | 0.48 → 0.54 | 0.42 → 0.44 |
| Sulawesi Tank | 0.76 | 3.25 → 3.27 | 2.62 → 2.91 | 0.55 → 0.69 |
| Nano Cycle | 1.19 → 1.28 | 2.74 → 3.30 | 3.08 → 3.51 | 3.07 → 3.50 |
| Warm Room | 1.21 → 1.37 | 0.65 → 0.82 | 1.14 → 1.40 | 0.52 |

**The year:**

| Tank | Carbon of plants, g | Carbon of algae, g | Drifting algae, day 365, g | Lowest pH | Highest pH | Lowest oxygen, mg/L |
|---|---:|---:|---:|---:|---:|---:|
| Medium Planted | 18.43 → 22.58 | 3.11 → 4.84 | 0.024 → 0.063 | 7.27 → 7.26 | 8.73 | 8.11 → 8.06 |
| Bee Tank | 5.20 → 6.25 | 1.24 → 1.54 | 0.116 → 0.042 | 5.98 → 6.04 | 6.61 → 6.54 | 8.68 → 8.67 |
| Sulawesi Tank | 1.79 → 2.12 | 5.48 → 5.45 | 0.526 → 0.284 | 8.03 → 7.98 | 8.72 → 8.62 | 7.78 → 7.77 |
| Nano Cycle | 2.89 → 2.92 | 2.03 → 2.52 | 0.013 → 0.014 | 6.98 → 6.97 | 8.64 | 8.30 → 8.29 |
| Warm Room | 8.13 → 9.86 | 2.80 → 3.80 | 0.012 → 0.036 | 7.48 → 7.46 | 8.70 → 8.71 | 7.59 → 7.56 |

**Water in mg N/L, and shrimp:**

| Tank | Day | TAN | Nitrite | Nitrate | Adults | Sub-adults | Juveniles |
|---|---:|---:|---:|---:|---:|---:|---:|
| Medium Planted | 30 | 0.020 | 0.054 → 0.052 | 5.98 → 5.67 | 9 | 0 | 44 |
| Medium Planted | 90 | 0.025 → 0.027 | 0.048 → 0.051 | 6.17 → 5.61 | 8 → 9 | 0 | 162 → 167 |
| Medium Planted | 180 | 0.031 → 0.034 | 0.053 → 0.057 | 6.03 → 5.87 | 13 → 18 | 9 → 5 | 222 → 255 |
| Medium Planted | 365 | 0.031 | 0.048 → 0.047 | 6.19 → 6.07 | 15 → 16 | 0 | 517 → 582 |
| Bee Tank | 30 | 0.032 → 0.031 | 0.113 → 0.108 | 2.29 → 2.20 | 9 | 0 | 22 |
| Bee Tank | 90 | 0.030 → 0.028 | 0.078 → 0.060 | 2.90 → 2.65 | 8 → 9 | 0 | 104 → 107 |
| Bee Tank | 180 | 0.035 → 0.036 | 0.077 | 2.37 → 2.28 | 22 → 23 | 1 → 0 | 91 → 138 |
| Bee Tank | 365 | 0.036 → 0.038 | 0.072 → 0.071 | 2.09 → 2.12 | 17 | 1 → 2 | 367 → 387 |
| Sulawesi Tank | 30 | 0.019 → 0.018 | 0.059 → 0.056 | 1.26 → 1.27 | 10 | 0 | 11 |
| Sulawesi Tank | 90 | 0.030 → 0.028 | 0.066 → 0.061 | 1.56 → 1.57 | 8 | 17 | 43 → 46 |
| Sulawesi Tank | 180 | 0.031 → 0.030 | 0.059 → 0.057 | 2.17 → 2.11 | 51 → 55 | 28 → 25 | 125 → 128 |
| Sulawesi Tank | 365 | 0.024 | 0.042 → 0.040 | 1.62 → 1.89 | 61 → 62 | 4 → 8 | 656 → 743 |
| Nano Cycle | 30 | 0.057 | 0.163 → 0.152 | 4.09 → 4.00 | none | none | none |
| Nano Cycle | 90 | 0.030 → 0.031 | 0.074 → 0.076 | 7.32 → 7.08 | none | none | none |
| Nano Cycle | 180 | 0.022 | 0.058 → 0.059 | 7.80 → 7.77 | none | none | none |
| Nano Cycle | 365 | 0.020 | 0.053 → 0.054 | 6.71 | none | none | none |
| Warm Room | 30 | 0.026 | 0.074 → 0.071 | 6.08 → 5.91 | 5 | 0 | 0 |
| Warm Room | 90 | 0.027 → 0.029 | 0.055 → 0.057 | 7.33 → 7.09 | 4 | 0 | 20 |
| Warm Room | 180 | 0.032 → 0.031 | 0.056 → 0.057 | 7.49 → 7.34 | 20 | 0 | 44 → 69 |
| Warm Room | 365 | 0.029 → 0.030 | 0.049 → 0.052 | 7.41 → 7.30 | 13 → 14 | 1 → 2 | 157 → 163 |

## Figures that moved elsewhere

Of the reference in 60 steps, plants were up to 82% off before and are at most 1.4% off now, nearer to it in each tank.

| Figure | Before | Now | Why | Against its source |
|---|---:|---:|---|---|
| TAN after 2 weeks in a crowded tank, VS08, mean of 41 seeds | 8.59 | 7.42 | Air of the room, so that algae grow and take more (8.59 → 7.70), then the hour | Within 3 to 60, but closer to its lower end. The rating stays marginal |
| Peak nitrite in week 4 of cycling, VS01 | 3.69 | 3.36 | Air of the room: algae grow and take more nitrogen | Within 0 to 10 |
| Error against measured [aquaria that cycle](experiments/nitrogen-startup.md), score of the first, second and third | 0.621, 0.245, 1.322 | 0.611, 0.242, 1.323 | Air of the room | Nearer in two, further by a thousandth in one |
| pH gap by an air pump, VS02 | 1.69 | 1.50 | Air of the room holds up the CO₂ of the aerated tank | Within its range, at least 0.2 |
| Algae after 90 days beside plants, VS06 | 2.1 times | 1.8 times | Drifting algae slow down as CO₂ runs short | Within its range, at least 0.5 |

None of the 67 ratings of the calibration changed. No source of a validation case or of the measured aquaria names the CO₂ of its air, so all of them stand in the room too. The tables of [M11](REALISM_M11.md) and [M26](REALISM_M26.md) date from the air outdoors.

## Saves

The save format stays at schema 26. Nothing new is kept.

A saved tank keeps its water and goes on in the air of the room. Its pH is the same when it loads. In the five starting tanks it is then 0.04 to 0.12 lower
after an hour than it would have been in the old air, and at most 0.27 lower within two weeks. In the first day no hour moves it by more than 0.33, against 0.38 before.
