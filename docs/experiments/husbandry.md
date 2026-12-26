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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.147284e2 | 8.116948e2 | 8.210761e2 | 3.521763e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.503362e0 | 7.454603e0 | 7.612095e0 | 5.797658e-2 |
| 0 | min_do_mg_per_l | 5 | 8.327526e0 | 8.320899e0 | 8.331252e0 | 3.758559e-3 |
| 0 | ph_range | 5 | 1.648367e0 | 1.647247e0 | 1.650205e0 | 9.828766e-4 |
| 0 | shrimp_survival_fraction | 5 | 8.747537e-1 | 8.553191e-1 | 9.087719e-1 | 1.951480e-2 |
| 0 | final_adult_shrimp_count | 5 | 7.200000e0 | 4.000000e0 | 9.000000e0 | 1.720465e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.088815e2 | 7.070102e2 | 7.111039e2 | 1.606462e0 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.247034e0 | 7.195349e0 | 7.290014e0 | 3.862479e-2 |
| 1 | min_do_mg_per_l | 5 | 8.334167e0 | 8.325887e0 | 8.338398e0 | 4.376524e-3 |
| 1 | ph_range | 5 | 1.647123e0 | 1.646328e0 | 1.647907e0 | 6.925488e-4 |
| 1 | shrimp_survival_fraction | 5 | 8.756680e-1 | 8.548387e-1 | 9.052632e-1 | 1.783509e-2 |
| 1 | final_adult_shrimp_count | 5 | 7.400000e0 | 6.000000e0 | 9.000000e0 | 1.019804e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.142721e2 | 9.103506e2 | 9.235380e2 | 5.029435e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.600122e0 | 7.555339e0 | 7.699641e0 | 5.312471e-2 |
| 2 | min_do_mg_per_l | 5 | 8.325219e0 | 8.318325e0 | 8.329031e0 | 3.861485e-3 |
| 2 | ph_range | 5 | 1.649829e0 | 1.647810e0 | 1.652896e0 | 1.813537e-3 |
| 2 | shrimp_survival_fraction | 5 | 8.789504e-1 | 8.612903e-1 | 9.087719e-1 | 1.664657e-2 |
| 2 | final_adult_shrimp_count | 5 | 7.200000e0 | 4.000000e0 | 9.000000e0 | 1.720465e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.023150e2 | 7.996011e2 | 8.092495e2 | 3.688649e0 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.507524e0 | 7.460030e0 | 7.626344e0 | 6.182529e-2 |
| 3 | min_do_mg_per_l | 5 | 8.327816e0 | 8.320361e0 | 8.331782e0 | 4.092233e-3 |
| 3 | ph_range | 5 | 1.649265e0 | 1.647115e0 | 1.652019e0 | 1.702975e-3 |
| 3 | shrimp_survival_fraction | 5 | 8.747537e-1 | 8.553191e-1 | 9.087719e-1 | 1.951480e-2 |
| 3 | final_adult_shrimp_count | 5 | 7.200000e0 | 4.000000e0 | 9.000000e0 | 1.720465e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.937447e2 | 9.893104e2 | 1.004699e3 | 5.583359e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.632110e0 | 7.597822e0 | 7.733977e0 | 5.121022e-2 |
| 4 | min_do_mg_per_l | 5 | 8.326092e0 | 8.320829e0 | 8.330671e0 | 3.132612e-3 |
| 4 | ph_range | 5 | 1.650033e0 | 1.648704e0 | 1.651612e0 | 9.540972e-4 |
| 4 | shrimp_survival_fraction | 5 | 8.823573e-1 | 8.612903e-1 | 9.161290e-1 | 1.875944e-2 |
| 4 | final_adult_shrimp_count | 5 | 7.200000e0 | 4.000000e0 | 9.000000e0 | 1.720465e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.060298e2 | 9.029047e2 | 9.160088e2 | 5.035611e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.596183e0 | 7.557641e0 | 7.701454e0 | 5.331464e-2 |
| 5 | min_do_mg_per_l | 5 | 8.325304e0 | 8.318816e0 | 8.329643e0 | 4.260810e-3 |
| 5 | ph_range | 5 | 1.649760e0 | 1.648850e0 | 1.650725e0 | 6.611346e-4 |
| 5 | shrimp_survival_fraction | 5 | 8.804218e-1 | 8.612903e-1 | 9.161290e-1 | 1.932689e-2 |
| 5 | final_adult_shrimp_count | 5 | 7.400000e0 | 4.000000e0 | 9.000000e0 | 1.743560e0 |
