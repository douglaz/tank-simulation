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
| 0 | ph_range | 3 | 1.597994e0 | 1.597760e0 | 1.598147e0 | 1.681234e-4 |
| 0 | final_plant_biomass_g | 3 | 1.274249e1 | 1.273828e1 | 1.274774e1 | 3.931751e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.206568e-2 | 3.036233e-2 | 3.371207e-2 | 1.368120e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.829242e-2 | 8.829242e-2 | 8.829242e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 1 | ph_range | 3 | 1.601153e0 | 1.600891e0 | 1.601371e0 | 1.986372e-4 |
| 1 | final_plant_biomass_g | 3 | 1.271790e1 | 1.271313e1 | 1.272332e1 | 4.183842e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.440167e-2 | 3.241893e-2 | 3.625195e-2 | 1.567625e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 8.970596e-2 | 8.970596e-2 | 8.970596e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 2 | ph_range | 3 | 1.597989e0 | 1.597758e0 | 1.598138e0 | 1.656229e-4 |
| 2 | final_plant_biomass_g | 3 | 1.274137e1 | 1.273716e1 | 1.274659e1 | 3.914132e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.204112e-2 | 3.035239e-2 | 3.368011e-2 | 1.358992e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.827244e-2 | 8.827244e-2 | 8.827244e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 3 | ph_range | 3 | 1.603018e0 | 1.602790e0 | 1.603314e0 | 2.191983e-4 |
| 3 | final_plant_biomass_g | 3 | 7.760427e0 | 7.756823e0 | 7.764721e0 | 3.261282e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.230558e-2 | 3.092282e-2 | 3.395994e-2 | 1.254684e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.258362e-2 | 8.258362e-2 | 8.258362e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 4 | ph_range | 3 | 1.473916e0 | 1.466124e0 | 1.481691e0 | 6.354993e-3 |
| 4 | final_plant_biomass_g | 3 | 7.401868e0 | 7.397583e0 | 7.405968e0 | 3.425513e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.842317e-2 | 2.712630e-2 | 2.920382e-2 | 9.233564e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.607588e-2 | 8.607588e-2 | 8.607588e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.493056e-1 | 6.740741e-1 | 7.925926e-1 | 5.339785e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 4.662937e-15 |
| 5 | final_plant_biomass_g | 3 | 1.298625e1 | 1.297689e1 | 1.300193e1 | 1.115517e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.496937e-2 | 3.334771e-2 | 3.631117e-2 | 1.225905e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.557761e-2 | 9.557761e-2 | 9.557761e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.555556e-1 | 6.740741e-1 | 8.000000e-1 | 5.769541e-2 |
| 6 | ph_range | 3 | 1.385194e0 | 1.385194e0 | 1.385194e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.483852e0 | 9.482039e0 | 9.485837e0 | 1.555179e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.591074e-1 | 8.543498e-1 | 8.664980e-1 | 5.297374e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.788913e-1 | 1.788913e-1 | 1.788913e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 6.969697e-1 | 6.636364e-1 | 7.181818e-1 | 2.386063e-2 |
| 7 | ph_range | 3 | 1.430631e0 | 1.425730e0 | 1.437243e0 | 4.853486e-3 |
| 7 | final_plant_biomass_g | 3 | 1.016126e1 | 1.016080e1 | 1.016217e1 | 6.427374e-4 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.314437e-2 | 3.156639e-2 | 3.475286e-2 | 1.301049e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.860646e-2 | 7.675121e-2 | 8.078869e-2 | 1.664433e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.469136e-1 | 7.000000e-1 | 7.925926e-1 | 3.781085e-2 |
| 8 | ph_range | 3 | 1.597037e0 | 1.596743e0 | 1.597314e0 | 2.332936e-4 |
| 8 | final_plant_biomass_g | 3 | 1.318395e1 | 1.317998e1 | 1.318819e1 | 3.354130e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.190361e-2 | 3.041751e-2 | 3.348880e-2 | 1.255807e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.125564e-2 | 8.125564e-2 | 8.125564e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 9 | ph_range | 3 | 1.602663e0 | 1.602428e0 | 1.602859e0 | 1.781412e-4 |
| 9 | final_plant_biomass_g | 3 | 1.260991e1 | 1.260755e1 | 1.261411e1 | 2.981059e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.186016e-2 | 3.015771e-2 | 3.355750e-2 | 1.387963e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.829242e-2 | 8.829242e-2 | 8.829242e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
