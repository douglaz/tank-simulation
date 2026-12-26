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
| 0 | ph_range | 3 | 1.595371e0 | 1.595371e0 | 1.595371e0 | 0.000000e0 |
| 0 | final_plant_biomass_g | 3 | 1.184562e1 | 1.183098e1 | 1.186710e1 | 1.551959e-2 |
| 0 | peak_tan_mg_n_per_l | 3 | 2.992296e-2 | 2.777375e-2 | 3.360263e-2 | 2.614154e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.608622e-2 | 9.608622e-2 | 9.608622e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.597991e0 | 1.597991e0 | 1.597991e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.184594e1 | 1.183100e1 | 1.186845e1 | 1.619478e-2 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.034504e-2 | 2.826454e-2 | 3.404909e-2 | 2.625792e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.696464e-2 | 9.696464e-2 | 9.696464e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.595371e0 | 1.595371e0 | 1.595371e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 1.184562e1 | 1.183098e1 | 1.186710e1 | 1.551959e-2 |
| 2 | peak_tan_mg_n_per_l | 3 | 2.992296e-2 | 2.777375e-2 | 3.360263e-2 | 2.614154e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.608622e-2 | 9.608622e-2 | 9.608622e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.591237e0 | 1.591237e0 | 1.591237e0 | 0.000000e0 |
| 3 | final_plant_biomass_g | 3 | 6.939313e0 | 6.924226e0 | 6.960973e0 | 1.570518e-2 |
| 3 | peak_tan_mg_n_per_l | 3 | 2.982275e-2 | 2.806756e-2 | 3.321801e-2 | 2.401267e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.742282e-2 | 8.742282e-2 | 8.742282e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.564727e0 | 1.562259e0 | 1.566911e0 | 1.909775e-3 |
| 4 | final_plant_biomass_g | 3 | 6.961188e0 | 6.953018e0 | 6.969965e0 | 6.931711e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.724324e-2 | 2.633703e-2 | 2.894553e-2 | 1.204541e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 9.228102e-2 | 9.228102e-2 | 9.228102e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 5 | ph_range | 3 | 1.104411e0 | 1.104411e0 | 1.104411e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.164357e1 | 1.162384e1 | 1.167436e1 | 2.205805e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.226640e-2 | 2.990841e-2 | 3.623411e-2 | 2.822179e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.081442e-1 | 1.081442e-1 | 1.081442e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.672439e0 | 1.672439e0 | 1.672439e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.120657e0 | 9.117060e0 | 9.127554e0 | 4.878439e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 9.659401e-1 | 9.554150e-1 | 9.751940e-1 | 8.124628e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.853611e-1 | 1.853611e-1 | 1.853611e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.151515e-1 | 9.000000e-1 | 9.363636e-1 | 1.545157e-2 |
| 7 | ph_range | 3 | 1.599851e0 | 1.599851e0 | 1.599851e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.017916e1 | 1.017670e1 | 1.018383e1 | 3.299352e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.389591e-2 | 3.226219e-2 | 3.702851e-2 | 2.215769e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.560965e-2 | 8.112391e-2 | 9.090489e-2 | 4.033885e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.598546e0 | 1.598546e0 | 1.598546e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 1.224531e1 | 1.222885e1 | 1.226878e1 | 1.703850e-2 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.022479e-2 | 2.852563e-2 | 3.351437e-2 | 2.326511e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.751229e-2 | 8.751229e-2 | 8.751229e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.595473e0 | 1.595432e0 | 1.595535e0 | 4.485472e-5 |
| 9 | final_plant_biomass_g | 3 | 1.167923e1 | 1.166522e1 | 1.169694e1 | 1.321256e-2 |
| 9 | peak_tan_mg_n_per_l | 3 | 2.974871e-2 | 2.803269e-2 | 3.310363e-2 | 2.372496e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.608622e-2 | 9.608622e-2 | 9.608622e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
