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
| 0 | ph_range | 3 | 1.598665e0 | 1.598441e0 | 1.598815e0 | 1.616721e-4 |
| 0 | final_plant_biomass_g | 3 | 1.282818e1 | 1.282381e1 | 1.283342e1 | 3.969498e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.201984e-2 | 3.030034e-2 | 3.366734e-2 | 1.375514e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.809299e-2 | 8.809299e-2 | 8.809299e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 1 | ph_range | 3 | 1.601750e0 | 1.601495e0 | 1.601955e0 | 1.911354e-4 |
| 1 | final_plant_biomass_g | 3 | 1.280080e1 | 1.279595e1 | 1.280629e1 | 4.248530e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.432793e-2 | 3.232031e-2 | 3.618209e-2 | 1.580297e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 8.972777e-2 | 8.972777e-2 | 8.972777e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 2 | ph_range | 3 | 1.598660e0 | 1.598438e0 | 1.598805e0 | 1.592243e-4 |
| 2 | final_plant_biomass_g | 3 | 1.282698e1 | 1.282261e1 | 1.283218e1 | 3.953883e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.199507e-2 | 3.029022e-2 | 3.363511e-2 | 1.366316e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.807319e-2 | 8.807319e-2 | 8.807319e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 3 | ph_range | 3 | 1.603119e0 | 1.602887e0 | 1.603425e0 | 2.254168e-4 |
| 3 | final_plant_biomass_g | 3 | 7.853583e0 | 7.849912e0 | 7.858152e0 | 3.423087e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.236767e-2 | 3.096959e-2 | 3.402937e-2 | 1.262983e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.226032e-2 | 8.226032e-2 | 8.226032e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 4 | ph_range | 3 | 1.506986e0 | 1.502639e0 | 1.513804e0 | 4.881318e-3 |
| 4 | final_plant_biomass_g | 3 | 7.696362e0 | 7.691296e0 | 7.701198e0 | 4.045418e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.858357e-2 | 2.722649e-2 | 2.939240e-2 | 9.654816e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.582995e-2 | 8.582995e-2 | 8.582995e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.493056e-1 | 6.740741e-1 | 7.925926e-1 | 5.339785e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 4.431631e-15 |
| 5 | final_plant_biomass_g | 3 | 1.309173e1 | 1.308182e1 | 1.310800e1 | 1.159603e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.476672e-2 | 3.311630e-2 | 3.610479e-2 | 1.239875e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.574233e-2 | 9.574233e-2 | 9.574233e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.555556e-1 | 6.740741e-1 | 8.000000e-1 | 5.769541e-2 |
| 6 | ph_range | 3 | 1.417176e0 | 1.417176e0 | 1.417176e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.601707e0 | 9.599285e0 | 9.604809e0 | 2.305739e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.631227e-1 | 8.562036e-1 | 8.748119e-1 | 8.311982e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.784387e-1 | 1.784387e-1 | 1.784387e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 7.030303e-1 | 6.818182e-1 | 7.181818e-1 | 1.545157e-2 |
| 7 | ph_range | 3 | 1.600632e0 | 1.600632e0 | 1.600632e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.337790e1 | 1.337280e1 | 1.338343e1 | 4.346089e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.277103e-2 | 3.127851e-2 | 3.440138e-2 | 1.278625e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.654492e-2 | 7.552142e-2 | 7.728878e-2 | 7.481243e-4 |
| 7 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 8 | ph_range | 3 | 1.598830e0 | 1.598328e0 | 1.599383e0 | 4.322940e-4 |
| 8 | final_plant_biomass_g | 3 | 1.328122e1 | 1.327660e1 | 1.328663e1 | 4.132237e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.196428e-2 | 3.046837e-2 | 3.355027e-2 | 1.259792e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.086776e-2 | 8.086776e-2 | 8.086776e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 9 | ph_range | 3 | 1.603275e0 | 1.603044e0 | 1.603483e0 | 1.803615e-4 |
| 9 | final_plant_biomass_g | 3 | 1.271538e1 | 1.271293e1 | 1.271965e1 | 3.029042e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.185351e-2 | 3.013843e-2 | 3.355319e-2 | 1.394111e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.809299e-2 | 8.809299e-2 | 8.809299e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
