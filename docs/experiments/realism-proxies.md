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
| 0 | ph_range | 3 | 1.598113e0 | 1.597857e0 | 1.598310e0 | 1.897336e-4 |
| 0 | final_plant_biomass_g | 3 | 1.274051e1 | 1.273636e1 | 1.274580e1 | 3.938065e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.202450e-2 | 3.032272e-2 | 3.368132e-2 | 1.371515e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.885967e-2 | 8.885967e-2 | 8.885967e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 1 | ph_range | 3 | 1.601260e0 | 1.600975e0 | 1.601520e0 | 2.231912e-4 |
| 1 | final_plant_biomass_g | 3 | 1.271608e1 | 1.271148e1 | 1.272165e1 | 4.208459e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.436037e-2 | 3.237329e-2 | 3.622444e-2 | 1.574630e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.030268e-2 | 9.030268e-2 | 9.030268e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 2 | ph_range | 3 | 1.598108e0 | 1.597855e0 | 1.598301e0 | 1.870493e-4 |
| 2 | final_plant_biomass_g | 3 | 1.273939e1 | 1.273524e1 | 1.274465e1 | 3.921649e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.199985e-2 | 3.031275e-2 | 3.364926e-2 | 1.362384e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.883977e-2 | 8.883977e-2 | 8.883977e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 3 | ph_range | 3 | 1.603125e0 | 1.602881e0 | 1.603452e0 | 2.406001e-4 |
| 3 | final_plant_biomass_g | 3 | 7.757911e0 | 7.754373e0 | 7.762239e0 | 3.259533e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.226574e-2 | 3.089355e-2 | 3.392743e-2 | 1.255378e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.313950e-2 | 8.313950e-2 | 8.313950e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 4 | ph_range | 3 | 1.475802e0 | 1.468206e0 | 1.483676e0 | 6.318810e-3 |
| 4 | final_plant_biomass_g | 3 | 7.399653e0 | 7.395277e0 | 7.403793e0 | 3.480486e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.838303e-2 | 2.708863e-2 | 2.916663e-2 | 9.220255e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.687433e-2 | 8.687433e-2 | 8.687433e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.493056e-1 | 6.740741e-1 | 7.925926e-1 | 5.339785e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 3.350348e-15 |
| 5 | final_plant_biomass_g | 3 | 1.298435e1 | 1.297521e1 | 1.300008e1 | 1.117426e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.491862e-2 | 3.330567e-2 | 3.626290e-2 | 1.222143e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.622162e-2 | 9.622162e-2 | 9.622162e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.555556e-1 | 6.740741e-1 | 8.000000e-1 | 5.769541e-2 |
| 6 | ph_range | 3 | 1.384047e0 | 1.384047e0 | 1.384047e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.489396e0 | 9.485382e0 | 9.494067e0 | 3.576020e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.789493e-1 | 8.600554e-1 | 9.039873e-1 | 1.845383e-2 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.788789e-1 | 1.788789e-1 | 1.788789e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 6.636364e-1 | 6.181818e-1 | 7.000000e-1 | 3.401507e-2 |
| 7 | ph_range | 3 | 1.432356e0 | 1.427290e0 | 1.439231e0 | 5.039581e-3 |
| 7 | final_plant_biomass_g | 3 | 1.016347e1 | 1.016303e1 | 1.016435e1 | 6.214687e-4 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.310769e-2 | 3.154268e-2 | 3.472334e-2 | 1.298992e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.844974e-2 | 7.652431e-2 | 8.073147e-2 | 1.735945e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.469136e-1 | 7.000000e-1 | 7.925926e-1 | 3.781085e-2 |
| 8 | ph_range | 3 | 1.597167e0 | 1.596848e0 | 1.597492e0 | 2.627250e-4 |
| 8 | final_plant_biomass_g | 3 | 1.318247e1 | 1.317863e1 | 1.318672e1 | 3.316322e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.185935e-2 | 3.038170e-2 | 3.345161e-2 | 1.255902e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.179922e-2 | 8.179922e-2 | 8.179922e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 9 | ph_range | 3 | 1.602743e0 | 1.602491e0 | 1.602973e0 | 1.975543e-4 |
| 9 | final_plant_biomass_g | 3 | 1.260862e1 | 1.260633e1 | 1.261287e1 | 3.005981e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.181485e-2 | 3.012043e-2 | 3.351755e-2 | 1.386879e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.885967e-2 | 8.885967e-2 | 8.885967e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
