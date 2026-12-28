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
| 0 | ph_range | 3 | 1.598665e0 | 1.598441e0 | 1.598815e0 | 1.616771e-4 |
| 0 | final_plant_biomass_g | 3 | 1.282818e1 | 1.282381e1 | 1.283342e1 | 3.969492e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.201983e-2 | 3.030033e-2 | 3.366734e-2 | 1.375519e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.809299e-2 | 8.809299e-2 | 8.809299e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 1 | ph_range | 3 | 1.601750e0 | 1.601495e0 | 1.601955e0 | 1.911403e-4 |
| 1 | final_plant_biomass_g | 3 | 1.280080e1 | 1.279595e1 | 1.280629e1 | 4.248523e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.432792e-2 | 3.232030e-2 | 3.618210e-2 | 1.580302e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 8.972777e-2 | 8.972777e-2 | 8.972777e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 2 | ph_range | 3 | 1.598660e0 | 1.598438e0 | 1.598805e0 | 1.592294e-4 |
| 2 | final_plant_biomass_g | 3 | 1.282698e1 | 1.282261e1 | 1.283218e1 | 3.953877e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.199507e-2 | 3.029021e-2 | 3.363512e-2 | 1.366322e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.807319e-2 | 8.807319e-2 | 8.807319e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 3 | ph_range | 3 | 1.603119e0 | 1.602887e0 | 1.603425e0 | 2.254196e-4 |
| 3 | final_plant_biomass_g | 3 | 7.853583e0 | 7.849912e0 | 7.858152e0 | 3.423085e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.236767e-2 | 3.096958e-2 | 3.402939e-2 | 1.262995e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.226032e-2 | 8.226032e-2 | 8.226032e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 4 | ph_range | 3 | 1.506986e0 | 1.502639e0 | 1.513804e0 | 4.881312e-3 |
| 4 | final_plant_biomass_g | 3 | 7.696362e0 | 7.691296e0 | 7.701198e0 | 4.045427e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.858358e-2 | 2.722649e-2 | 2.939242e-2 | 9.654881e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.582995e-2 | 8.582995e-2 | 8.582995e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.493056e-1 | 6.740741e-1 | 7.925926e-1 | 5.339785e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 2.900779e-15 |
| 5 | final_plant_biomass_g | 3 | 1.309173e1 | 1.308182e1 | 1.310800e1 | 1.159607e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.476671e-2 | 3.311630e-2 | 3.610478e-2 | 1.239872e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.574233e-2 | 9.574233e-2 | 9.574233e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.555556e-1 | 6.740741e-1 | 8.000000e-1 | 5.769541e-2 |
| 6 | ph_range | 3 | 1.417176e0 | 1.417176e0 | 1.417176e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.601707e0 | 9.599285e0 | 9.604809e0 | 2.305745e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.631227e-1 | 8.562036e-1 | 8.748120e-1 | 8.311993e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.784387e-1 | 1.784387e-1 | 1.784387e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 7.030303e-1 | 6.818182e-1 | 7.181818e-1 | 1.545157e-2 |
| 7 | ph_range | 3 | 1.600632e0 | 1.600632e0 | 1.600632e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.337790e1 | 1.337280e1 | 1.338343e1 | 4.346092e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.277103e-2 | 3.127850e-2 | 3.440139e-2 | 1.278635e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.654496e-2 | 7.552148e-2 | 7.728883e-2 | 7.481192e-4 |
| 7 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 8 | ph_range | 3 | 1.598830e0 | 1.598328e0 | 1.599383e0 | 4.322975e-4 |
| 8 | final_plant_biomass_g | 3 | 1.328122e1 | 1.327660e1 | 1.328663e1 | 4.132234e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.196428e-2 | 3.046836e-2 | 3.355028e-2 | 1.259800e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.086776e-2 | 8.086776e-2 | 8.086776e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 9 | ph_range | 3 | 1.603275e0 | 1.603044e0 | 1.603483e0 | 1.803654e-4 |
| 9 | final_plant_biomass_g | 3 | 1.271538e1 | 1.271293e1 | 1.271965e1 | 3.029051e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.185351e-2 | 3.013843e-2 | 3.355320e-2 | 1.394114e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.809299e-2 | 8.809299e-2 | 8.809299e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
