# Shrimp shed their shells

A shrimp grows by leaving its shell. The engine always worked out when, but a whole stage did it on one day and nothing was left of it. Now each shrimp has its own day,
the shell is matter that lies in the tank until it is eaten or falls apart, and the page shows it.

## What a keeper sees change

- **Clear, hollow shells lie about,** on the bed, in the lawn or on a leaf: a copy of the shrimp with legs and feelers in it, split behind the head. They are pale and see-through. A dead shrimp is opaque.
- **There is always one somewhere.** The ten shrimp of a new tank leave one about every three days. A Medium Planted a year old brings one of a grown shrimp a day and some forty of young ones.
- **They fade** over one to four weeks, sooner where many shrimp pick at them.
- **Now and then one is seen to get out,** in real time and at 1 hour a second: it stands and strains, its front comes up out of the split, one flick frees the tail, and it keeps still.
- **The line at the tank says it once:** "The clear, hollow one is an empty shell, not a dead shrimp. It may stay in."
- **Details counts them** under "Molts last night".
- **No wave of molts any more.** A stage used to shed together, in *Neocaridina* every 14, 21 or 28 days.

Failed molts keep their warning, [about every two weeks](#failed-molts) while the cause stays, and soft water kills [about as many](#failed-molts) as before.

## Who sheds when

Each brood counts the molts that it has behind it, `molts`. The profile gives the days between two, 14, 21 and 28 for *Neocaridina* as shipped, and they now hold for a shrimp at the end of its stage.
In between they go with the size, about as the length of the body does, so a hatchling sheds every four days. Cold and heat draw them out as before.

A brood that hatched on one night sheds together at first. The time from one molt to the next differs by 15% from shrimp to shrimp, which draws the brood out until after four molts it stands evenly over the whole interval.
Bought shrimp come from all days between two molts, and those that come in the same hour count as one brood. No chance is drawn for this, so the same seed gives the same days.

A colony of 56 grown shrimp leaves two shells a night in the mean and never more than three, about a twentieth of what it sheds in an interval. A brood of 56 hatchlings brings more than twice as many in its first month.

| Days between two molts | Reported | Here |
|---|---|---|
| Grown *Neocaridina* | 3 to 5 weeks (keepers), 10 days at 23 °C (one laboratory) | 28 |
| Young ones | Far more often than grown ones (keepers); 4.8 ± 1.0 in young *Palaemon argentinus* | 4 to 14, then to 21 |
| *Crangon crangon* | 10.5 ± 1.4 at 21 to 30 mm, 32 ± 4.8 at 51 to 70 mm | Longer with the body, spread by 15% |

The laboratory's 10 days are far from what keepers report. The profile's figures stay as they were, on the side of the keepers.

**Females lay after a molt in life.** Here they lay when they are ready and fed, whatever day they shed on. To tie the two would take a new rule for who among the females is due, and a brood does not know that. It is left out.

## A shell is matter

A shell takes from what the shrimp has in store as much as builds 3% of its body, and they eat for it. Food that is richer in one element than a body leaves more of that in store, and in the shell. It lies in the tank as a stock of its own, `shells` of each stage, one entry for each night.

- **It falls apart:** a tenth goes to fine detritus each midnight, half in a week, and the rest at once when a twentieth is left.
- **Shrimp eat it** as they eat fine detritus, for the appetite that film leaves open, up to a fifth a day of both. They pick at each other's shells as at their own.
- **A siphon takes it** with the detritus.
- **Whoever has less in store than a shell takes makes a thinner one** of what there is, and with nothing in store none is left. Such a shrimp is also likelier to fail at its molt, by the reserve term that the model already had.
- **One that dies of its molt** is still in its shell, so both rot together.

N, C, P and oxygen are balanced each hour, with the shells as one more pool. See [mass flow](MASS_FLOW.md).

**Minerals are not in it.** Hardness is a signal in this model and no molt draws on it, so a shell holds no lime, and none comes back into the water when it is eaten or rots. Keepers leave shells in for just that reason.

| Constant in `types/growing.rs` | Value | Range | Basis |
|---|---:|---|---|
| Spread of the time between two molts | 0.15 of it | 0.13–0.21 | *Crangon crangon* and *Palaemon argentinus* above |
| Share of the body in a shell | 0.03 | 0.01–0.08 | Choice. Krill 2.6 to 4.4% of the dry mass, with 1.1 to 1.8% of the N; *Metapenaeus dobsoni* 7.9%, with a tenth of the N per gram; *Crangon crangon* 17% with its lime |
| Days until half has fallen apart | 7 | 4–14 | Choice. Shells of midge larvae last a day to a week, the cuticle of a mantis shrimp goes mostly in the second week |

No source gives any of these for *Neocaridina* or *Caridina*. A shell is one stuff here. A real one loses its soft parts first and its chitin last.

## Failed molts

What decides whether a molt succeeds is unchanged: minerals, condition, store, steady water and temperature, for the whole stage. A failed one now concerns those that shed that night.
The small shed more often than their stage used to, so the chance to die of one failure goes with the days since the last. Over a month it stays the same.

Some shed on most nights, so a warning for each failure would come nearly every day. It comes at once with a new cause, and again for the same ones after the days between two molts of the young, 14 for *Neocaridina* and 12 to 15 for *Caridina* as shipped.

Survivors of 40 in soft water, before → now, means of 16 seeds:

| | Day 28 | Day 84 | Day 182 | Day 364 |
|---|---:|---:|---:|---:|
| Grown, Ca 10 and Mg 2 mg/L | 35.4 → 35.0 | 27.1 → 26.6 | 17.5 → 16.6 | 6.9 → 6.5 |
| Grown, Ca 6 and Mg 1 | 34.5 → 33.9 | 24.7 → 24.9 | 16.1 → 14.3 | 5.2 → 5.4 |
| Hatchlings, Ca 10 and Mg 2 | 30.0 → 31.8 | 22.4 → 21.7 | 12.8 → 10.6 | 3.8 → 2.9 |
| Hatchlings, Ca 6 and Mg 1 | 28.0 → 30.3 | 13.9 → 16.0 | 4.2 → 5.0 | 0.4 → 0.5 |

## On the page

**What is drawn.** The body of the shrimp with an empty shell material, by sex and length, near where a shrimp of that length stands. [How it lies and fades](WEB.md) is told in the page's reference.
At most 12 are drawn beside those that fade out, the longest and freshest first, and none from a shrimp shorter than 35% of the grown length, about 1 cm here. Both are choices. Smaller ones are too small to see from in front of a tank, though they are most of all shells.

**Its look.** Keepers and guides describe a translucent, empty ghost, caught in the plants or drifting, split just behind the head, and dead shrimp as opaque and pink or red.
Red *Neocaridina* hold part of their colour in the shell, so theirs has a sixth of their tint. Those of *Caridina* are all but clear. No source measured either, so that is a choice.

**Getting out of it.** In *Palaemon varians* it takes seconds to minutes: the shell parts between carapace and tail, the front comes out first and upward, and a quick flick frees the tail. The page does this in ten seconds.
*Penaeus esculentus* then keeps still for 6 hours on average, and most do not feed that night. So does the shrimp here, for 6 hours of the tank. It lands about one body length back. Nobody jumps, and swimming stays as rare as it was.

| Choice of the page | What is known |
|---|---|
| All shed at midnight, when the engine's day turns | *Macrobrachium rosenbergii* and *Palaemon lamarrei* shed at night |
| At most three are watched in a night, and only on level, open ground | |
| At 1 hour a second the ten seconds stand for ten hours | It takes minutes |
| A strong flow pushes a shell up to two lengths | They are light enough to drift |

At faster speeds and after a skip the shell is simply there.

**What still looks wrong.** A shell does not float through the tank, and it does not gather with others in a calm corner. A shrimp that picks at one does not carry it off or tear it. It fades as a whole where a real one comes apart at the joints.

## Measures

A year of each starting tank with its usual filter, 16 seeds, 0.02 g of food a day and 25% new water a week. Means, before → now. One figure means that both are the same.

| | Medium Planted | Bee Tank | Sulawesi Tank | Nano Cycle | Warm Room |
|---|---:|---:|---:|---:|---:|
| Carbon of plants, g | 21.61 → 21.69 | 6.26 | 2.16 | 2.90 | 8.80 → 8.84 |
| Carbon of algae, g | 6.73 → 6.63 | 1.75 → 1.74 | 6.39 → 6.38 | 2.51 | 5.63 → 5.57 |
| Stems, g | 12.05 → 12.10 | | 1.61 | 1.77 | 6.06 → 6.09 |
| Rosettes, g | 5.41 → 5.42 | 10.26 | | | |
| Front pane day 30, g/m² | 0.66 | 0.52 | 0.76 | 1.28 | 1.38 |
| Front pane day 90 | 0.76 → 0.75 | 0.73 → 0.72 | 3.29 | 3.29 | 3.39 → 3.34 |
| Front pane day 180 | 1.13 → 1.11 | 0.64 → 0.62 | 3.75 | 3.50 | 2.26 → 2.20 |
| Front pane day 365 | 0.80 → 0.81 | 0.51 → 0.53 | 1.37 → 1.35 | 3.50 | 1.36 → 1.40 |
| Lowest and highest pH | 7.26, 8.74 | 6.04, 6.54 | 7.98, 8.64 | 6.97, 8.64 | 7.46, 8.71 |
| Lowest oxygen, mg/L | 8.03 | 8.67 | 7.77 | 8.29 | 7.55 |
| TAN, mg N/L | 0.031 | 0.036 | 0.024 | 0.021 | 0.029 |
| Nitrite, mg N/L | 0.047 | 0.065 → 0.066 | 0.043 → 0.042 | 0.054 | 0.052 → 0.053 |
| Nitrate, mg N/L | 6.21 → 6.19 | 2.23 → 2.24 | 2.17 | 6.67 | 7.55 |
| Shrimp alive | 229 → 221 | 183 → 182 | 504 → 526 | none | 72 → 69 |
| of them adults | 21 → 23 | 19 → 21 | 127 → 128 | | 22 |
| sub-adults | 12 → 8 | 5 → 1 | 29 → 27 | | 5 |
| juveniles | 196 → 190 | 159 → 160 | 347 → 371 | | 45 → 43 |

The Nano Cycle has no shrimp in this run, so nothing moves. Day 365 unless a day is named.

**Why the rest moved, and against which source:**

- **Nothing in the water moved by more than its scatter.** What a colony sheds is a few hundredths of what it eats, and most of that is eaten or rots within two weeks.
- **Algae of Medium Planted, −1.5%,** twice its scatter. Shrimp eat a little more to pay for their shells. Its plants gained 0.4%, as they do when algae leave them more. No source is that fine.
- **The number of shrimp,** −4% to +4%, scatters by 3 to 10%.
- **Sub-adults in Medium Planted and the Bee Tank** are a few heads on a wave of young. Their means scatter by 40%. Adults of the Bee Tank, +10%, are 1.6 times their scatter.
- **Panes** moved by up to 3%, none by more than one and a half times its scatter.

### Shells

Shed in a day, the mean of the ten days before, and lying in the tank until a twentieth is left of each. Here ten shrimp came to the Nano Cycle on day 21.

| | Day 30: grown, sub-adult, young a day | lying | Day 365: a day | lying |
|---|---:|---:|---:|---:|
| Medium Planted | 0.4, 0, 2.2 | 11, 0, 22 | 0.9, 0.4, 42 | 9, 4, 420 |
| Bee Tank | 0.4, 0, 0 | 11, 0, 0 | 0.8, 0.1, 34 | 8, 0.5, 341 |
| Sulawesi Tank | 0.3, 0, 0 | 9, 0, 0 | 4.7, 1.4, 44 | 47, 14, 442 |
| Nano Cycle | 0.3, 0, 0 | 3, 0, 0 | 0.5, 0.1, 9 | 5, 1, 90 |
| Warm Room | 0.1, 0, 0 | 3, 0, 0 | 0.5, 0.1, 4 | 5, 1.5, 41 |

Most of the young ones are from shrimp of a few millimetres, too small to be drawn. No keeper was found who counted shells.

### Figures that moved elsewhere

None of the 67 ratings of the calibration changed. Ten of its observations and eight study reports moved.

| Figure | Before | Now | Why | Against its source |
|---|---:|---:|---|---|
| Peak TAN of the cycling study | 0.432 | 0.431 | Part of the food is in shells while the tank cycles | No source |
| Peak nitrite of the reference tank | 0.0889 | 0.0883 | The same | No source |
| Survival over the husbandry study, first plan | 0.346 | 0.344 | The colony's own scatter, 0.05 | No source |
| Survival in the acclimation study, hardest case | 0.49 | 0.51 | The same, 0.06 | No source |

### Time

| | Medium | Bee | Sulawesi | Nano | Warm |
|---|---:|---:|---:|---:|---:|
| Instructions for a year | +3.4% | +3.1% | +2.4% | 0.0% | +1.0% |

A frame on a graphics card, without a shell → with twelve, the most that are drawn:

| | Whole tank | Close to the shells |
|---|---:|---:|
| 1440x860 | 4.53 → 4.66 ms | 5.58 → 6.14 ms |
| 412x915 | 2.83 → 2.94 ms | 1.97 → 2.19 ms |

## Saves

Save files have schema 29. Files of schema 19 to 28 load. Nobody knew when each shrimp of an older file had shed last, so its broods are spread over all days between two molts and no wave comes on the first night. They start without shells.
A shell of nobody, one with nothing left or more than was shed, and a count of molts outside its range are refused. `inter_molt_timer_days`, `molt_readiness` and the timers of the stages are gone. The log no longer gets an event for a molt that succeeded, as there would be one each night. Those in older files stay.

## Sources

All were read as excerpts of a search only, none in full.

- Time between molts: a conference abstract on *Neocaridina davidi* at 23 °C; keepers' guides; Saathoff, dissertation, Hamburg, on *Crangon crangon*; a study of young *Palaemon argentinus*.
- What a shell weighs and holds: *Crangon crangon*, *Metapenaeus dobsoni*, *Euphausia superba* and *Thysanoessa*.
- How it falls apart: shells of midge larvae in water, and the cuticle of a mantis shrimp.
- That shrimp eat them: keepers' guides, and "Exuviae eating: a nitrogen meal?".
- Getting out of it: a study of molting in *Palaemon varians*, first at bioRxiv 2024.08.23.609361; keeping still and not feeding in *Penaeus esculentus*; the time of night in *Macrobrachium rosenbergii* and *Palaemon lamarrei*.
- Its look: keepers' guides that tell shells from dead shrimp. No photograph was opened, only what the excerpts say of them.
