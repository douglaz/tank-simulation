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
| 0 | ph_range | 3 | 1.628061e0 | 1.627961e0 | 1.628239e0 | 1.263999e-4 |
| 0 | final_plant_biomass_g | 3 | 1.230352e1 | 1.230239e1 | 1.230524e1 | 1.234690e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.516985e-2 | 3.516985e-2 | 3.516985e-2 | 0.000000e0 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.104843e-1 | 1.104843e-1 | 1.104843e-1 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.631969e0 | 1.631969e0 | 1.631969e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.229238e1 | 1.229104e1 | 1.229482e1 | 1.727676e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.533633e-2 | 3.533633e-2 | 3.533633e-2 | 0.000000e0 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.109976e-1 | 1.109976e-1 | 1.109976e-1 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.628061e0 | 1.627961e0 | 1.628239e0 | 1.263999e-4 |
| 2 | final_plant_biomass_g | 3 | 1.230352e1 | 1.230239e1 | 1.230524e1 | 1.234690e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.516985e-2 | 3.516985e-2 | 3.516985e-2 | 0.000000e0 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.104843e-1 | 1.104843e-1 | 1.104843e-1 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.630139e0 | 1.628432e0 | 1.631025e0 | 1.207481e-3 |
| 3 | final_plant_biomass_g | 3 | 7.468443e0 | 7.465101e0 | 7.470807e0 | 2.429685e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.410853e-2 | 3.410853e-2 | 3.410853e-2 | 0.000000e0 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 1.014067e-1 | 1.014067e-1 | 1.014067e-1 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.476282e0 | 1.476282e0 | 1.476282e0 | 0.000000e0 |
| 4 | final_plant_biomass_g | 3 | 7.203274e0 | 7.198264e0 | 7.205857e0 | 3.543053e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.388527e-2 | 3.388527e-2 | 3.388527e-2 | 0.000000e0 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.145971e-1 | 1.145971e-1 | 1.145971e-1 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.444444e-1 | 7.851852e-1 | 9.185185e-1 | 5.543196e-2 |
| 5 | ph_range | 3 | 1.175449e0 | 1.175449e0 | 1.175449e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.204545e1 | 1.202580e1 | 1.207909e1 | 2.389976e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.805038e-2 | 3.767322e-2 | 3.880469e-2 | 5.333765e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.253706e-1 | 1.253706e-1 | 1.253706e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.668447e0 | 1.668447e0 | 1.668447e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.076923e0 | 9.068217e0 | 9.086545e0 | 7.510224e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.025026e0 | 1.009724e0 | 1.043584e0 | 1.401346e-2 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.941092e-1 | 1.941092e-1 | 1.941092e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.000000e-1 | 8.818182e-1 | 9.181818e-1 | 1.484539e-2 |
| 7 | ph_range | 3 | 1.607120e0 | 1.607120e0 | 1.607120e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.109465e1 | 1.109056e1 | 1.109691e1 | 2.898020e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 2.717985e-2 | 2.602191e-2 | 2.948441e-2 | 1.629578e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.169797e-2 | 6.942612e-2 | 7.543995e-2 | 2.666145e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.626095e0 | 1.625995e0 | 1.626158e0 | 7.136464e-5 |
| 8 | final_plant_biomass_g | 3 | 1.265746e1 | 1.265499e1 | 1.266056e1 | 2.316034e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.125295e-2 | 3.125295e-2 | 3.125295e-2 | 0.000000e0 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.023452e-1 | 1.023452e-1 | 1.023452e-1 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.629265e0 | 1.628781e0 | 1.629553e0 | 3.442960e-4 |
| 9 | final_plant_biomass_g | 3 | 1.209470e1 | 1.209209e1 | 1.209658e1 | 1.903373e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.516985e-2 | 3.516985e-2 | 3.516985e-2 | 0.000000e0 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.104843e-1 | 1.104843e-1 | 1.104843e-1 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
