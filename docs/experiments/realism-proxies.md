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
| 0 | final_plant_biomass_g | 3 | 1.172448e1 | 1.172260e1 | 1.172741e1 | 2.097119e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 2.710230e-2 | 2.641223e-2 | 2.762354e-2 | 5.087196e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.597987e0 | 1.597987e0 | 1.597987e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.172598e1 | 1.172369e1 | 1.172844e1 | 1.942714e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 2.743888e-2 | 2.679775e-2 | 2.786076e-2 | 4.608341e-4 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.534687e-2 | 9.534687e-2 | 9.534687e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.595366e0 | 1.595366e0 | 1.595366e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 1.172448e1 | 1.172260e1 | 1.172741e1 | 2.097119e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 2.710230e-2 | 2.641223e-2 | 2.762354e-2 | 5.087196e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.591233e0 | 1.591233e0 | 1.591233e0 | 0.000000e0 |
| 3 | final_plant_biomass_g | 3 | 6.808907e0 | 6.805053e0 | 6.812394e0 | 3.008025e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 2.706522e-2 | 2.675898e-2 | 2.761784e-2 | 3.915234e-4 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.551177e-2 | 8.551177e-2 | 8.551177e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.586964e0 | 1.585819e0 | 1.588025e0 | 9.024999e-4 |
| 4 | final_plant_biomass_g | 3 | 6.871792e0 | 6.868949e0 | 6.875131e0 | 2.548027e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.849731e-2 | 2.682012e-2 | 3.175733e-2 | 2.305506e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.951420e-2 | 8.951420e-2 | 8.951420e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.345679e-1 | 7.851852e-1 | 8.888889e-1 | 4.248062e-2 |
| 5 | ph_range | 3 | 1.104410e0 | 1.104410e0 | 1.104410e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.150263e1 | 1.149707e1 | 1.150782e1 | 4.394739e-3 |
| 5 | peak_tan_mg_n_per_l | 3 | 2.918729e-2 | 2.814829e-2 | 3.043843e-2 | 9.469046e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.069077e-1 | 1.069077e-1 | 1.069077e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 8.594136e-1 | 8.375000e-1 | 8.888889e-1 | 2.165009e-2 |
| 6 | ph_range | 3 | 1.631423e0 | 1.631423e0 | 1.631423e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.088299e0 | 9.083414e0 | 9.093940e0 | 4.330404e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.735588e-1 | 8.633571e-1 | 8.809487e-1 | 7.451896e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.738184e-1 | 1.738184e-1 | 1.738184e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 8.393939e-1 | 8.000000e-1 | 8.727273e-1 | 2.999847e-2 |
| 7 | ph_range | 3 | 1.599835e0 | 1.599835e0 | 1.599835e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.011555e1 | 1.011440e1 | 1.011620e1 | 8.145681e-4 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.133759e-2 | 3.100071e-2 | 3.191888e-2 | 4.127697e-4 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.957215e-2 | 7.594054e-2 | 8.392418e-2 | 3.298876e-3 |
| 7 | shrimp_survival_fraction | 3 | 8.592593e-1 | 8.296296e-1 | 8.888889e-1 | 2.419249e-2 |
| 8 | ph_range | 3 | 1.598544e0 | 1.598544e0 | 1.598544e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 1.210999e1 | 1.210762e1 | 1.211290e1 | 2.186195e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 2.735841e-2 | 2.693181e-2 | 2.776859e-2 | 3.418124e-4 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.671668e-2 | 8.671668e-2 | 8.671668e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.595366e0 | 1.595366e0 | 1.595366e0 | 0.000000e0 |
| 9 | final_plant_biomass_g | 3 | 1.158020e1 | 1.157834e1 | 1.158271e1 | 1.844853e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 2.683897e-2 | 2.639987e-2 | 2.720128e-2 | 3.316493e-4 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.445131e-2 | 9.445131e-2 | 9.445131e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
