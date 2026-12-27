# Experiment report

Scenario `medium_planted`, 60 days, 3 seeds per configuration.

30 runs, 0 failed an expectation or stopped with an error.

## proxies

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 0 | Baseline | 3/3 |
| 1 | `filter_flow_lph=50.0` | 3/3 |
| 2 | `filter_flow_lph=500.0` | 3/3 |
| 3 | `plant_selection="fast_stem_only"` | 3/3 |
| 4 | `plant_selection="root_feeding_rosette_only"` | 3/3 |
| 5 | `source_water_profile_id="hard_shrimp"` | 3/3 |
| 6 | `source_water_profile_id="ro_like"` | 3/3 |
| 7 | `substrate_preset="inert_sand"` | 3/3 |
| 8 | `substrate_preset="active_planted"` | 3/3 |
| 9 | `water_change_percent=50.0` | 3/3 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 0 | ph_range | 3 | 1.598116e0 | 1.597858e0 | 1.598314e0 | 1.910908e-4 |
| 0 | final_plant_biomass_g | 3 | 1.274108e1 | 1.273692e1 | 1.274638e1 | 3.946634e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.203730e-2 | 3.032814e-2 | 3.369789e-2 | 1.376124e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.887028e-2 | 8.887028e-2 | 8.887028e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 1 | ph_range | 3 | 1.600961e0 | 1.600717e0 | 1.601173e0 | 1.872079e-4 |
| 1 | final_plant_biomass_g | 3 | 1.269094e1 | 1.268653e1 | 1.269647e1 | 4.133688e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.258086e-2 | 3.087062e-2 | 3.428594e-2 | 1.394304e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 8.955444e-2 | 8.955444e-2 | 8.955444e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 2 | ph_range | 3 | 1.598116e0 | 1.597858e0 | 1.598314e0 | 1.910908e-4 |
| 2 | final_plant_biomass_g | 3 | 1.274108e1 | 1.273692e1 | 1.274638e1 | 3.946634e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.203730e-2 | 3.032814e-2 | 3.369789e-2 | 1.376124e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.887028e-2 | 8.887028e-2 | 8.887028e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 3 | ph_range | 3 | 1.603128e0 | 1.602883e0 | 1.603457e0 | 2.419314e-4 |
| 3 | final_plant_biomass_g | 3 | 7.758427e0 | 7.754887e0 | 7.762770e0 | 3.267947e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.227914e-2 | 3.089893e-2 | 3.394471e-2 | 1.259699e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.314665e-2 | 8.314665e-2 | 8.314665e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 4 | ph_range | 3 | 1.475791e0 | 1.468197e0 | 1.483685e0 | 6.326678e-3 |
| 4 | final_plant_biomass_g | 3 | 7.399972e0 | 7.395582e0 | 7.404125e0 | 3.491675e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.839502e-2 | 2.709407e-2 | 2.918863e-2 | 9.273057e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.687595e-2 | 8.687595e-2 | 8.687595e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.493056e-1 | 6.740741e-1 | 7.925926e-1 | 5.339785e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 3.650817e-15 |
| 5 | final_plant_biomass_g | 3 | 1.298500e1 | 1.297586e1 | 1.300076e1 | 1.118963e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.493247e-2 | 3.331195e-2 | 3.628004e-2 | 1.226989e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.623220e-2 | 9.623220e-2 | 9.623220e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.555556e-1 | 6.740741e-1 | 8.000000e-1 | 5.769541e-2 |
| 6 | ph_range | 3 | 1.384062e0 | 1.384062e0 | 1.384062e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.489701e0 | 9.485689e0 | 9.494373e0 | 3.575865e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.791340e-1 | 8.602391e-1 | 9.041768e-1 | 1.845674e-2 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.789138e-1 | 1.789138e-1 | 1.789138e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 6.636364e-1 | 6.181818e-1 | 7.000000e-1 | 3.401507e-2 |
| 7 | ph_range | 3 | 1.432213e0 | 1.427119e0 | 1.439122e0 | 5.065418e-3 |
| 7 | final_plant_biomass_g | 3 | 1.016345e1 | 1.016301e1 | 1.016433e1 | 6.215567e-4 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.312792e-2 | 3.155175e-2 | 3.474951e-2 | 1.305879e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.850111e-2 | 7.657701e-2 | 8.077925e-2 | 1.733729e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.469136e-1 | 7.000000e-1 | 7.925926e-1 | 3.781085e-2 |
| 8 | ph_range | 3 | 1.597172e0 | 1.596851e0 | 1.597500e0 | 2.649198e-4 |
| 8 | final_plant_biomass_g | 3 | 1.318320e1 | 1.317930e1 | 1.318749e1 | 3.357605e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.187629e-2 | 3.038944e-2 | 3.347340e-2 | 1.261430e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.181316e-2 | 8.181316e-2 | 8.181316e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 9 | ph_range | 3 | 1.602741e0 | 1.602487e0 | 1.602972e0 | 1.985736e-4 |
| 9 | final_plant_biomass_g | 3 | 1.260974e1 | 1.260745e1 | 1.261401e1 | 3.018719e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.183446e-2 | 3.013199e-2 | 3.354152e-2 | 1.391939e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.887028e-2 | 8.887028e-2 | 8.887028e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
