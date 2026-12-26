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
| 0 | ph_range | 3 | 1.595366e0 | 1.595366e0 | 1.595366e0 | 0.000000e0 |
| 0 | final_plant_biomass_g | 3 | 1.171885e1 | 1.171658e1 | 1.172199e1 | 2.292901e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 2.706839e-2 | 2.639824e-2 | 2.754232e-2 | 4.872420e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.597987e0 | 1.597987e0 | 1.597987e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.172020e1 | 1.171756e1 | 1.172286e1 | 2.163405e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 2.740524e-2 | 2.678459e-2 | 2.777893e-2 | 4.419062e-4 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.534687e-2 | 9.534687e-2 | 9.534687e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.595366e0 | 1.595366e0 | 1.595366e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 1.171885e1 | 1.171658e1 | 1.172199e1 | 2.292901e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 2.706839e-2 | 2.639824e-2 | 2.754232e-2 | 4.872420e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.591233e0 | 1.591233e0 | 1.591233e0 | 0.000000e0 |
| 3 | final_plant_biomass_g | 3 | 6.803724e0 | 6.799484e0 | 6.807448e0 | 3.271883e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 2.704918e-2 | 2.673780e-2 | 2.760787e-2 | 3.959173e-4 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.551177e-2 | 8.551177e-2 | 8.551177e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.587933e0 | 1.586922e0 | 1.588715e0 | 7.499114e-4 |
| 4 | final_plant_biomass_g | 3 | 6.867896e0 | 6.864986e0 | 6.871306e0 | 2.604166e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.848901e-2 | 2.680053e-2 | 3.175772e-2 | 2.311747e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.951420e-2 | 8.951420e-2 | 8.951420e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.345679e-1 | 7.851852e-1 | 8.888889e-1 | 4.248062e-2 |
| 5 | ph_range | 3 | 1.104410e0 | 1.104410e0 | 1.104410e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.149590e1 | 1.149046e1 | 1.150108e1 | 4.337862e-3 |
| 5 | peak_tan_mg_n_per_l | 3 | 2.915211e-2 | 2.813725e-2 | 3.034914e-2 | 9.121421e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.069077e-1 | 1.069077e-1 | 1.069077e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 8.594136e-1 | 8.375000e-1 | 8.888889e-1 | 2.165009e-2 |
| 6 | ph_range | 3 | 1.631423e0 | 1.631423e0 | 1.631423e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.085499e0 | 9.080613e0 | 9.091179e0 | 4.349949e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.717738e-1 | 8.614178e-1 | 8.791529e-1 | 7.540149e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.738184e-1 | 1.738184e-1 | 1.738184e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 8.393939e-1 | 8.000000e-1 | 8.727273e-1 | 2.999847e-2 |
| 7 | ph_range | 3 | 1.599835e0 | 1.599835e0 | 1.599835e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.011380e1 | 1.011259e1 | 1.011447e1 | 8.512308e-4 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.134176e-2 | 3.100090e-2 | 3.192494e-2 | 4.143310e-4 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.941090e-2 | 7.583008e-2 | 8.372825e-2 | 3.266203e-3 |
| 7 | shrimp_survival_fraction | 3 | 8.592593e-1 | 8.296296e-1 | 8.888889e-1 | 2.419249e-2 |
| 8 | ph_range | 3 | 1.598544e0 | 1.598544e0 | 1.598544e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 1.210388e1 | 1.210113e1 | 1.210704e1 | 2.429254e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 2.732894e-2 | 2.691970e-2 | 2.776470e-2 | 3.454768e-4 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.671668e-2 | 8.671668e-2 | 8.671668e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.595489e0 | 1.595446e0 | 1.595511e0 | 3.056665e-5 |
| 9 | final_plant_biomass_g | 3 | 1.157462e1 | 1.157300e1 | 1.157729e1 | 1.899526e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 2.680472e-2 | 2.638604e-2 | 2.719118e-2 | 3.294864e-4 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
