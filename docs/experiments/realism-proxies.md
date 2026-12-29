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
| 0 | ph_range | 3 | 1.601827e0 | 1.601349e0 | 1.602115e0 | 3.401898e-4 |
| 0 | final_plant_biomass_g | 3 | 1.275943e1 | 1.275340e1 | 1.276865e1 | 6.622583e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.463922e-2 | 3.225512e-2 | 3.838786e-2 | 2.683166e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.251329e-2 | 9.251329e-2 | 9.251329e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 1 | ph_range | 3 | 1.604707e0 | 1.604300e0 | 1.604915e0 | 2.874326e-4 |
| 1 | final_plant_biomass_g | 3 | 1.274075e1 | 1.273298e1 | 1.275186e1 | 8.063116e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.690833e-2 | 3.430859e-2 | 4.105387e-2 | 2.962754e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.369250e-2 | 9.369250e-2 | 9.369250e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 2 | ph_range | 3 | 1.601821e0 | 1.601343e0 | 1.602107e0 | 3.399520e-4 |
| 2 | final_plant_biomass_g | 3 | 1.275826e1 | 1.275223e1 | 1.276747e1 | 6.615013e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.461468e-2 | 3.224864e-2 | 3.833218e-2 | 2.661101e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.249337e-2 | 9.249337e-2 | 9.249337e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 3 | ph_range | 3 | 1.605873e0 | 1.605318e0 | 1.606316e0 | 4.148915e-4 |
| 3 | final_plant_biomass_g | 3 | 7.770981e0 | 7.766961e0 | 7.773141e0 | 2.845716e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.616166e-2 | 3.306010e-2 | 3.825813e-2 | 2.237937e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.773500e-2 | 8.673998e-2 | 8.972504e-2 | 1.407171e-3 |
| 3 | shrimp_survival_fraction | 3 | 7.607843e-1 | 7.294118e-1 | 8.117647e-1 | 3.636713e-2 |
| 4 | ph_range | 3 | 1.537356e0 | 1.534869e0 | 1.538704e0 | 1.760771e-3 |
| 4 | final_plant_biomass_g | 3 | 7.642442e0 | 7.640486e0 | 7.643985e0 | 1.458133e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.134211e-2 | 3.056386e-2 | 3.238367e-2 | 7.659103e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.806535e-2 | 8.806535e-2 | 8.806535e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.511586e-1 | 7.058824e-1 | 8.181818e-1 | 4.835623e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 8.406473e-16 |
| 5 | final_plant_biomass_g | 3 | 1.304486e1 | 1.303376e1 | 1.305970e1 | 1.091684e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.773779e-2 | 3.500512e-2 | 4.196319e-2 | 3.030385e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.891356e-2 | 9.891356e-2 | 9.891356e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.689840e-1 | 7.294118e-1 | 8.363636e-1 | 4.788610e-2 |
| 6 | ph_range | 3 | 1.424369e0 | 1.424369e0 | 1.424369e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.585214e0 | 9.583836e0 | 9.587540e0 | 1.654070e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.777843e-1 | 8.712814e-1 | 8.881461e-1 | 7.405984e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.879270e-1 | 1.879270e-1 | 1.879270e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 7.472668e-1 | 6.705882e-1 | 8.166667e-1 | 5.985795e-2 |
| 7 | ph_range | 3 | 1.602931e0 | 1.602931e0 | 1.602931e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.332797e1 | 1.331914e1 | 1.333997e1 | 8.793102e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.498008e-2 | 3.286726e-2 | 3.832645e-2 | 2.393310e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.037286e-2 | 7.620969e-2 | 8.536437e-2 | 3.783002e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 8 | ph_range | 3 | 1.602442e0 | 1.601918e0 | 1.602767e0 | 3.736915e-4 |
| 8 | final_plant_biomass_g | 3 | 1.322456e1 | 1.321696e1 | 1.323541e1 | 7.876773e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.420380e-2 | 3.209070e-2 | 3.752480e-2 | 2.377205e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.462610e-2 | 8.462610e-2 | 8.462610e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 9 | ph_range | 3 | 1.605889e0 | 1.605478e0 | 1.606192e0 | 3.010062e-4 |
| 9 | final_plant_biomass_g | 3 | 1.265140e1 | 1.264592e1 | 1.265809e1 | 5.040146e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.401431e-2 | 3.210290e-2 | 3.725931e-2 | 2.306656e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.251329e-2 | 9.251329e-2 | 9.251329e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.689840e-1 | 7.294118e-1 | 8.363636e-1 | 4.788610e-2 |
