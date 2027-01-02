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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.736498e2 | 7.724780e2 | 7.752582e2 | 9.536893e-1 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 8.694615e0 | 8.634049e0 | 8.780540e0 | 5.328827e-2 |
| 0 | min_do_mg_per_l | 5 | 7.785181e0 | 7.776899e0 | 7.793713e0 | 6.023077e-3 |
| 0 | ph_range | 5 | 1.595774e0 | 1.593693e0 | 1.598484e0 | 1.730021e-3 |
| 0 | shrimp_survival_fraction | 5 | 4.601247e-1 | 4.285714e-1 | 5.062500e-1 | 2.747358e-2 |
| 0 | final_adult_shrimp_count | 5 | 3.340000e1 | 2.000000e1 | 4.400000e1 | 7.812810e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.885562e2 | 6.879291e2 | 6.892466e2 | 4.734559e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 8.565266e0 | 8.503181e0 | 8.652186e0 | 5.368900e-2 |
| 1 | min_do_mg_per_l | 5 | 7.787526e0 | 7.779410e0 | 7.795957e0 | 6.002660e-3 |
| 1 | ph_range | 5 | 1.601012e0 | 1.599162e0 | 1.603276e0 | 1.464734e-3 |
| 1 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 1 | final_adult_shrimp_count | 5 | 3.340000e1 | 2.000000e1 | 4.400000e1 | 7.812810e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.518489e2 | 8.500849e2 | 8.545522e2 | 1.525579e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 8.742736e0 | 8.687480e0 | 8.813001e0 | 4.689848e-2 |
| 2 | min_do_mg_per_l | 5 | 7.784302e0 | 7.776388e0 | 7.793189e0 | 5.718461e-3 |
| 2 | ph_range | 5 | 1.592283e0 | 1.590112e0 | 1.594999e0 | 1.806476e-3 |
| 2 | shrimp_survival_fraction | 5 | 4.709899e-1 | 4.387755e-1 | 5.000000e-1 | 2.346316e-2 |
| 2 | final_adult_shrimp_count | 5 | 3.360000e1 | 2.100000e1 | 4.400000e1 | 7.472617e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.643594e2 | 7.632988e2 | 7.659818e2 | 9.314262e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 8.700243e0 | 8.640954e0 | 8.785638e0 | 5.267736e-2 |
| 3 | min_do_mg_per_l | 5 | 7.784509e0 | 7.776020e0 | 7.793189e0 | 6.088554e-3 |
| 3 | ph_range | 5 | 1.598157e0 | 1.596141e0 | 1.600667e0 | 1.665427e-3 |
| 3 | shrimp_survival_fraction | 5 | 4.608049e-1 | 4.285714e-1 | 5.062500e-1 | 2.697411e-2 |
| 3 | final_adult_shrimp_count | 5 | 3.340000e1 | 2.000000e1 | 4.400000e1 | 7.812810e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.133622e2 | 9.109750e2 | 9.166314e2 | 1.886845e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 8.764188e0 | 8.710011e0 | 8.831506e0 | 4.538643e-2 |
| 4 | min_do_mg_per_l | 5 | 7.783861e0 | 7.775409e0 | 7.792956e0 | 5.951525e-3 |
| 4 | ph_range | 5 | 1.589577e0 | 1.588190e0 | 1.591198e0 | 1.025152e-3 |
| 4 | shrimp_survival_fraction | 5 | 4.728941e-1 | 4.353741e-1 | 4.937500e-1 | 2.481205e-2 |
| 4 | final_adult_shrimp_count | 5 | 3.360000e1 | 2.100000e1 | 4.400000e1 | 7.472617e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.464669e2 | 8.446892e2 | 8.487933e2 | 1.392447e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 8.747808e0 | 8.691711e0 | 8.816964e0 | 4.649278e-2 |
| 5 | min_do_mg_per_l | 5 | 7.783976e0 | 7.776029e0 | 7.792912e0 | 5.752637e-3 |
| 5 | ph_range | 5 | 1.594986e0 | 1.593459e0 | 1.596259e0 | 1.025741e-3 |
| 5 | shrimp_survival_fraction | 5 | 4.716678e-1 | 4.387755e-1 | 5.000000e-1 | 2.291390e-2 |
| 5 | final_adult_shrimp_count | 5 | 3.360000e1 | 2.100000e1 | 4.400000e1 | 7.472617e0 |
