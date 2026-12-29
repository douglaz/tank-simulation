# The appetite does not begin anew at midnight

Shrimp ate the food that you give until they had the food of a day, and the count began anew at midnight. With much food left at 23:00 they filled up twice in two hours.

**They now count what they ate in the last 24 hours.** Food that is too much is eaten at the same pace whenever you give it: a fill in the first hour, and the next one a day later.

## What a keeper sees change

- **Too much food late in the day costs a crowded tank less oxygen.** With 150 shrimp and 0.8 g at 23:00 the low of the night is 6.85 mg/L, where it was 5.50. Fed at 16:00 it is 6.90 for 6.12.
- **More is left on the bottom,** and it feeds the bacteria instead. In that tank ammonia and nitrite still peak lower, since less of the food is digested on the first day. After late feeding the second and third day are a little lower in oxygen than before, but never as low as the first.
- **A meal that comes early may have to wait.** The usual ration of Medium Planted is most of what its shrimp eat in a day, so if you feed at 07:00 after 08:00 the day before, three quarters lie there for an hour. The other way round, nothing waits.
- **Never fed, or fed at the same hour with no more than they eat, your tank stays as it was,** unless you take shrimp out between a meal and midnight. What is too much for a small colony now lies until the next meal, where they used to eat of it at midnight.

No setting, button or line of help changed.

## The term

`animal.given_by_hour` holds the given food that the colony ate in each hour of the last day, 24 numbers by the hour of the clock. The appetite left is that of a day less their sum. An hour gives way to the same one of the next day before the shrimp eat, so whoever feeds at the same hour finds them hungry. At midnight the 24 hours are the day that ends, so grazing gets the same number as before. It replaces `daily_food_consumed_g`.

A single number that drains by the hour would be smaller. But it lets a full colony eat again as it drains, up to nearly two days' food within 24 hours.

- **Shrimp that die or are taken out** take their share of the 24 hours along, by their appetite, as of the meal in their guts. The others stay as full as they were. The count is one for the whole colony, so a shrimp that is added while an older one is taken out in the same hour comes a little full. Before, half a colony that was half fed counted as full.
- **Shrimp that are added** else come hungry. In a tank that others had just left they used to be as full as those.
- **Growth** adds the little that the larger body wants.

Saves have schema 32. In one of schema 19 to 31 what was eaten since midnight counts as eaten in the first hour of that day. After midnight only what the old file had counted is gone, not what they ate after it was loaded. So shrimp that were full are hungry again then, as they were in the older program, and those that ate after loading stay as full as that made them. A year takes 0.3 to 0.4% more instructions.

## Before and now

Lowest oxygen in Medium Planted in the day after the first meal, mg/L, before → now:

| Shrimp and food | Fed at 08:00 | 16:00 | 23:00 |
|---|---:|---:|---:|
| 150 with 0.8 g | 6.98 | 6.12 → 6.90 | 5.50 → 6.85 |
| the same, leftovers taken out after an hour | 6.99 | 6.91 | 6.85 |
| 60 with 0.2 g | 7.86 | 7.64 → 7.77 | 7.17 → 7.72 |
| 10 with 0.02 g | 8.27 → 8.28 | 8.23 → 8.24 | 8.18 → 8.20 |

The first of them over three days, with nothing taken out:

| 150 with 0.8 g | Fed at 08:00 | 16:00 | 23:00 |
|---|---:|---:|---:|
| Eaten within 12 hours, in fills | 1 | 2 → 1 | 2 → 1 |
| Eaten within 24 hours | 1.6 → 1 | 2 → 1 | 2 → 1 |
| Lowest oxygen, second day | 7.46 → 7.73 | 7.95 → 7.69 | 7.78 → 7.53 |
| Third day | 8.02 | 8.03 → 8.00 | 8.03 → 7.93 |
| Highest ammonia (TAN), mg N/L | 0.148 → 0.110 | 0.238 → 0.143 | 0.291 → 0.146 |
| Highest nitrite, mg N/L | 0.41 → 0.36 | 0.49 → 0.39 | 0.49 → 0.40 |

How much of a usual ration is eaten in the first 24 hours after the hour of feeding moves, in Medium Planted after 30 days. It was 92% in each case. The rest crumbles and dissolves:

| Later, by 1, 4 or 11 hours | Not moved | 1 hour earlier | 4 | 12 | In two halves |
|---:|---:|---:|---:|---:|---:|
| 92% | 92% | 86% | 70% | 42% | 81% |

That follows from the rule. Yesterday's meal and an early one of today lie within 24 hours, and together they are more than a day's food. After some days at the new hour hardly anything waits. The other four starting tanks behave alike. In the Nano Cycle and the Warm Room the usual ration is more than their first few shrimp eat at any hour, so some lies there every day, as before.

**The year:** five starting tanks, 16 seeds, the usual care. Without food nothing differs. Fed at midnight nothing differs beyond rounding. Fed at 08:00 no figure of the colony, water or plants moves by more than the scatter between seeds, but for the lowest pH of the Bee Tank, by 0.0002: small colonies used to eat yesterday's leftovers at midnight, and that now waits until 08:00.
