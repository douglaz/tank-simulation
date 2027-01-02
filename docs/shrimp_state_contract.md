# Shrimp state contract

A tank models one shrimp species in juvenile, sub-adult and adult cohorts.
Species identity and materialized parameters persist in the [save](API.md#save-compatibility). Each stage stores its count, condition,
reserve and `ages`: its broods, each with a count, the days of the stage it has behind it, the body
that each of them has grown since the stage began and its `molts`. The stores are parts of the reserve. An adult has the days since it matured, and grows on to the full
body of its species. An egg cohort stores the number of females carrying
clutches at a given incubation progress. Until they hatch, the eggs are part of the adult reserve.

## Feeding and development

Each brood eats [by the body it has](REALISM_M27.md#food-by-the-body-they-have): what a grown shrimp of its size would, and beside it
what builds the body of the next stage in the days of the profile. The
demand of an adult follows its wet mass to the power 0.72, relative to an adult
Neocaridina, so an Amano wants 3.5 times as much and a Harlequin a seventh.
The reserve a molt needs per gram, the pace at which condition changes and the
daily chance to die of hunger follow the metabolic rate per gram, mass to the
power −0.28. See [M19 food by size](REALISM_M19.md#food-by-size).
Shrimp eat food that was given within the hour, up to a day's appetite [in any 24 hours](REALISM_M37.md), which `animal.given_by_hour` keeps, and at midnight periphyton, fine detritus and empty shells for what is left of their appetite.
The largest take given food first. What is found is shared [by mass](REALISM_M29.md#who-finds-film), so where it is short the small go hungry first. `animal.fed` holds the shares of the full appetite
that given and found food met in the last days. Respiratory oxygen
limits assimilation. The meal of midnight is digested by the next ([mass flow](MASS_FLOW.md#6-consumers-partition-ingested-food)):
until then `animal.digesting` holds it for all stages together. Of the food that was given `animal.digesting_given` holds what is not digested yet. While that is above 0.001 mg C a fifth of it goes each hour, [whatever the hour](REALISM_M36.md); at or below this cutoff all of it goes in the next.
Crumbs that join so small a rest can take it above the cutoff again, and then a fifth of both goes each hour. In a save up to schema 30 the given food is part of `animal.digesting` and goes by midnight. The retained material enters each stage's reserve as
an explicit nitrogen, carbon and phosphorus vector. When juveniles or
sub-adults advance, the source reserve funds their body mass increase.
A brood advances once it has lived the days of its stage and stored that increase, and keeps what it stored beyond as its own store in the next stage.
Adults that die or are taken out take their share of the females that carry eggs along, each with her clutch, so the reserve always pays for the clutches that stay.
A brood that finds less than what keeps its weight, 0.3 of its upkeep, [dies of hunger](REALISM_M27.md#hunger) over time, the small first.
Each profile supplies wet mass per stage for stock, growth, mortality, oxygen
demand and the N/C/P ledger. Neocaridina uses 0.0002 g for a hatchling, 0.024 g
for a new sub-adult, 0.05 g for one that has just matured and 0.12 g for a full-grown adult. All weigh that and what they have grown since,
[up to the full body](REALISM_M29.md#growth-after-maturity). What an adult has beyond it eats and breathes nothing.
The base chance to die is that of a full-grown shrimp of the species. It rises [for all that weigh less](REALISM_M32.md#the-cardinals), up to that of a hatchling, which goes by its mass to the power −0.43 whatever the species, and with [age after maturity](REALISM_M29.md#old-age).
Shrimp under 5 mm are also [lost in a crowd of grown ones](REALISM_M50.md#hatchlings-lost-in-a-crowd), by `hatchling_loss_cm2_per_day` and the surface that has no leaves.
Crowding is the wet mass of the colony over that of one adult Neocaridina.

## Molting and reproduction

Each shrimp sheds its shell [on a day of its own](REALISM_M31.md#who-sheds-when). The profile gives the days between two molts at
the end of each stage, 14, 21 and 28 for *Neocaridina* as shipped. In between they go with the size of the body, so a hatchling sheds every
four days. Cold lengthens them, and so does heat [beyond `high_temp_repro_penalty_full_c`](REALISM_M39.md#warm-water). [The days of a stage](REALISM_M42.md) go the same way. `molts` counts those behind a brood, whose shrimp stand in a row around that mean,
spread over a whole interval after four of them. Shrimp in no brood get one that is spread like that. Those that shed are counted among the adults without eggs, as far as there are any.
Minerals, stage condition, reserve, chemistry stability and
thermal stress affect the molt score, which is that of the stage. A failed molt may kill those that shed on that day, by the days since their last one,
and holds a population-wide stress floor while failures remain
outstanding. A critical hardness deficit can force failure even at high
condition.

The store of a shrimp pays what builds 3% of its body for each [shell](REALISM_M31.md#a-shell-is-matter), or what it has if that is less. `shells` of a stage holds those
that lie in the tank, one entry for each night: how many, the midnights since, the mean body of those that shed them, what they held and the share of it that is left.
Half of a shell falls into fine detritus in a week, and shrimp that find too little film pick at shells as they do at crumbs. The minerals of a shell are not modeled: water hardness is a signal, and no molt takes from it.

Juveniles grow faster in warm water where the profile has [`juvenile_days_at_c`](REALISM_M53.md). `juvenile_pace` holds how much, by the water of the last midnight.

Each stage is in the condition of its own food and of the water that all share. Hunger alone takes condition to 0.5
at the lowest, and only below that does bad condition kill.

Adult condition, food and the other applicable limiting factors govern
spawning readiness. Incubating clutches use a separate set of water and
temperature factors. Where the profile has `no_hatch_from_c`, no egg hatches from there on and [none is laid](REALISM_M43.md#the-rule) from
`high_temp_repro_penalty_full_c` on; without it a twentieth of both is left. `high_temp_repro_shoulder` is what is left at `high_temp_repro_penalty_start_c`, a half where
the profile does not name it. With it [heat spoils a clutch by the water in which it was laid](REALISM_M44.md#the-rule), which `ripened_c` of the clutch holds, and otherwise, as in
older saves, by the water in which it hatches. Cold always counts on the day of hatching. `progress_days` of a clutch grow by one a night, and with `egg_days_at_c` faster in water
warmer than its first temperature and slower in colder. At `egg_duration_days` it hatches. That is 21 for Neocaridina, at 24 °C. A clutch
of a full-grown female has 25 eggs. A smaller one carries fewer, by her body. A clutch keeps the eggs that it was laid with. Females are half of the adults, and their half of the adult reserve must hold the body
N/C/P of the eggs that they carry and of those that they lay; otherwise they wait. They lay [on the night of a molt](REALISM_M39.md): half of the adults that shed and lived are females, and
of an odd one a coin decides. `spawn_progress_accum` counts those that are ready and wait for their molt, never more than carry nothing. On a day when the colony eats nothing the count stays as it is, over that limit too, unless no female is free of eggs: then it is zero. Crowding slows how they become ready and caps how many stay so. They also lay only as far as [their food](REALISM_M29.md#eggs) reaches beyond what keeps their weight. The
reserve pays when the eggs hatch, are dropped or fail. Lost eggs become fine detritus.

Hourly pH and KH distance from the species band accumulates over the day.
That exposure lowers condition, molt success and hatching gradually. It is
separate from the acute ionic-acclimation model. Neocaridina retains inactive
pH and KH limits. The same species bands drive setup suitability messages.

Salt-dependent species hatch into a separate two-day larval cohort. Hatching
pays the larval body cost from the adult reserve. Larvae expire after two
daily updates, emitting `ShrimpLarvaeDied` and transferring their N/C/P to
fine detritus. Freshwater-developing species recruit directly into the
juvenile cohort.

See [mass flow](MASS_FLOW.md#9-mortality-hatch-and-stage-transitions) for the
ledger, [provenance](PROVENANCE_STATUS.md#shrimp-biology-shrimpneocaridina_daviditoml)
for parameter evidence, and the [API reference](API.md) for save compatibility.
The [original cohort design](history/shrimp_cohort_design.md) preserves the
earlier implementation proposal.
