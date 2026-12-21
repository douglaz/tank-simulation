# M5 calibration changes

Compare the default release runs on the same seeds, starting at `8c78f4a`.
Each successive column adds one change. All scenario, checkpoint and field
ratings and all bounds are identical. The [method](../REALISM_M5.md) describes the trials.

The oxygen change alters exchange directly. DO enters microbial rates,
substrate penetration and animal stress. The resulting shifts in nitrogen
flux change DIC and alkalinity, hence pH and the CO₂ available to producers.
The table includes every changed numeric checkpoint. The scenario notes
identify the pathway and include the rounded summary readings for comparison.

## Fishless cycling timeline

Ammonia oxidation competes for DO and consumes alkalinity. Nitrite oxidation also draws DO. These rates shift the peaks and microbial growth.

- **Original** week8: TAN=0.007 NO2=0.087 NO3=17.273 pH=8.198 maturity=0.067, TAN peak day 9, nitrite peak day 28
- **Oxygen** week8: TAN=0.007 NO2=0.087 NO3=17.273 pH=8.198 maturity=0.067, TAN peak day 9, nitrite peak day 28

| Checkpoint | Reading | Original | + Oxygen |
|---|---|---:|---:|
| week_2 | ph | 8.1824233646638 | 8.182473422976175 |
| week_2 | tan_mg_n_per_l | 0.21290040041488947 | 0.2129598564320428 |
| week_2 | nitrite_mg_n_per_l | 1.8613086258337703 | 1.8609309656614668 |
| week_2 | nitrate_mg_n_per_l | 8.15763429806759 | 8.157574150322512 |
| week_2 | do_mg_l | 8.308500695521289 | 8.281467429659427 |
| week_4 | ph | 8.12492521542584 | 8.124922041291153 |
| week_4 | tan_mg_n_per_l | 0.054847252134338484 | 0.05487356695050457 |
| week_4 | nitrite_mg_n_per_l | 4.390835508109916 | 4.392198713949814 |
| week_4 | nitrate_mg_n_per_l | 9.498066980144932 | 9.49653331956416 |
| week_4 | do_mg_l | 8.296199481402953 | 8.260785717870633 |
| week_6 | ph | 8.096392141601747 | 8.096405568378088 |
| week_6 | tan_mg_n_per_l | 0.0330561247405533 | 0.03307216364034105 |
| week_6 | nitrite_mg_n_per_l | 0.12760245003771561 | 0.1280037918291362 |
| week_6 | nitrate_mg_n_per_l | 15.840939280931028 | 15.840485764433334 |
| week_6 | do_mg_l | 8.291770669617412 | 8.252480172508763 |
| week_8 | ph | 8.197968342721337 | 8.197987380378839 |
| week_8 | tan_mg_n_per_l | 0.006696368466757869 | 0.00670824513320609 |
| week_8 | nitrite_mg_n_per_l | 0.0873878194944491 | 0.08743339198261905 |
| week_8 | nitrate_mg_n_per_l | 17.272938572586536 | 17.272889291217133 |
| week_8 | do_mg_l | 8.354719309355255 | 8.322361012528495 |

## Aeration effects (DO + pH)

The two setups exchange oxygen at different rates. Oxygen-limited decomposition changes respiratory carbon supply and pH.

- **Original** aerated: DO=8.45 pH=8.289 | passive: DO=0.22 pH=6.603 | DO_gap=8.23 pH_gap=1.686
- **Oxygen** aerated: DO=8.42 pH=8.289 | passive: DO=0.21 pH=6.605 | DO_gap=8.21 pH_gap=1.684

| Checkpoint | Reading | Original | + Oxygen |
|---|---|---:|---:|
| comparison_24h | aerated_do_mg_l | 8.447412943530418 | 8.42449429367691 |
| comparison_24h | passive_do_mg_l | 0.2158135124730379 | 0.21203126088821317 |
| comparison_24h | do_gap_mg_l | 8.231599431057381 | 8.212463032788696 |
| comparison_24h | aerated_ph | 8.289293608111638 | 8.289281912499344 |
| comparison_24h | passive_ph | 6.602837334488505 | 6.605050546596059 |
| comparison_24h | ph_gap | 1.6864562736231328 | 1.684231365903285 |

