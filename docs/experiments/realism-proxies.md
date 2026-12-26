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
| 0 | ph_range | 3 | 1.643289e0 | 1.642586e0 | 1.644443e0 | 8.225282e-4 |
| 0 | final_plant_biomass_g | 3 | 1.186948e1 | 1.185283e1 | 1.189327e1 | 1.726810e-2 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.724493e-2 | 3.523725e-2 | 4.106825e-2 | 2.704632e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.844643e-2 | 9.844643e-2 | 9.844643e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.643717e0 | 1.642972e0 | 1.644866e0 | 8.244088e-4 |
| 1 | final_plant_biomass_g | 3 | 1.186442e1 | 1.184782e1 | 1.188824e1 | 1.727610e-2 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.753521e-2 | 3.556793e-2 | 4.137125e-2 | 2.712792e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.933124e-2 | 9.933124e-2 | 9.933124e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.643289e0 | 1.642586e0 | 1.644443e0 | 8.225282e-4 |
| 2 | final_plant_biomass_g | 3 | 1.186948e1 | 1.185283e1 | 1.189327e1 | 1.726810e-2 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.724493e-2 | 3.523725e-2 | 4.106825e-2 | 2.704632e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.844643e-2 | 9.844643e-2 | 9.844643e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.650017e0 | 1.649171e0 | 1.651433e0 | 1.007709e-3 |
| 3 | final_plant_biomass_g | 3 | 6.946001e0 | 6.929488e0 | 6.968102e0 | 1.625174e-2 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.682767e-2 | 3.509878e-2 | 4.010831e-2 | 2.320891e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 9.064267e-2 | 8.973534e-2 | 9.245734e-2 | 1.283164e-3 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.578224e0 | 1.575118e0 | 1.580720e0 | 2.327376e-3 |
| 4 | final_plant_biomass_g | 3 | 6.909681e0 | 6.901195e0 | 6.918640e0 | 7.129904e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.549112e-2 | 3.484632e-2 | 3.673064e-2 | 8.767115e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 9.292950e-2 | 9.292950e-2 | 9.292950e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 5 | ph_range | 3 | 1.178659e0 | 1.178659e0 | 1.178659e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.171559e1 | 1.169402e1 | 1.174827e1 | 2.350026e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.761207e-2 | 3.543904e-2 | 4.183928e-2 | 2.989480e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.101568e-1 | 1.101568e-1 | 1.101568e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.671289e0 | 1.671289e0 | 1.671289e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.032774e0 | 9.028951e0 | 9.039883e0 | 5.031430e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 9.974107e-1 | 9.858268e-1 | 1.007131e0 | 8.796721e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.914140e-1 | 1.914140e-1 | 1.914140e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.151515e-1 | 9.000000e-1 | 9.363636e-1 | 1.545157e-2 |
| 7 | ph_range | 3 | 1.615545e0 | 1.615545e0 | 1.615545e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.016445e1 | 1.016008e1 | 1.017014e1 | 4.209026e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.737854e-2 | 3.638921e-2 | 3.922392e-2 | 1.306018e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.907040e-2 | 8.397183e-2 | 9.497437e-2 | 4.527729e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.635567e0 | 1.635148e0 | 1.636066e0 | 3.791898e-4 |
| 8 | final_plant_biomass_g | 3 | 1.226030e1 | 1.224392e1 | 1.228385e1 | 1.706856e-2 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.434879e-2 | 3.273388e-2 | 3.736928e-2 | 2.137514e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.970517e-2 | 8.970517e-2 | 8.970517e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.644236e0 | 1.643862e0 | 1.644755e0 | 3.789592e-4 |
| 9 | final_plant_biomass_g | 3 | 1.169560e1 | 1.168112e1 | 1.171258e1 | 1.296475e-2 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.606724e-2 | 3.423196e-2 | 3.943267e-2 | 2.382975e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.844643e-2 | 9.844643e-2 | 9.844643e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
