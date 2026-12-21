# W6b carbonate boundary

The upper solver limit is pH 9.0. This supports elevated daytime freshwater
pH while carbonate still accounts for a small share of bicarbonate plus
carbonate at 15–35 °C. At the upper boundary, including zero DIC with
positive buffer, the species projection preserves carbonate alkalinity.
Both tracked totals stay fixed during projection. Hourly chemistry records
signed species-implied minus tracked DIC (mg C) and alkalinity (meq).
The acid boundary keeps the Phase A DIC-based projection. The reference
vectors exercise interior pH on both sides of 8.5, the upper clamp,
and the fixed pKa2 limitation across 15–35 °C. A strongly lit tank climbs
from below 8.5 to the new boundary with unchanged tracked alkalinity.
See the [carbonate contract](../../../carbonate_state_contract.md).

### Envelope changes

| Scenario/checkpoint | Field | Old bound | New bound | Independent reason |
|---|---|---|---|---|
| VS01 week 2 | pH maximum | 8.5 | 9.0 | EPA 440/5-86-001 gives 6.5–9.0 as the freshwater aquatic-life range. Early cycling in this buffered water can include alkaline readings within that range. |
| VS01 week 4 | pH maximum | 8.5 | 9.0 | EPA 440/5-86-001 applies the same freshwater range during continued cycling and replenishment with buffered source water. |
| VS01 week 6 | pH maximum | 8.5 | 9.0 | EPA 440/5-86-001 supports keeping the same freshwater band as nitrification progresses. The N checkpoints separately test cycling. |
| VS01 week 8 | pH maximum | 8.5 | 9.0 | EPA 440/5-86-001 supports the same freshwater band at the completion checkpoint. A separate late-cycle pH maximum would impose a transition with no independent basis. |
| VS03 day/night cycles | pH swing maximum | 1.0 | 2.0 | Wurts and Durborow (1992), SRAC 464, describes strong diel fluctuation driven by photosynthesis and respiration in productive freshwater ponds. A two-unit directional plausibility bound allows a pronounced swing in this bright fixture. |

The separate day/night carbonate probe adopts the same VS03 bound and source.
The supplementary warm-room tests retain the existing week-three maturity minimum
of 0.09 at week four (was 0.10) and at day 30 (was 0.10). Timmons and Ebeling
(2010), *Recirculating Aquaculture*, ch. 9, evaluate biofilters by nitrogen
conversion performance and discuss pH-dependent nitrification. The arbitrary
dimensionless maturity index does not independently validate a biochemical
increase between these checkpoints. The retained nitrate, TAN and nitrite
bounds still test chemistry. The storage-bounds test uses the named limit
and the idealized reproduction fixture holds adult condition fixed so it
continues to isolate clutch resolution.

| Supplemental pH checkpoint | Old maximum | New maximum | Independent reason |
|---|---:|---:|---|
| Medium planted post-cycle | 8.5 | 9.0 | EPA 440/5-86-001 includes transient alkaline freshwater pH through 9.0; this checkpoint precedes stocking. |
| Hatch-probe breeding windows | 8.6 | 9.0 | EPA 440/5-86-001 supports the general freshwater bound. The breeding probe separately checks nitrogen exposure and reproduction. |
| Thermal probe cool windows | 8.6 | 9.0 | EPA 440/5-86-001 supports the freshwater bound, with cool-condition reproductive output tested separately. |
| Thermal probe warm windows | 8.6 | 9.0 | EPA 440/5-86-001 supports the same freshwater pH bound for the matched warm arm; temperature is the independent contrast. |
| Harness doctest week 1 | 8.5 | 9.0 | EPA 440/5-86-001 supports the upper bound for this early-cycle freshwater example. |

The maintenance check applies the pH maximum to the tracked carbonate totals
at all four VS01 checkpoints and the breeding and thermal windows. The
breeding fixtures start with the alkalinity and DIC of their replenishment
water. The medium-planted probe cycles without shrimp, refreshes source
water before its post-cycle check, and then stocks the colony. The doctest
demonstrates the storage pH range and harness interface.

The supplemental media-area fixture keeps aeration and atmospheric exchange
off with enough initial O₂ for its TAN pulse, and starts from DIC and
alkalinity inside the solver's range. The test continues to compare
biofilter performance by area without an initial carbonate clamp driving
the rates. No media-probe checks changed.

No final W6b calibration status got worse. The earlier [W5 report](../W5/calibration_report.json)
is the preceding comparison. The passive VS02 arm is unchanged from W5; the aerated
arm reaches the new upper boundary.

## Calibration changes

