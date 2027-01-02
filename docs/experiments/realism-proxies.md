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
| 0 | ph_range | 3 | 1.593426e0 | 1.592522e0 | 1.593978e0 | 6.448546e-4 |
| 0 | final_plant_biomass_g | 3 | 1.408678e1 | 1.407829e1 | 1.409123e1 | 6.003581e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.857608e-2 | 3.734865e-2 | 3.955433e-2 | 9.175426e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.006113e-1 | 9.961692e-2 | 1.023892e-1 | 1.260140e-3 |
| 0 | shrimp_survival_fraction | 3 | 6.888163e-1 | 6.370370e-1 | 7.294118e-1 | 3.853206e-2 |
| 1 | ph_range | 3 | 1.597281e0 | 1.596346e0 | 1.597853e0 | 6.665895e-4 |
| 1 | final_plant_biomass_g | 3 | 1.411837e1 | 1.410945e1 | 1.412363e1 | 6.339977e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 4.122636e-2 | 3.988947e-2 | 4.231492e-2 | 1.005633e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.035234e-1 | 1.025025e-1 | 1.054124e-1 | 1.337189e-3 |
| 1 | shrimp_survival_fraction | 3 | 6.888163e-1 | 6.370370e-1 | 7.294118e-1 | 3.853206e-2 |
| 2 | ph_range | 3 | 1.593414e0 | 1.592517e0 | 1.593954e0 | 6.383632e-4 |
| 2 | final_plant_biomass_g | 3 | 1.408534e1 | 1.407691e1 | 1.408977e1 | 5.965631e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.856852e-2 | 3.734832e-2 | 3.953840e-2 | 9.114492e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.005620e-1 | 9.958884e-2 | 1.023233e-1 | 1.247690e-3 |
| 2 | shrimp_survival_fraction | 3 | 6.888163e-1 | 6.370370e-1 | 7.294118e-1 | 3.853206e-2 |
| 3 | ph_range | 3 | 1.596328e0 | 1.595680e0 | 1.596933e0 | 5.123141e-4 |
| 3 | final_plant_biomass_g | 3 | 9.250950e0 | 9.244336e0 | 9.254681e0 | 4.689435e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.814673e-2 | 3.696845e-2 | 3.904725e-2 | 8.710968e-4 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 9.810163e-2 | 9.623741e-2 | 1.003346e-1 | 1.692857e-3 |
| 3 | shrimp_survival_fraction | 3 | 6.888163e-1 | 6.370370e-1 | 7.294118e-1 | 3.853206e-2 |
| 4 | ph_range | 3 | 1.405634e0 | 1.398908e0 | 1.409764e0 | 4.796873e-3 |
| 4 | final_plant_biomass_g | 3 | 8.414166e0 | 8.410551e0 | 8.419167e0 | 3.651132e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.334044e-2 | 3.256649e-2 | 3.382452e-2 | 5.529823e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 9.274574e-2 | 9.274574e-2 | 9.274574e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 6.888163e-1 | 6.370370e-1 | 7.294118e-1 | 3.853206e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 2.216742e-15 |
| 5 | final_plant_biomass_g | 3 | 1.447485e1 | 1.446679e1 | 1.448582e1 | 8.034907e-3 |
| 5 | peak_tan_mg_n_per_l | 3 | 4.097890e-2 | 4.092595e-2 | 4.106939e-2 | 6.429816e-5 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.081697e-1 | 1.075303e-1 | 1.087617e-1 | 5.038232e-4 |
| 5 | shrimp_survival_fraction | 3 | 6.789661e-1 | 6.181818e-1 | 7.363636e-1 | 4.830692e-2 |
| 6 | ph_range | 3 | 1.218234e0 | 1.218234e0 | 1.218234e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 1.028954e1 | 1.028615e1 | 1.029161e1 | 2.416090e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.279141e0 | 1.263839e0 | 1.299713e0 | 1.511225e-2 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 2.102830e-1 | 2.073142e-1 | 2.132259e-1 | 2.413490e-3 |
| 6 | shrimp_survival_fraction | 3 | 6.616246e-1 | 6.117647e-1 | 7.142857e-1 | 4.190087e-2 |
| 7 | ph_range | 3 | 1.603961e0 | 1.603595e0 | 1.604178e0 | 2.603548e-4 |
| 7 | final_plant_biomass_g | 3 | 1.279150e1 | 1.278284e1 | 1.279753e1 | 6.280331e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.273339e-2 | 3.166869e-2 | 3.469873e-2 | 1.391316e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.304585e-2 | 6.956658e-2 | 7.837680e-2 | 3.827665e-3 |
| 7 | shrimp_survival_fraction | 3 | 6.916221e-1 | 6.363636e-1 | 7.294118e-1 | 3.994461e-2 |
| 8 | ph_range | 3 | 1.589593e0 | 1.588288e0 | 1.590274e0 | 9.230526e-4 |
| 8 | final_plant_biomass_g | 3 | 1.458787e1 | 1.458102e1 | 1.459309e1 | 5.059875e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.787851e-2 | 3.702190e-2 | 3.935327e-2 | 1.047350e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 9.605502e-2 | 9.482406e-2 | 9.837238e-2 | 1.639680e-3 |
| 8 | shrimp_survival_fraction | 3 | 6.916221e-1 | 6.363636e-1 | 7.294118e-1 | 3.994461e-2 |
| 9 | ph_range | 3 | 1.598566e0 | 1.597875e0 | 1.599102e0 | 5.127828e-4 |
| 9 | final_plant_biomass_g | 3 | 1.393999e1 | 1.393385e1 | 1.394456e1 | 4.508872e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.863717e-2 | 3.752417e-2 | 3.951150e-2 | 8.286904e-4 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.015885e-1 | 9.873927e-2 | 1.044139e-1 | 2.316701e-3 |
| 9 | shrimp_survival_fraction | 3 | 6.888163e-1 | 6.370370e-1 | 7.294118e-1 | 3.853206e-2 |
