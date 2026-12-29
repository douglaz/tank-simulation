# A meal takes as long in the evening as in the morning

Shrimp digested everything by midnight. Food given at 23:00 was breathed out in one hour, and the oxygen of a crowded tank fell further than after the same food at 08:00.

**Food that you give is now digested over the same hours at any time of day, past midnight too:** 20% in the first hour, 74% in six and 93% in twelve.

## What a keeper sees change

- **Feeding late costs less oxygen.** With 150 shrimp and 0.8 g at 23:00 the low of the night is 5.50 mg/L, where it was 4.71.
- **Feeding a crowded tank in the morning costs a little more,** 6.98 for 7.20 at 08:00, since the meal is no longer stretched to midnight. At 16:00 it is 6.12 for 6.50.
- **With few shrimp the hour hardly matters:** ten with 0.02 g now stay between 8.18 and 8.27.
- **A tank that nobody feeds has not changed** in any figure.
- **Over a year of usual care plants grow a little more when you feed in the morning,** by up to 9%, as the carbon dioxide of the meal now comes while the lamp is on. Fed at midnight they grow up to 7% less. The colony stays as it was within the scatter between seeds.

Nothing else on the page changed: no setting, no button, no line of help.

## The night

A nano tank with ten shrimp, fed when its lamp comes on, over 102 nights of eleven seeds:

- **It stays calm.** One hour moves pH by 0.008 at most.
- **pH is at its lowest at dawn or some hours before,** when little of the meal is left to breathe out. Dawn is then up to 0.0035 above the low, less than a pH meter shows. Before, fed at that hour, it was up to 0.044 above.
- **Fed at midnight** it has its low four or five hours after the meal and up to 0.03 more at dawn, and one hour moves it by up to 0.058.

`the_night_of_a_stocked_nano_tank_is_calm_and_ends_at_its_lowest_ph` holds the first two from 23:00 on, within wider limits, on three seeds, and was changed for it in two ways. It fed at midnight, which no keeper does and which was the one hour from which given food was spread evenly over 24. It now feeds when the lamp comes on. And it asked for the lowest pH exactly at dawn. It now allows dawn to be 0.01 above the low, the step that a common pH meter shows. The limit for one hour is still 0.05.

## What still looks wrong

- **Too much food late in the evening is eaten twice** ([mended in M37](REALISM_M37.md)). The appetite of a day begins anew at midnight, so shrimp fill up at 23:00 and again an hour later from what still lies there. That is most of what is left between 08:00 and 23:00 above: with the leftovers taken out after an hour the lows are 6.99, 6.91 and 6.85 at the three hours (tanksim-gaxn).
- **What shrimp graze is still digested evenly from midnight to midnight.** No source gives them an hour for it.

## The time

A fifth of what is left goes each hour, range 0.05 to 0.3, written down before any run. All sources were read as excerpts of a search only.

| Animal | What was found |
|---|---|
| *Neocaridina palmata*, same genus and size | Beads: 59% gone in 4 hours, which is a fifth an hour. Fragments: 18%. Neither was complete after 24 ([Klein and others 2021](https://doi.org/10.1007/s11356-021-15068-x)) |
| *Macrobrachium*, larger freshwater prawns | Gut empty after 8 to 24 hours, at least 10 for *M. borellii* at 21 °C (Carvalho and others 2011) |
| *Thenus australiensis*, a lobster | Oxygen use back to rest within 24 hours of a meal (2023, PMC10474296) |

The nearest animal decided. That was plastic in the gut and not oxygen use after a meal, for which no figure of a dwarf shrimp was found: that breath follows the gut is a choice. So is leaving out temperature, for which there was no figure either.

## The term

`animal.digesting_given` holds the food given by hand that is not digested yet, beside `animal.digesting` for the meal of midnight. Meals add up in it, and it needs no clock. Once no more than 0.001 mg of carbon is left, the next hour takes all of it. Shrimp that die or are taken out carry their share of both, and if none are left both become fine detritus. Who eats what, appetite, ration, stores and growth are as they were ([mass flow](MASS_FLOW.md#6-consumers-partition-ingested-food)).

Saves have schema 31. Those of schema 19 to 30 load, and digest the rest of their last meal once, by midnight. A year takes at most 0.2% more instructions.

## Before and now

Lowest oxygen in Medium Planted in the day after the first meal, mg/L, before → now. Without food it is 8.20, 8.25 and 8.27:

| Shrimp and food | Fed at 08:00 | 16:00 | 23:00 |
|---|---:|---:|---:|
| 150 with 0.8 g | 7.20 → 6.98 | 6.50 → 6.12 | 4.71 → 5.50 |
| 60 with 0.2 g | 7.88 → 7.86 | 7.59 → 7.64 | 6.87 → 7.17 |
| 10 with 0.02 g | 8.25 → 8.27 | 8.20 → 8.23 | 8.08 → 8.18 |

The five starting tanks after a year, 16 seeds, the page's food at 08:00 and a quarter of new water a week. The Nano Cycle gets ten shrimp on day 60:

| | Medium Planted | Bee Tank | Sulawesi Tank | Nano Cycle | Warm Room |
|---|---:|---:|---:|---:|---:|
| Adults | 20 | 15 → 16 | 31 | 13 → 12 | 22 → 20 |
| Sub-adults | 12 → 9 | 2 | 4 → 5 | 4 | 5 → 7 |
| Juveniles | 233 → 216 | 113 → 117 | 104 → 105 | 47 → 50 | 52 → 47 |
| Lowest oxygen of the year, mg/L | 8.09 | 8.69 → 8.71 | 7.86 → 7.85 | 8.01 → 7.95 | 7.54 → 7.57 |
| Lowest pH | 7.26 | 6.06 → 6.05 | 7.98 | 6.97 | 7.46 |
| Highest pH | 8.75 | 6.57 → 6.56 | 8.56 | 8.73 | 8.73 → 8.74 |
| TAN at midnight, mg N/L | 0.035 → 0.031 | 0.036 → 0.030 | 0.022 → 0.020 | 0.038 → 0.027 | 0.034 → 0.028 |
| Nitrite | 0.050 → 0.048 | 0.061 → 0.062 | 0.042 → 0.041 | 0.074 → 0.062 | 0.057 → 0.052 |
| Nitrate | 6.10 → 6.06 | 1.44 → 1.42 | 0.26 | 6.58 | 7.53 → 7.49 |
| Plants, g | 21.04 → 21.75 | 10.55 → 10.77 | 2.36 → 2.37 | 2.86 → 3.13 | 7.73 → 8.27 |

What moved by more than the scatter between seeds, and why:

- **TAN and nitrite** are read at midnight, 16 hours after the meal, and by then nearly all of it is digested. Before, an even part of it was digested in each hour up to midnight. Over the whole day the mean of TAN moves by 4% at most, and of nitrite by 2%.
- **Oxygen** falls further in the first hours after the meal and less in the later ones. Where the lamp is on for the first ones and off for the later ones the low of the year rises, and in the small Nano Cycle, whose lamp comes on after the meal, it falls. Fed at midnight every tank digests most of the meal in the dark, and the low falls in all five, most in the Nano Cycle, from 8.07 to 7.87.
- **Plants** by the carbon dioxide, as above. **pH** by up to 0.01, by the same.

No figure of the colony, nitrate, phosphate or the algae on the front pane moved by more than that scatter, at either hour.
