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
| 0 | final_plant_biomass_g | 3 | 1.172463e1 | 1.172260e1 | 1.172760e1 | 2.150262e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 2.711509e-2 | 2.641026e-2 | 2.766388e-2 | 5.235424e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.597987e0 | 1.597987e0 | 1.597987e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.172614e1 | 1.172369e1 | 1.172864e1 | 2.021829e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 2.745184e-2 | 2.679598e-2 | 2.790140e-2 | 4.742750e-4 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.534687e-2 | 9.534687e-2 | 9.534687e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.595366e0 | 1.595366e0 | 1.595366e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 1.172463e1 | 1.172260e1 | 1.172760e1 | 2.150262e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 2.711509e-2 | 2.641026e-2 | 2.766388e-2 | 5.235424e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.591233e0 | 1.591233e0 | 1.591233e0 | 0.000000e0 |
| 3 | final_plant_biomass_g | 3 | 6.809067e0 | 6.805053e0 | 6.812611e0 | 3.103577e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 2.706409e-2 | 2.675709e-2 | 2.761784e-2 | 3.923345e-4 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.551177e-2 | 8.551177e-2 | 8.551177e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.586967e0 | 1.585819e0 | 1.588031e0 | 9.051097e-4 |
| 4 | final_plant_biomass_g | 3 | 6.871919e0 | 6.869089e0 | 6.875252e0 | 2.541073e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.851158e-2 | 2.681752e-2 | 3.180485e-2 | 2.329016e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.951420e-2 | 8.951420e-2 | 8.951420e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.345679e-1 | 7.851852e-1 | 8.888889e-1 | 4.248062e-2 |
| 5 | ph_range | 3 | 1.104410e0 | 1.104410e0 | 1.104410e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.150283e1 | 1.149707e1 | 1.150809e1 | 4.511928e-3 |
| 5 | peak_tan_mg_n_per_l | 3 | 2.920156e-2 | 2.814662e-2 | 3.048290e-2 | 9.671239e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.069077e-1 | 1.069077e-1 | 1.069077e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 8.594136e-1 | 8.375000e-1 | 8.888889e-1 | 2.165009e-2 |
| 6 | ph_range | 3 | 1.631423e0 | 1.631423e0 | 1.631423e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.088470e0 | 9.083550e0 | 9.094166e0 | 4.368479e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.738597e-1 | 8.635450e-1 | 8.813215e-1 | 7.532425e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.738184e-1 | 1.738184e-1 | 1.738184e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 8.393939e-1 | 8.000000e-1 | 8.727273e-1 | 2.999847e-2 |
| 7 | ph_range | 3 | 1.599835e0 | 1.599835e0 | 1.599835e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.011562e1 | 1.011440e1 | 1.011628e1 | 8.613899e-4 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.133644e-2 | 3.099889e-2 | 3.191888e-2 | 4.135854e-4 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.962490e-2 | 7.594054e-2 | 8.402151e-2 | 3.337262e-3 |
| 7 | shrimp_survival_fraction | 3 | 8.592593e-1 | 8.296296e-1 | 8.888889e-1 | 2.419249e-2 |
| 8 | ph_range | 3 | 1.598544e0 | 1.598544e0 | 1.598544e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 1.211016e1 | 1.210762e1 | 1.211311e1 | 2.261863e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 2.736984e-2 | 2.693010e-2 | 2.776859e-2 | 3.435393e-4 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.671668e-2 | 8.671668e-2 | 8.671668e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.595366e0 | 1.595366e0 | 1.595366e0 | 0.000000e0 |
| 9 | final_plant_biomass_g | 3 | 1.158033e1 | 1.157854e1 | 1.158290e1 | 1.864318e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 2.685163e-2 | 2.639870e-2 | 2.720128e-2 | 3.356921e-4 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
