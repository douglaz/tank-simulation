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
| 0 | ph_range | 3 | 1.627431e0 | 1.627243e0 | 1.627535e0 | 1.331003e-4 |
| 0 | final_plant_biomass_g | 3 | 1.229595e1 | 1.229492e1 | 1.229777e1 | 1.287523e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.516045e-2 | 3.516045e-2 | 3.516045e-2 | 0.000000e0 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.105135e-1 | 1.105135e-1 | 1.105135e-1 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.631999e0 | 1.631999e0 | 1.631999e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.228440e1 | 1.228245e1 | 1.228697e1 | 1.899981e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.532616e-2 | 3.532616e-2 | 3.532616e-2 | 0.000000e0 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.109956e-1 | 1.109956e-1 | 1.109956e-1 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.627431e0 | 1.627243e0 | 1.627535e0 | 1.331003e-4 |
| 2 | final_plant_biomass_g | 3 | 1.229595e1 | 1.229492e1 | 1.229777e1 | 1.287523e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.516045e-2 | 3.516045e-2 | 3.516045e-2 | 0.000000e0 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.105135e-1 | 1.105135e-1 | 1.105135e-1 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.628727e0 | 1.628431e0 | 1.628891e0 | 2.097980e-4 |
| 3 | final_plant_biomass_g | 3 | 7.460714e0 | 7.456959e0 | 7.463690e0 | 2.802483e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.410352e-2 | 3.410352e-2 | 3.410352e-2 | 0.000000e0 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 1.013282e-1 | 1.013282e-1 | 1.013282e-1 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.476013e0 | 1.476013e0 | 1.476013e0 | 0.000000e0 |
| 4 | final_plant_biomass_g | 3 | 7.172630e0 | 7.167948e0 | 7.175056e0 | 3.311003e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.388233e-2 | 3.388233e-2 | 3.388233e-2 | 0.000000e0 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.146004e-1 | 1.146004e-1 | 1.146004e-1 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.419753e-1 | 7.851852e-1 | 9.111111e-1 | 5.214497e-2 |
| 5 | ph_range | 3 | 1.175282e0 | 1.175282e0 | 1.175282e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.203324e1 | 1.201277e1 | 1.206760e1 | 2.444569e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.804460e-2 | 3.767068e-2 | 3.879244e-2 | 5.288019e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.253568e-1 | 1.253568e-1 | 1.253568e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.667990e0 | 1.667990e0 | 1.667990e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.057659e0 | 9.050801e0 | 9.070545e0 | 9.118059e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.047949e0 | 1.023655e0 | 1.076952e0 | 2.201200e-2 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.940947e-1 | 1.940947e-1 | 1.940947e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 8.939394e-1 | 8.727273e-1 | 9.363636e-1 | 2.999847e-2 |
| 7 | ph_range | 3 | 1.603468e0 | 1.603468e0 | 1.603468e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.026018e1 | 1.025549e1 | 1.026266e1 | 3.315323e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 2.815923e-2 | 2.670841e-2 | 3.033822e-2 | 1.568767e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.785272e-2 | 7.565645e-2 | 8.167548e-2 | 2.713089e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.625474e0 | 1.625394e0 | 1.625526e0 | 5.723972e-5 |
| 8 | final_plant_biomass_g | 3 | 1.264877e1 | 1.264630e1 | 1.265185e1 | 2.308044e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.124651e-2 | 3.124651e-2 | 3.124651e-2 | 0.000000e0 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.023767e-1 | 1.023767e-1 | 1.023767e-1 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.628886e0 | 1.628375e0 | 1.629172e0 | 3.624393e-4 |
| 9 | final_plant_biomass_g | 3 | 1.208821e1 | 1.208568e1 | 1.209004e1 | 1.847139e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.516045e-2 | 3.516045e-2 | 3.516045e-2 | 0.000000e0 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.105135e-1 | 1.105135e-1 | 1.105135e-1 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
