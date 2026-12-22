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
| 0 | ph_range | 3 | 1.702944e0 | 1.702944e0 | 1.702944e0 | 0.000000e0 |
| 0 | final_plant_biomass_g | 3 | 8.420745e0 | 8.417465e0 | 8.425147e0 | 3.234992e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 4.071968e-2 | 3.931940e-2 | 4.209450e-2 | 1.133074e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.157475e-1 | 1.155855e-1 | 1.160717e-1 | 2.291971e-4 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.708867e0 | 1.708867e0 | 1.708867e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 8.476899e0 | 8.470323e0 | 8.481343e0 | 4.745125e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 4.023977e-2 | 3.854420e-2 | 4.251462e-2 | 1.671871e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.173128e-1 | 1.166808e-1 | 1.185767e-1 | 8.937082e-4 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.702944e0 | 1.702944e0 | 1.702944e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 8.420745e0 | 8.417465e0 | 8.425147e0 | 3.234992e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 4.071968e-2 | 3.931940e-2 | 4.209450e-2 | 1.133074e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.157475e-1 | 1.155855e-1 | 1.160717e-1 | 2.291971e-4 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.677460e0 | 1.677460e0 | 1.677460e0 | 0.000000e0 |
| 3 | final_plant_biomass_g | 3 | 5.715984e0 | 5.710237e0 | 5.719736e0 | 4.126332e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.122831e-2 | 3.039548e-2 | 3.270825e-2 | 1.049217e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.792456e-2 | 8.500273e-2 | 9.315123e-2 | 3.704386e-3 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.664232e0 | 1.664232e0 | 1.664232e0 | 0.000000e0 |
| 4 | final_plant_biomass_g | 3 | 3.644695e0 | 3.644316e0 | 3.644898e0 | 2.678838e-4 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.190251e-2 | 3.074411e-2 | 3.329763e-2 | 1.055825e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.031297e-1 | 1.030995e-1 | 1.031902e-1 | 4.276497e-5 |
| 4 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 5 | ph_range | 3 | 1.283980e0 | 1.283980e0 | 1.283980e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 9.411054e0 | 9.408547e0 | 9.414109e0 | 2.303640e-3 |
| 5 | peak_tan_mg_n_per_l | 3 | 4.515025e-2 | 4.318732e-2 | 4.624830e-2 | 1.391263e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.285758e-1 | 1.268508e-1 | 1.307935e-1 | 1.646872e-3 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.872544e0 | 1.872544e0 | 1.872544e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 5.810170e0 | 5.802556e0 | 5.814226e0 | 5.387374e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.564599e0 | 1.554695e0 | 1.573111e0 | 7.582311e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 2.774842e-1 | 2.758753e-1 | 2.807019e-1 | 2.275289e-3 |
| 6 | shrimp_survival_fraction | 3 | 9.121212e-1 | 8.909091e-1 | 9.454545e-1 | 2.386063e-2 |
| 7 | ph_range | 3 | 1.607454e0 | 1.607454e0 | 1.607454e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 7.214280e0 | 7.211779e0 | 7.215558e0 | 1.768351e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.331740e-2 | 3.177564e-2 | 3.503759e-2 | 1.337649e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 1.068150e-1 | 1.065061e-1 | 1.074328e-1 | 4.368252e-4 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.710455e0 | 1.710455e0 | 1.710455e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 8.900801e0 | 8.898020e0 | 8.904411e0 | 2.674230e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.840845e-2 | 3.692767e-2 | 3.932402e-2 | 1.056794e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.125938e-1 | 1.107649e-1 | 1.153303e-1 | 1.971217e-3 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.702944e0 | 1.702944e0 | 1.702944e0 | 0.000000e0 |
| 9 | final_plant_biomass_g | 3 | 8.300419e0 | 8.297032e0 | 8.303907e0 | 2.807367e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 4.012121e-2 | 3.778560e-2 | 4.132196e-2 | 1.651747e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.120069e-1 | 1.087308e-1 | 1.177960e-1 | 4.105353e-3 |
| 9 | shrimp_survival_fraction | 3 | 9.359147e-1 | 9.090909e-1 | 9.727273e-1 | 2.692246e-2 |
