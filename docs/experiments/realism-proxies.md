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
| 0 | ph_range | 3 | 1.596938e0 | 1.596938e0 | 1.596938e0 | 0.000000e0 |
| 0 | final_plant_biomass_g | 3 | 1.273592e1 | 1.273477e1 | 1.273805e1 | 1.507856e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 2.920788e-2 | 2.888335e-2 | 2.978371e-2 | 4.082746e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.588322e-2 | 8.588322e-2 | 8.588322e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.600230e0 | 1.600230e0 | 1.600230e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.268241e1 | 1.268109e1 | 1.268472e1 | 1.636452e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 2.967860e-2 | 2.935022e-2 | 3.026117e-2 | 4.130469e-4 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 8.642869e-2 | 8.642869e-2 | 8.642869e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.596938e0 | 1.596938e0 | 1.596938e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 1.273592e1 | 1.273477e1 | 1.273805e1 | 1.507856e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 2.920788e-2 | 2.888335e-2 | 2.978371e-2 | 4.082746e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.588322e-2 | 8.588322e-2 | 8.588322e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.600761e0 | 1.600625e0 | 1.600931e0 | 1.272147e-4 |
| 3 | final_plant_biomass_g | 3 | 7.769403e0 | 7.768239e0 | 7.771210e0 | 1.295501e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 2.959213e-2 | 2.927133e-2 | 3.015376e-2 | 3.984714e-4 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.019016e-2 | 8.019016e-2 | 8.019016e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.450722e0 | 1.449415e0 | 1.452022e0 | 1.064249e-3 |
| 4 | final_plant_biomass_g | 3 | 7.426789e0 | 7.424169e0 | 7.430283e0 | 2.571165e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.731482e-2 | 2.587172e-2 | 3.010941e-2 | 1.976425e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.271709e-2 | 8.271709e-2 | 8.271709e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.587963e-1 | 8.312500e-1 | 8.888889e-1 | 2.359976e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 1.450389e-15 |
| 5 | final_plant_biomass_g | 3 | 1.296831e1 | 1.295781e1 | 1.298529e1 | 1.211867e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.377132e-2 | 3.161926e-2 | 3.804159e-2 | 3.019574e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.278490e-2 | 9.278490e-2 | 9.278490e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 8.587963e-1 | 8.312500e-1 | 8.888889e-1 | 2.359976e-2 |
| 6 | ph_range | 3 | 1.389474e0 | 1.389474e0 | 1.389474e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.470158e0 | 9.465794e0 | 9.473353e0 | 3.194827e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.188111e-1 | 8.084247e-1 | 8.270742e-1 | 7.760256e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.767449e-1 | 1.767449e-1 | 1.767449e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 8.393939e-1 | 8.000000e-1 | 8.727273e-1 | 2.999847e-2 |
| 7 | ph_range | 3 | 1.424719e0 | 1.424719e0 | 1.424719e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.013979e1 | 1.013619e1 | 1.014165e1 | 2.547906e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.030922e-2 | 2.997628e-2 | 3.088336e-2 | 4.077017e-4 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.622062e-2 | 7.260564e-2 | 8.056606e-2 | 3.290618e-3 |
| 7 | shrimp_survival_fraction | 3 | 8.639660e-1 | 8.437500e-1 | 8.888889e-1 | 1.872601e-2 |
| 8 | ph_range | 3 | 1.596487e0 | 1.596487e0 | 1.596487e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 1.317391e1 | 1.317248e1 | 1.317596e1 | 1.483405e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 2.932173e-2 | 2.900545e-2 | 2.988138e-2 | 3.968496e-4 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 7.910809e-2 | 7.891079e-2 | 7.950271e-2 | 2.790367e-4 |
| 8 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.600980e0 | 1.600841e0 | 1.601143e0 | 1.243138e-4 |
| 9 | final_plant_biomass_g | 3 | 1.260156e1 | 1.259974e1 | 1.260362e1 | 1.590056e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 2.919686e-2 | 2.889563e-2 | 2.973531e-2 | 3.816330e-4 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.588322e-2 | 8.588322e-2 | 8.588322e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
