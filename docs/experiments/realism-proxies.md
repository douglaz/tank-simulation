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
| 0 | ph_range | 3 | 1.597177e0 | 1.597177e0 | 1.597177e0 | 0.000000e0 |
| 0 | final_plant_biomass_g | 3 | 1.273807e1 | 1.273689e1 | 1.274021e1 | 1.515096e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 2.920510e-2 | 2.888063e-2 | 2.978092e-2 | 4.082552e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.589054e-2 | 8.589054e-2 | 8.589054e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.600491e0 | 1.600491e0 | 1.600491e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.268406e1 | 1.268274e1 | 1.268637e1 | 1.638052e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 2.967499e-2 | 2.934662e-2 | 3.025759e-2 | 4.130734e-4 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 8.643836e-2 | 8.643836e-2 | 8.643836e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.597177e0 | 1.597177e0 | 1.597177e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 1.273807e1 | 1.273689e1 | 1.274021e1 | 1.515096e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 2.920510e-2 | 2.888063e-2 | 2.978092e-2 | 4.082552e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.589054e-2 | 8.589054e-2 | 8.589054e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.601191e0 | 1.601049e0 | 1.601361e0 | 1.289410e-4 |
| 3 | final_plant_biomass_g | 3 | 7.772816e0 | 7.771653e0 | 7.774610e0 | 1.287035e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 2.959139e-2 | 2.927077e-2 | 3.015293e-2 | 3.984028e-4 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.020052e-2 | 8.020052e-2 | 8.020052e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.450894e0 | 1.449584e0 | 1.452199e0 | 1.067630e-3 |
| 4 | final_plant_biomass_g | 3 | 7.427090e0 | 7.424481e0 | 7.430573e0 | 2.562464e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.731505e-2 | 2.587196e-2 | 3.010964e-2 | 1.976427e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.271649e-2 | 8.271649e-2 | 8.271649e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.587963e-1 | 8.312500e-1 | 8.888889e-1 | 2.359976e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 1.450389e-15 |
| 5 | final_plant_biomass_g | 3 | 1.296906e1 | 1.295856e1 | 1.298604e1 | 1.211763e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.376539e-2 | 3.161291e-2 | 3.803659e-2 | 3.020224e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.279737e-2 | 9.279737e-2 | 9.279737e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 8.587963e-1 | 8.312500e-1 | 8.888889e-1 | 2.359976e-2 |
| 6 | ph_range | 3 | 1.389488e0 | 1.389488e0 | 1.389488e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.470321e0 | 9.465955e0 | 9.473517e0 | 3.195689e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.187979e-1 | 8.084116e-1 | 8.270609e-1 | 7.760163e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.767449e-1 | 1.767449e-1 | 1.767449e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 8.393939e-1 | 8.000000e-1 | 8.727273e-1 | 2.999847e-2 |
| 7 | ph_range | 3 | 1.424623e0 | 1.424623e0 | 1.424623e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.013980e1 | 1.013620e1 | 1.014166e1 | 2.548030e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.030896e-2 | 2.997602e-2 | 3.088309e-2 | 4.077008e-4 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.621915e-2 | 7.260431e-2 | 8.056451e-2 | 3.290538e-3 |
| 7 | shrimp_survival_fraction | 3 | 8.639660e-1 | 8.437500e-1 | 8.888889e-1 | 1.872601e-2 |
| 8 | ph_range | 3 | 1.596828e0 | 1.596828e0 | 1.596828e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 1.317567e1 | 1.317422e1 | 1.317773e1 | 1.494776e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 2.931968e-2 | 2.900348e-2 | 2.987930e-2 | 3.968236e-4 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 7.911552e-2 | 7.891707e-2 | 7.951242e-2 | 2.806539e-4 |
| 8 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.601263e0 | 1.601122e0 | 1.601425e0 | 1.245863e-4 |
| 9 | final_plant_biomass_g | 3 | 1.260429e1 | 1.260248e1 | 1.260633e1 | 1.578786e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 2.919645e-2 | 2.889524e-2 | 2.973492e-2 | 3.816489e-4 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.589054e-2 | 8.589054e-2 | 8.589054e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 8.567901e-1 | 8.296296e-1 | 8.888889e-1 | 2.444320e-2 |
