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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.651850e2 | 7.631482e2 | 7.676568e2 | 1.680729e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.311745e0 | 7.284188e0 | 7.340024e0 | 1.894754e-2 |
| 0 | min_do_mg_per_l | 5 | 8.271636e0 | 8.264282e0 | 8.275906e0 | 4.024478e-3 |
| 0 | ph_range | 5 | 1.597113e0 | 1.596624e0 | 1.597566e0 | 3.619200e-4 |
| 0 | shrimp_survival_fraction | 5 | 3.604659e-1 | 2.801205e-1 | 4.380665e-1 | 5.001345e-2 |
| 0 | final_adult_shrimp_count | 5 | 2.120000e1 | 1.900000e1 | 2.400000e1 | 1.600000e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.814317e2 | 6.808025e2 | 6.816602e2 | 3.175784e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.103856e0 | 7.080539e0 | 7.113122e0 | 1.223251e-2 |
| 1 | min_do_mg_per_l | 5 | 8.276440e0 | 8.275100e0 | 8.277831e0 | 1.040971e-3 |
| 1 | ph_range | 5 | 1.600507e0 | 1.600111e0 | 1.601118e0 | 4.124787e-4 |
| 1 | shrimp_survival_fraction | 5 | 3.823101e-1 | 3.611111e-1 | 4.218289e-1 | 2.149668e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.800000e1 | 2.400000e1 | 2.497999e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.438929e2 | 8.410142e2 | 8.474342e2 | 2.444311e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.409416e0 | 7.383959e0 | 7.436464e0 | 2.194845e-2 |
| 2 | min_do_mg_per_l | 5 | 8.268398e0 | 8.262175e0 | 8.272159e0 | 4.034107e-3 |
| 2 | ph_range | 5 | 1.596624e0 | 1.596624e0 | 1.596624e0 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 5 | 3.644684e-1 | 3.016304e-1 | 4.320242e-1 | 4.534376e-2 |
| 2 | final_adult_shrimp_count | 5 | 2.160000e1 | 1.900000e1 | 2.400000e1 | 2.059126e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.549519e2 | 7.533185e2 | 7.559323e2 | 8.775163e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.314408e0 | 7.283036e0 | 7.341897e0 | 1.962804e-2 |
| 3 | min_do_mg_per_l | 5 | 8.270683e0 | 8.265222e0 | 8.275469e0 | 3.972250e-3 |
| 3 | ph_range | 5 | 1.598536e0 | 1.597847e0 | 1.598973e0 | 3.877654e-4 |
| 3 | shrimp_survival_fraction | 5 | 3.612311e-1 | 3.279743e-1 | 4.240688e-1 | 3.422097e-2 |
| 3 | final_adult_shrimp_count | 5 | 2.120000e1 | 2.000000e1 | 2.400000e1 | 1.469694e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.076262e2 | 9.038178e2 | 9.117206e2 | 2.965693e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.457407e0 | 7.424063e0 | 7.487992e0 | 2.345257e-2 |
| 4 | min_do_mg_per_l | 5 | 8.268505e0 | 8.260978e0 | 8.273504e0 | 4.257061e-3 |
| 4 | ph_range | 5 | 1.596624e0 | 1.596624e0 | 1.596624e0 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 5 | 3.632726e-1 | 3.162393e-1 | 4.229607e-1 | 3.905553e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.140000e1 | 1.900000e1 | 2.500000e1 | 1.959592e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.376652e2 | 8.345912e2 | 8.416293e2 | 2.683202e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.413706e0 | 7.388494e0 | 7.438870e0 | 2.096794e-2 |
| 5 | min_do_mg_per_l | 5 | 8.267517e0 | 8.260891e0 | 8.271899e0 | 4.993782e-3 |
| 5 | ph_range | 5 | 1.596886e0 | 1.596624e0 | 1.597277e0 | 2.938064e-4 |
| 5 | shrimp_survival_fraction | 5 | 3.612190e-1 | 2.801205e-1 | 4.320242e-1 | 5.172940e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.100000e1 | 1.900000e1 | 2.400000e1 | 1.673320e0 |
