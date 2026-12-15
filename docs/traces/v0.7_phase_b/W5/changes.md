# W5 reproduction aggregation

Condition, readiness and hatch each use the minimum of their normalized inputs.
For adult condition the existing accumulated stress term is subtracted once
after aggregation. Adult condition enters reproduction only in the readiness
target. The former clutch-condition thresholds are reused there as the
half-support and full-support points, with linear interpolation from zero
condition to half support and then to full support. Existing parameter keys
are retained for saves and presets. Incubation uses direct environmental
factors, with the hatch baseline multiplied by the minimum of six values.
A successful hatch recruits the configured base clutch only when the whole
clutch is funded by the adult N/C/P reserve.

## Candidate comparison

Readiness uses eight factors; hatch uses six and a baseline probability of 0.70.
Both use a base clutch of 25. Three mildly reduced shared inputs are temperature,
TAN and nitrite at 0.80. For the single-floor case the temperature factor is
0.05 and other inputs are 1.0. Values are before rounding and cohort funding.

| Case | Minimum readiness | Minimum hatch | Minimum clutch | Geometric mean readiness | Geometric mean hatch | Geometric mean clutch |
|---|---:|---:|---:|---:|---:|---:|
| All best | 1.000000 | 0.700000 | 25 | 1.000000 | 0.700000 | 25 |
| Three mildly reduced | 0.800000 | 0.560000 | 25 | 0.919727 | 0.626099 | 25 |
| Temperature at floor | 0.050000 | 0.035000 | 25 | 0.687656 | 0.424874 | 25 |