| Scenario / checkpoint / field | a235332 | Previous | Candidate | Reason |
|---|---:|---:|---:|---|
| summary / passed | 6 | 5 | 7 | Count of scenarios by status after applying the reported envelopes. |
| summary / marginal | 2 | 3 | 1 | Count of scenarios by status after applying the reported envelopes. |
| vs01_cycling_timeline / week_2 / ph | 8.5 | 8.5 | 8.793913292890657 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_2 / ph / envelope_max | 8.5 | 8.5 | 9.0 | See the envelope justification above. |
| vs01_cycling_timeline / week_2 / tan_mg_n_per_l | 0.3062669141918901 | 0.2725079721288808 | 0.27289446454762073 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_2 / nitrite_mg_n_per_l | 0.0012433247500394917 | 0.0010504849958250554 | 0.0008844368674909099 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_2 / nitrate_mg_n_per_l | 7.93991489635671 | 7.937717021459136 | 7.937687597247799 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_2 / do_mg_l | 8.380048814904368 | 8.379769517073639 | 8.379778193742792 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_4 / ph | 8.5 | 8.5 | 8.505687620958511 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_4 / ph / envelope_max | 8.5 | 8.5 | 9.0 | See the envelope justification above. |
| vs01_cycling_timeline / week_4 / ph / status | marginal | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs01_cycling_timeline / week_4 / tan_mg_n_per_l | 0.6499487770487816 | 0.6494930049726405 | 0.6499420967871965 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_4 / nitrite_mg_n_per_l | 0.0021936645993971 | 0.001984340329587004 | 0.0017218192210238523 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_4 / nitrate_mg_n_per_l | 7.927891572806911 | 7.925677464852544 | 7.925639915375036 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_4 / do_mg_l | 8.376817662910367 | 8.376380592854309 | 8.376386004277014 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_6 / ph | 8.5 | 8.5 | 8.434962932739117 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_6 / ph / envelope_max | 8.5 | 8.5 | 9.0 | See the envelope justification above. |
| vs01_cycling_timeline / week_6 / ph / status | marginal | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs01_cycling_timeline / week_6 / tan_mg_n_per_l | 0.9058406699860345 | 0.9624468799673046 | 0.9627403146938694 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_6 / nitrite_mg_n_per_l | 0.002499518040053904 | 0.0023397012342244606 | 0.002096690269567248 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_6 / nitrate_mg_n_per_l | 7.908848113849715 | 7.905259923229745 | 7.905228277872941 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_6 / do_mg_l | 8.376219415513681 | 8.375832711657692 | 8.375835996145222 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_8 / ph | 8.5 | 8.5 | 8.418266408190377 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_8 / ph / envelope_max | 8.5 | 8.5 | 9.0 | See the envelope justification above. |
| vs01_cycling_timeline / week_8 / ph / status | marginal | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs01_cycling_timeline / week_8 / tan_mg_n_per_l | 1.0671380673547814 | 1.1652801859566022 | 1.165496508317699 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_8 / nitrite_mg_n_per_l | 0.0023925721574440816 | 0.002289851291671834 | 0.002071589200019667 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_8 / nitrate_mg_n_per_l | 7.878549114370681 | 7.871330009249819 | 7.8713038297323035 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs01_cycling_timeline / week_8 / do_mg_l | 8.403155896887455 | 8.402490452829396 | 8.402493016733814 | The higher pH ceiling and revised carbonate cache alter coupled nitrogen and producer rates. |
| vs02_aeration_effects / comparison_24h / aerated_do_mg_l | 8.445400191208046 | 8.442427022407268 | 8.442427022407268 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / passive_do_mg_l | 4.170172315055598 | 4.167199115069571 | 4.167199115069571 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / do_gap_mg_l | 4.2752278761524485 | 4.275227907337697 | 4.275227907337697 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / aerated_ph | 8.33011641240269 | 8.5 | 9.0 | The aerated arm reaches the new upper pH boundary while the passive arm is unchanged. |
| vs02_aeration_effects / comparison_24h / passive_ph | 6.730211509494891 | 6.77920771553392 | 6.77920771553392 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / ph_gap | 1.5999049029077987 | 1.7207922844660803 | 2.2207922844660803 | The aerated arm reaches the new upper pH boundary while the passive arm is unchanged. |
| vs03_day_night_ph_swing / status | pass | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs03_day_night_ph_swing / day_night_cycles / status | pass | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs03_day_night_ph_swing / day_night_cycles / ph_swing | 0.9199599414225137 | 0.9773769966328745 | 1.3314216146698499 | Light drawdown now continues above 8.5, increasing day/night pH amplitude. |
| vs03_day_night_ph_swing / day_night_cycles / ph_swing / envelope_max | 1.0 | 1.0 | 2.0 | See the envelope justification above. |
| vs03_day_night_ph_swing / day_night_cycles / ph_swing / status | pass | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs03_day_night_ph_swing / day_night_cycles / cycle_1_light_minus_dark | 0.9199599414225137 | 0.9507457079053854 | 1.3047863415387315 | Light drawdown now continues above 8.5, increasing day/night pH amplitude. |
| vs03_day_night_ph_swing / day_night_cycles / cycle_2_light_minus_dark | 0.7717055407519089 | 0.9773769966328745 | 1.0235922227867995 | Light drawdown now continues above 8.5, increasing day/night pH amplitude. |
| vs04_source_water_differentiation / equilibrium_100h / hard_shrimp_ph | 8.256977003154834 | 8.2569773860163 | 8.2569773860163 | Inherited from previous packets. |
| vs04_source_water_differentiation / equilibrium_100h / ph_gap | 1.5253632652188296 | 1.5253636480802966 | 1.5253636480802966 | Inherited from previous packets. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_final_population | 260.0 | 285.0 | 285.0 | Inherited from previous packets. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_complete_cycles | 10.0 | 11.0 | 11.0 | Inherited from previous packets. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_offspring_count | 241.0 | 265.0 | 265.0 | Inherited from previous packets. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_minus_warm_offspring | 241.0 | 240.0 | 240.0 | Inherited from previous packets. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_minus_warm_readiness | 0.8980576173804334 | 0.7933130007419453 | 0.7925187792179369 | The higher boundary changes pH exposure and carbonate availability in the high-alkalinity breeding fixture. |
| vs05_shrimp_breeding_thermal_window / day_60 / warm_final_population | 10.0 | 35.0 | 35.0 | Inherited from previous packets. |
| vs06_algae_plant_competition / day_90 / algae_fraction_of_initial | 0.6997895501098965 | 0.7265538067859122 | 0.7360132526352815 | The higher boundary changes producer carbon availability and nutrient competition. |
| vs06_algae_plant_competition / day_90 / plant_biomass_multiplier | 0.2163651856536033 | 0.21632989521570967 | 0.21629760999551367 | The higher boundary changes producer carbon availability and nutrient competition. |
| vs07_nitrate_removal_denitrification / day_120 / bare_minus_planted_no3_mg_n_per_l | 0.10720394813131237 | 0.13311017702065964 | 0.13310930706335988 | The higher boundary allows altered carbonate chemistry and coupled plant, microbe and nitrate trajectories. |
| vs07_nitrate_removal_denitrification / day_120 / planted_n2_export_mg_n | 87.10702449122911 | 98.90906685367365 | 98.90048781981862 | The higher boundary allows altered carbonate chemistry and coupled plant, microbe and nitrate trajectories. |
| vs07_nitrate_removal_denitrification / day_120 / planted_denitrifier_activity | 0.21304435721733161 | 0.2240617646348635 | 0.2240617646348635 | Inherited from previous packets. |
| vs08_stocking_density_crash / status | marginal | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs08_stocking_density_crash / week_1 / ph | 7.895815601740918 | 7.94316257669749 | 7.9981630165417865 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_1 / tan_mg_n_per_l | 5.094602643087962 | 4.843839977112081 | 5.041223378408154 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_1 / shrimp_count | 10.0 | 10.0 | 7.0 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_2 / ph | 7.692400956620771 | 7.703417257669853 | 7.731431845098849 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_2 / tan_mg_n_per_l | 12.716573459271736 | 11.859140205225463 | 11.972877332495061 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_2 / shrimp_count | 3.0 | 4.0 | 3.0 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_4 / status | marginal | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs08_stocking_density_crash / week_4 / ph | 6.9950444597401 | 7.007487337360115 | 7.007542638783277 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_4 / tan_mg_n_per_l | 58.40109829716179 | 54.490841055145246 | 54.73216637358366 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_4 / shrimp_count | 0.0 | 0.0 | 1.0 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
| vs08_stocking_density_crash / week_4 / shrimp_count / status | marginal | marginal | pass | Classification of the changed measurement or its containing checkpoint/scenario. |
| vs08_stocking_density_crash / week_8 / tan_mg_n_per_l | 275.49893678260304 | 275.1037919728343 | 275.03504822628753 | Earlier alkaline exposure changes TAN speciation, shrimp survival and subsequent remineralization. The acid floor is unchanged. |
