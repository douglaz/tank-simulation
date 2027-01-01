# Experiment report

Scenario `medium_planted`, 120 days, 5 seeds per configuration.

30 runs, 0 failed an expectation or stopped with an error.

## water_change_schedule

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 0 | `water_change_interval_hours=168`, `water_change_percent=15.0` | 5/5 |
| 1 | `water_change_interval_hours=168`, `water_change_percent=30.0` | 5/5 |
| 2 | `water_change_interval_hours=336`, `water_change_percent=15.0` | 5/5 |
| 3 | `water_change_interval_hours=336`, `water_change_percent=30.0` | 5/5 |
| 4 | `water_change_interval_hours=672`, `water_change_percent=15.0` | 5/5 |
| 5 | `water_change_interval_hours=672`, `water_change_percent=30.0` | 5/5 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.363388e2 | 8.354783e2 | 8.378072e2 | 8.310046e-1 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 9.085468e0 | 9.046422e0 | 9.117840e0 | 2.397102e-2 |
| 0 | min_do_mg_per_l | 5 | 7.816649e0 | 7.815837e0 | 7.817674e0 | 5.962171e-4 |
| 0 | ph_range | 5 | 1.594574e0 | 1.594297e0 | 1.594827e0 | 1.750723e-4 |
| 0 | shrimp_survival_fraction | 5 | 4.232234e-1 | 3.383459e-1 | 5.231481e-1 | 6.021154e-2 |
| 0 | final_adult_shrimp_count | 5 | 1.900000e1 | 1.400000e1 | 2.100000e1 | 2.529822e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.240445e2 | 7.220929e2 | 7.250524e2 | 1.027663e0 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 8.950984e0 | 8.900345e0 | 8.989251e0 | 2.998598e-2 |
| 1 | min_do_mg_per_l | 5 | 7.817396e0 | 7.809981e0 | 7.822623e0 | 4.317498e-3 |
| 1 | ph_range | 5 | 1.600933e0 | 1.600698e0 | 1.601305e0 | 2.038062e-4 |
| 1 | shrimp_survival_fraction | 5 | 4.029017e-1 | 2.924528e-1 | 5.050000e-1 | 7.299420e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.600000e1 | 2.600000e1 | 3.200000e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.398100e2 | 9.385412e2 | 9.423780e2 | 1.392644e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 9.125072e0 | 9.094619e0 | 9.158060e0 | 2.376060e-2 |
| 2 | min_do_mg_per_l | 5 | 7.814519e0 | 7.812091e0 | 7.816237e0 | 1.635384e-3 |
| 2 | ph_range | 5 | 1.588696e0 | 1.586219e0 | 1.590992e0 | 1.689364e-3 |
| 2 | shrimp_survival_fraction | 5 | 4.257789e-1 | 3.421053e-1 | 5.000000e-1 | 5.830724e-2 |
| 2 | final_adult_shrimp_count | 5 | 1.980000e1 | 1.400000e1 | 2.200000e1 | 2.993326e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.239265e2 | 8.229121e2 | 8.251445e2 | 7.360650e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 9.083346e0 | 9.049809e0 | 9.113974e0 | 2.037786e-2 |
| 3 | min_do_mg_per_l | 5 | 7.815221e0 | 7.811404e0 | 7.819299e0 | 2.566078e-3 |
| 3 | ph_range | 5 | 1.597256e0 | 1.596887e0 | 1.597614e0 | 2.845118e-4 |
| 3 | shrimp_survival_fraction | 5 | 4.207301e-1 | 3.383459e-1 | 5.050000e-1 | 5.404747e-2 |
| 3 | final_adult_shrimp_count | 5 | 1.920000e1 | 1.600000e1 | 2.000000e1 | 1.600000e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 1.021897e3 | 1.020338e3 | 1.024890e3 | 1.579963e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 9.135943e0 | 9.103079e0 | 9.176259e0 | 2.863654e-2 |
| 4 | min_do_mg_per_l | 5 | 7.813641e0 | 7.812098e0 | 7.815462e0 | 1.291125e-3 |
| 4 | ph_range | 5 | 1.585330e0 | 1.582559e0 | 1.588303e0 | 1.866409e-3 |
| 4 | shrimp_survival_fraction | 5 | 4.208390e-1 | 3.835616e-1 | 5.092593e-1 | 4.584039e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.400000e1 | 2.300000e1 | 3.382307e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.323579e2 | 9.310061e2 | 9.338964e2 | 1.116559e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 9.123103e0 | 9.091433e0 | 9.146707e0 | 2.137584e-2 |
| 5 | min_do_mg_per_l | 5 | 7.815020e0 | 7.812463e0 | 7.817563e0 | 1.716077e-3 |
| 5 | ph_range | 5 | 1.592032e0 | 1.591023e0 | 1.594218e0 | 1.178325e-3 |
| 5 | shrimp_survival_fraction | 5 | 4.119821e-1 | 3.082707e-1 | 5.000000e-1 | 7.185940e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.000000e1 | 1.400000e1 | 2.300000e1 | 3.162278e0 |