The geometric mean gives the same optimum but dilutes one severe stress
through the root over all inputs. The limiting-factor minimum bounds the
response by the limiting input even with excellent food support or water
quality elsewhere. Temperature or oxygen can limit embryo success when adult
condition was adequate at spawning. The constraint models that distinction
without multiplying adult condition at every transition. It allows rare
successful clutches in the warm VS05 arm. VS05 retains a much higher offspring
count and readiness in the cool arm. The test ranges are directional checks,
not species-specific predictions of clutch success. Published thermal work
supports using a thermal limitation for reproduction and egg survival.
[Tropea, Stumpf and López Greco (2015)](https://doi.org/10.1371/journal.pone.0119468)

The single-purpose thermal tests isolate the temperature contrast from
molt-failure mortality and extreme initial dissolved organic loading. The
controlled hatch-pipeline fixture uses a smaller fixed clutch and spawn rate
to keep its intended modest colony size with the new aggregation. None of
the fixture or calibration envelope bounds changed.

All compared observations in shrimp-free scenarios VS01–VS04, VS06 and VS07
match [W4](../W4/calibration_report.json). The daily shrimp budget records
readiness target, hatch success probability and the configured clutch size at hatch resolution.

## Calibration changes

| Scenario / checkpoint / field | a235332 | Previous | Candidate | Reason |
|---|---:|---:|---:|---|
| summary / passed | 6 | 5 | 5 | Inherited from previous packets. |
| summary / marginal | 2 | 3 | 3 | Inherited from previous packets. |
| vs01_cycling_timeline / week_2 / tan_mg_n_per_l | 0.3062669141918901 | 0.2725079721288808 | 0.2725079721288808 | Inherited from previous packets. |
| vs01_cycling_timeline / week_2 / nitrite_mg_n_per_l | 0.0012433247500394917 | 0.0010504849958250554 | 0.0010504849958250554 | Inherited from previous packets. |
| vs01_cycling_timeline / week_2 / nitrate_mg_n_per_l | 7.93991489635671 | 7.937717021459136 | 7.937717021459136 | Inherited from previous packets. |
| vs01_cycling_timeline / week_2 / do_mg_l | 8.380048814904368 | 8.379769517073639 | 8.379769517073639 | Inherited from previous packets. |
| vs01_cycling_timeline / week_4 / tan_mg_n_per_l | 0.6499487770487816 | 0.6494930049726405 | 0.6494930049726405 | Inherited from previous packets. |
| vs01_cycling_timeline / week_4 / nitrite_mg_n_per_l | 0.0021936645993971 | 0.001984340329587004 | 0.001984340329587004 | Inherited from previous packets. |
| vs01_cycling_timeline / week_4 / nitrate_mg_n_per_l | 7.927891572806911 | 7.925677464852544 | 7.925677464852544 | Inherited from previous packets. |
| vs01_cycling_timeline / week_4 / do_mg_l | 8.376817662910367 | 8.376380592854309 | 8.376380592854309 | Inherited from previous packets. |
| vs01_cycling_timeline / week_6 / tan_mg_n_per_l | 0.9058406699860345 | 0.9624468799673046 | 0.9624468799673046 | Inherited from previous packets. |
| vs01_cycling_timeline / week_6 / nitrite_mg_n_per_l | 0.002499518040053904 | 0.0023397012342244606 | 0.0023397012342244606 | Inherited from previous packets. |
| vs01_cycling_timeline / week_6 / nitrate_mg_n_per_l | 7.908848113849715 | 7.905259923229745 | 7.905259923229745 | Inherited from previous packets. |
| vs01_cycling_timeline / week_6 / do_mg_l | 8.376219415513681 | 8.375832711657692 | 8.375832711657692 | Inherited from previous packets. |
| vs01_cycling_timeline / week_8 / tan_mg_n_per_l | 1.0671380673547814 | 1.1652801859566022 | 1.1652801859566022 | Inherited from previous packets. |
| vs01_cycling_timeline / week_8 / nitrite_mg_n_per_l | 0.0023925721574440816 | 0.002289851291671834 | 0.002289851291671834 | Inherited from previous packets. |
| vs01_cycling_timeline / week_8 / nitrate_mg_n_per_l | 7.878549114370681 | 7.871330009249819 | 7.871330009249819 | Inherited from previous packets. |
| vs01_cycling_timeline / week_8 / do_mg_l | 8.403155896887455 | 8.402490452829396 | 8.402490452829396 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / aerated_do_mg_l | 8.445400191208046 | 8.442427022407268 | 8.442427022407268 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / passive_do_mg_l | 4.170172315055598 | 4.167199115069571 | 4.167199115069571 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / do_gap_mg_l | 4.2752278761524485 | 4.275227907337697 | 4.275227907337697 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / aerated_ph | 8.33011641240269 | 8.5 | 8.5 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / passive_ph | 6.730211509494891 | 6.77920771553392 | 6.77920771553392 | Inherited from previous packets. |
| vs02_aeration_effects / comparison_24h / ph_gap | 1.5999049029077987 | 1.7207922844660803 | 1.7207922844660803 | Inherited from previous packets. |
| vs03_day_night_ph_swing / status | pass | marginal | marginal | Inherited from previous packets. |
| vs03_day_night_ph_swing / day_night_cycles / status | pass | marginal | marginal | Inherited from previous packets. |
| vs03_day_night_ph_swing / day_night_cycles / ph_swing | 0.9199599414225137 | 0.9773769966328745 | 0.9773769966328745 | Inherited from previous packets. |
| vs03_day_night_ph_swing / day_night_cycles / ph_swing / status | pass | marginal | marginal | Inherited from previous packets. |
| vs03_day_night_ph_swing / day_night_cycles / cycle_1_light_minus_dark | 0.9199599414225137 | 0.9507457079053854 | 0.9507457079053854 | Inherited from previous packets. |
| vs03_day_night_ph_swing / day_night_cycles / cycle_2_light_minus_dark | 0.7717055407519089 | 0.9773769966328745 | 0.9773769966328745 | Inherited from previous packets. |
| vs04_source_water_differentiation / equilibrium_100h / hard_shrimp_ph | 8.256977003154834 | 8.2569773860163 | 8.2569773860163 | Inherited from previous packets. |
| vs04_source_water_differentiation / equilibrium_100h / ph_gap | 1.5253632652188296 | 1.5253636480802966 | 1.5253636480802966 | Inherited from previous packets. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_final_population | 260.0 | 260.0 | 285.0 | Minimum-based stress aggregation changes adult readiness and hatch survival, and surviving clutches now have a fixed funded size. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_complete_cycles | 10.0 | 10.0 | 11.0 | Minimum-based stress aggregation changes adult readiness and hatch survival, and surviving clutches now have a fixed funded size. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_offspring_count | 241.0 | 241.0 | 265.0 | Minimum-based stress aggregation changes adult readiness and hatch survival, and surviving clutches now have a fixed funded size. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_minus_warm_offspring | 241.0 | 241.0 | 240.0 | Minimum-based stress aggregation changes adult readiness and hatch survival, and surviving clutches now have a fixed funded size. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_minus_warm_readiness | 0.8980576173804334 | 0.9059168486990309 | 0.7933130007419453 | Minimum-based stress aggregation changes adult readiness and hatch survival, and surviving clutches now have a fixed funded size. |
| vs05_shrimp_breeding_thermal_window / day_60 / warm_final_population | 10.0 | 10.0 | 35.0 | Minimum-based stress aggregation changes adult readiness and hatch survival, and surviving clutches now have a fixed funded size. |
| vs06_algae_plant_competition / day_90 / algae_fraction_of_initial | 0.6997895501098965 | 0.7265538067859122 | 0.7265538067859122 | Inherited from previous packets. |
| vs06_algae_plant_competition / day_90 / plant_biomass_multiplier | 0.2163651856536033 | 0.21632989521570967 | 0.21632989521570967 | Inherited from previous packets. |
| vs07_nitrate_removal_denitrification / day_120 / bare_minus_planted_no3_mg_n_per_l | 0.10720394813131237 | 0.13311017702065964 | 0.13311017702065964 | Inherited from previous packets. |
| vs07_nitrate_removal_denitrification / day_120 / planted_n2_export_mg_n | 87.10702449122911 | 98.90906685367365 | 98.90906685367365 | Inherited from previous packets. |
| vs07_nitrate_removal_denitrification / day_120 / planted_denitrifier_activity | 0.21304435721733161 | 0.2240617646348635 | 0.2240617646348635 | Inherited from previous packets. |
| vs08_stocking_density_crash / week_1 / ph | 7.895815601740918 | 7.94316257669749 | 7.94316257669749 | Inherited from previous packets. |
| vs08_stocking_density_crash / week_1 / tan_mg_n_per_l | 5.094602643087962 | 4.843839977112081 | 4.843839977112081 | Inherited from previous packets. |
| vs08_stocking_density_crash / week_2 / ph | 7.692400956620771 | 7.71145355612691 | 7.703417257669853 | Condition aggregation changes stress and survival; altered cohort sizes feed back on decomposition and nitrogen chemistry. |
| vs08_stocking_density_crash / week_2 / tan_mg_n_per_l | 12.716573459271736 | 11.852149030000833 | 11.859140205225463 | Condition aggregation changes stress and survival; altered cohort sizes feed back on decomposition and nitrogen chemistry. |
| vs08_stocking_density_crash / week_2 / shrimp_count | 3.0 | 3.0 | 4.0 | Condition aggregation changes stress and survival; altered cohort sizes feed back on decomposition and nitrogen chemistry. |
| vs08_stocking_density_crash / week_4 / ph | 6.9950444597401 | 7.005977887383362 | 7.007487337360115 | Condition aggregation changes stress and survival; altered cohort sizes feed back on decomposition and nitrogen chemistry. |
| vs08_stocking_density_crash / week_4 / tan_mg_n_per_l | 58.40109829716179 | 54.44119585260392 | 54.490841055145246 | Condition aggregation changes stress and survival; altered cohort sizes feed back on decomposition and nitrogen chemistry. |
| vs08_stocking_density_crash / week_8 / tan_mg_n_per_l | 275.49893678260304 | 275.1072654872311 | 275.1037919728343 | Condition aggregation changes stress and survival; altered cohort sizes feed back on decomposition and nitrogen chemistry. |