## Day/night pH swing

With the same lighting, microbial turnover shifts free CO₂ at the lit and dark samples.

- **Original** light_max_pH=8.976 dark_min_pH=7.592 swing=1.385 (samples: light=2, dark=2)
- **Oxygen** light_max_pH=8.976 dark_min_pH=7.592 swing=1.385 (samples: light=2, dark=2)

## Source-water differentiation

The source-water equilibrium calculation is unchanged.

- **Original** hard_shrimp: pH=7.644 | ro_like: pH=6.244 | gap=1.400
- **Oxygen** hard_shrimp: pH=7.644 | ro_like: pH=6.244 | gap=1.400

## Shrimp breeding thermal window

Changed water chemistry feeds into condition and reproductive readiness.

- **Original** cool: pop=260 cycles=10 juv=240 sub=9 readiness=0.936 | warm: pop=60 juv=49 sub=1 readiness=0.231
- **Oxygen** cool: pop=260 cycles=10 juv=240 sub=9 readiness=0.936 | warm: pop=60 juv=49 sub=1 readiness=0.231

| Checkpoint | Reading | Original | + Oxygen |
|---|---|---:|---:|
| day_60 | cool_minus_warm_readiness | 0.7049903174888269 | 0.7049761511666478 |

## Algae-plant competition

Changed nutrient and carbon availability affects the competition for growth.

- **Original** plants: 8.00g->1.71g health: 0.800->0.000 | algae: 2.500g->5.534g nuisance: 0.100->1.000
- **Oxygen** plants: 8.00g->1.71g health: 0.800->0.000 | algae: 2.500g->5.534g nuisance: 0.100->1.000

| Checkpoint | Reading | Original | + Oxygen |
|---|---|---:|---:|
| day_90 | algae_fraction_of_initial | 2.213470983844768 | 2.2134552467310167 |
| day_90 | plant_biomass_multiplier | 0.2140784817395064 | 0.21407846872642408 |

## Nitrate removal (denitrification)

DO and organic supply shift the suboxic volume and nitrate reduction. Export and the between-tank difference respond together.

- **Original** planted: NO3=1.30 N2_export=99.72mg_N denitrifier_act=0.224 | bare: NO3=1.31 N2_export=0.00mg_N
- **Oxygen** planted: NO3=1.30 N2_export=99.79mg_N denitrifier_act=0.224 | bare: NO3=1.31 N2_export=0.00mg_N

| Checkpoint | Reading | Original | + Oxygen |
|---|---|---:|---:|
| day_120 | bare_minus_planted_no3_mg_n_per_l | 0.012783160877837041 | 0.012797376264401361 |
| day_120 | planted_n2_export_mg_n | 99.71738783125114 | 99.79090448622088 |

## Stocking density crash

Heavy feeding amplifies oxygen-dependent mineralization and nitrification. Buffer depletion eventually holds pH at its floor.

- **Original** initial=20, final=0, TAN=123.14, NO2=179.15, pH=5.500
- **Oxygen** initial=20, final=0, TAN=123.14, NO2=179.15, pH=5.500

| Checkpoint | Reading | Original | + Oxygen |
|---|---|---:|---:|
| week_1 | ph | 7.997364755168729 | 7.997439535972942 |
| week_1 | tan_mg_n_per_l | 6.3919447172156065 | 6.38945156570834 |
| week_2 | ph | 7.6306685749318826 | 7.634128757425994 |
| week_2 | tan_mg_n_per_l | 9.523357713526627 | 9.56032219759991 |
| week_4 | tan_mg_n_per_l | 7.653684848377552 | 7.426580050490838 |
| week_8 | tan_mg_n_per_l | 123.13936997864077 | 123.13768759330904 |
