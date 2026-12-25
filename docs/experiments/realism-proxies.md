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
| 0 | ph_range | 3 | 1.673745e0 | 1.672756e0 | 1.675076e0 | 9.772797e-4 |
| 0 | final_plant_biomass_g | 3 | 1.129345e1 | 1.128243e1 | 1.131199e1 | 1.318807e-2 |
| 0 | peak_tan_mg_n_per_l | 3 | 4.967059e-2 | 4.903459e-2 | 5.044043e-2 | 5.816812e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.023158e-1 | 9.824606e-2 | 1.090367e-1 | 4.787568e-3 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.675018e0 | 1.673969e0 | 1.676569e0 | 1.119370e-3 |
| 1 | final_plant_biomass_g | 3 | 1.129527e1 | 1.128155e1 | 1.131430e1 | 1.388859e-2 |
| 1 | peak_tan_mg_n_per_l | 3 | 5.017297e-2 | 4.958027e-2 | 5.097114e-2 | 5.861130e-4 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.041868e-1 | 9.911755e-2 | 1.115180e-1 | 5.309161e-3 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.673745e0 | 1.672756e0 | 1.675076e0 | 9.772797e-4 |
| 2 | final_plant_biomass_g | 3 | 1.129345e1 | 1.128243e1 | 1.131199e1 | 1.318807e-2 |
| 2 | peak_tan_mg_n_per_l | 3 | 4.967059e-2 | 4.903459e-2 | 5.044043e-2 | 5.816812e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.023158e-1 | 9.824606e-2 | 1.090367e-1 | 4.787568e-3 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.678410e0 | 1.676352e0 | 1.680561e0 | 1.719768e-3 |
| 3 | final_plant_biomass_g | 3 | 6.306981e0 | 6.290046e0 | 6.324247e0 | 1.396465e-2 |
| 3 | peak_tan_mg_n_per_l | 3 | 5.162040e-2 | 5.095747e-2 | 5.222714e-2 | 5.198604e-4 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 1.017309e-1 | 9.504645e-2 | 1.090743e-1 | 5.745752e-3 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.671942e0 | 1.667154e0 | 1.675140e0 | 3.448664e-3 |
| 4 | final_plant_biomass_g | 3 | 6.676814e0 | 6.666315e0 | 6.683552e0 | 7.522961e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 4.756699e-2 | 4.677698e-2 | 4.866973e-2 | 8.037304e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 9.243987e-2 | 9.143899e-2 | 9.444161e-2 | 1.415447e-3 |
| 4 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 5 | ph_range | 3 | 1.211560e0 | 1.208436e0 | 1.214163e0 | 2.366784e-3 |
| 5 | final_plant_biomass_g | 3 | 1.142460e1 | 1.141157e1 | 1.144063e1 | 1.205048e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 5.429552e-2 | 5.352900e-2 | 5.493581e-2 | 5.812234e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.123581e-1 | 1.076460e-1 | 1.191677e-1 | 4.931997e-3 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.672409e0 | 1.672409e0 | 1.672409e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 8.831415e0 | 8.828445e0 | 8.835672e0 | 3.087502e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.256500e-1 | 8.199479e-1 | 8.298754e-1 | 4.185243e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 2.098598e-1 | 2.025193e-1 | 2.193272e-1 | 7.024655e-3 |
| 6 | shrimp_survival_fraction | 3 | 9.181818e-1 | 9.000000e-1 | 9.454545e-1 | 1.963861e-2 |
| 7 | ph_range | 3 | 1.642482e0 | 1.640227e0 | 1.644914e0 | 1.917485e-3 |
| 7 | final_plant_biomass_g | 3 | 1.003027e1 | 1.002162e1 | 1.003473e1 | 6.120652e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 4.357217e-2 | 4.294068e-2 | 4.411364e-2 | 4.830718e-4 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 9.689242e-2 | 9.056150e-2 | 1.034010e-1 | 5.243204e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.663795e0 | 1.662691e0 | 1.664833e0 | 8.755991e-4 |
| 8 | final_plant_biomass_g | 3 | 1.175631e1 | 1.173598e1 | 1.177639e1 | 1.650083e-2 |
| 8 | peak_tan_mg_n_per_l | 3 | 4.418004e-2 | 4.365344e-2 | 4.469457e-2 | 4.251256e-4 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 9.440101e-2 | 8.944066e-2 | 1.003063e-1 | 4.485914e-3 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.667475e0 | 1.666318e0 | 1.668658e0 | 9.554449e-4 |
| 9 | final_plant_biomass_g | 3 | 1.114249e1 | 1.112730e1 | 1.115542e1 | 1.158665e-2 |
| 9 | peak_tan_mg_n_per_l | 3 | 4.756227e-2 | 4.691685e-2 | 4.853605e-2 | 7.006259e-4 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.015388e-1 | 9.824606e-2 | 1.081243e-1 | 4.656670e-3 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
