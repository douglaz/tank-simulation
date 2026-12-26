# A pane that is cleaned in part

A keeper can wipe a part of a pane: [by rubbing the front one](WEB.md#rub-a-part-of-the-front-pane), or a named part of
any. The model then follows that part. What is scraped leaves it alone and settles as fine detritus, it films
and greens over at the rates that hold for every surface, and shrimp go where food is left. None of this is a rule for
wipes: the terms of [M24](REALISM_M24.md) are applied to each part by itself.

## The state

Growth, grazing and crowding bend with how thick algae and biofilm lie, so a pane that is half bare is not a pane of
half the thickness. A pane between the bottom and the water line is therefore divided into 32 by 20 cells, of about 2
cm in a 60 cm tank, less than half the width of a scraper. Cells with the same past carry the same growth, so the state
keeps no figure for each of them, but a list of up to six *patches*: which cells, and how thick algae and biofilm lie on
them as multiples of the pane's mean. The grams stay where they were, in the pool of the pane.

- A tank that nobody cleaned in part has no patches and takes the same path as before, to the last bit. A process preset that leaves out
  `periphyton_max_growth_rate_per_day` differs, as it now gets the default of 0.35 and no longer 0.15.
- Each patch grows, is grazed, films over and thins out as a surface of its size and thickness would.
- Two patches become one when both layers differ by no more than 0.01 g/m², looked at each midnight. Deep green is 6
  g/m². The list goes when one is left.
- A pane that is rubbed differently each day would collect patches without end. Above six, the two are joined that
  misplace the least. Their grams stay, spread over both. Within an hour there may be twelve, so that the order of
  thorough wipes does not matter.
- Drifting microfauna graze a pane by its stock, as before, not by patch.

A save grows by at most 5 kB for each pane that is uneven. With a different stroke over the front pane each day, a year
takes 7 to 9% longer to run in the native engine.

## What a keeper sees

The middle of the front pane, a quarter of its area, wiped on day 90. Dry algae and biofilm that shrimp find there, in
g/m², with the rest of the pane in brackets; 0.02 g of food a day and 25% new water a week, seed 42.

| Tank | Wiped | 3 days later | 10 days | 30 days |
|---|---:|---:|---:|---:|
| Medium Planted | 0.01 (0.68) | 0.04 (0.67) | 0.10 (0.65) | 0.18 (0.65) |
| Bee Tank | 0.01 (0.60) | 0.04 (0.59) | 0.09 (0.59) | 0.16 (0.59) |
| Sulawesi Tank | 0.01 (1.13) | 0.04 (1.12) | 0.09 (1.07) | 0.17 (0.95) |
| Warm Room | 0.01 (2.51) | 0.06 (2.55) | 0.16 (2.57) | 0.28 (2.35) |

So the edge is there for months: algae follow the biofilm late, as on [a pane that was wiped whole](REALISM_M24.md).

**Fewer shrimp stand on the wiped part.** Of the time that 60 drawn shrimp spend on the front pane, the share on the
middle, over engine seeds 42 to 44 and two walks of six minutes each. The middle is 25% of the area.

| Tank | Before | Wiped | 3 days later | 10 days | 30 days |
|---|---:|---:|---:|---:|---:|
| Medium Planted | 23% | 1% | 0% | 5% | 8% |
| Bee Tank | 25% | 1% | 0% | 1% | 5% |
| Sulawesi Tank | 26% | 1% | 0% | 2% | 4% |
| Warm Room | 26% | 1% | 1% | 2% | 2% |

One may still cross it. In the Warm Room the rest is so rich that a thin film draws nobody for longer.

## The advice to clean

The line at the tank names the Glass button from three tenths of algae on the front pane, because they hide shrimp. It
goes by the mean of the whole pane, not by its middle. Of the shrimp in the picture of a tank after 90 days, 9 to 35% are
seen through the middle at 1440×860 and 12 to 44% on a phone, for they are low in the tank: the lower half of the pane
has 80 to 98% of them. A clean middle before a green rest would hide most of them and give no advice. Whoever rubs
the lower half has halved the mean, and the advice with it.

## Saves

Schema 24 adds the patches. Saves of schema 19 to 23 load with every pane even, as they ran before.
