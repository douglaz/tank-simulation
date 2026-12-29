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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.641395e2 | 7.634585e2 | 7.647270e2 | 5.251000e-1 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.464975e0 | 7.415163e0 | 7.501473e0 | 2.867359e-2 |
| 0 | min_do_mg_per_l | 5 | 8.233620e0 | 8.232438e0 | 8.236707e0 | 1.627243e-3 |
| 0 | ph_range | 5 | 1.604421e0 | 1.603725e0 | 1.604893e0 | 4.076000e-4 |
| 0 | shrimp_survival_fraction | 5 | 3.908808e-1 | 3.220859e-1 | 4.875622e-1 | 5.404739e-2 |
| 0 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.700000e1 | 2.200000e1 | 1.854724e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.806474e2 | 6.800501e2 | 6.810561e2 | 3.525171e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.260273e0 | 7.221160e0 | 7.307305e0 | 2.918565e-2 |
| 1 | min_do_mg_per_l | 5 | 8.238651e0 | 8.236798e0 | 8.240245e0 | 1.163121e-3 |
| 1 | ph_range | 5 | 1.607723e0 | 1.607268e0 | 1.608328e0 | 3.642525e-4 |
| 1 | shrimp_survival_fraction | 5 | 3.813742e-1 | 3.024055e-1 | 4.700000e-1 | 6.181952e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.080000e1 | 1.700000e1 | 2.300000e1 | 2.135416e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.435373e2 | 8.422468e2 | 8.448228e2 | 9.120726e-1 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.558898e0 | 7.491138e0 | 7.596223e0 | 3.737524e-2 |
| 2 | min_do_mg_per_l | 5 | 8.230937e0 | 8.228981e0 | 8.234785e0 | 1.997801e-3 |
| 2 | ph_range | 5 | 1.601605e0 | 1.600915e0 | 1.602618e0 | 5.631008e-4 |
| 2 | shrimp_survival_fraction | 5 | 3.868311e-1 | 3.224638e-1 | 4.726368e-1 | 4.863264e-2 |
| 2 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.700000e1 | 2.300000e1 | 2.059126e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.544581e2 | 7.535799e2 | 7.551768e2 | 6.148967e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.470398e0 | 7.443903e0 | 7.506562e0 | 2.278701e-2 |
| 3 | min_do_mg_per_l | 5 | 8.233115e0 | 8.229650e0 | 8.236259e0 | 2.385346e-3 |
| 3 | ph_range | 5 | 1.605913e0 | 1.605243e0 | 1.606564e0 | 4.188426e-4 |
| 3 | shrimp_survival_fraction | 5 | 3.748883e-1 | 2.845188e-1 | 4.900000e-1 | 6.741866e-2 |
| 3 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.700000e1 | 2.300000e1 | 1.959592e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.073792e2 | 9.059533e2 | 9.086215e2 | 9.444642e-1 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.614188e0 | 7.565460e0 | 7.640434e0 | 2.703361e-2 |
| 4 | min_do_mg_per_l | 5 | 8.228443e0 | 8.225474e0 | 8.233609e0 | 2.754206e-3 |
| 4 | ph_range | 5 | 1.599914e0 | 1.599914e0 | 1.599914e0 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 5 | 3.866257e-1 | 3.297101e-1 | 4.776119e-1 | 4.918347e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.020000e1 | 1.700000e1 | 2.200000e1 | 1.720465e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.370302e2 | 8.360736e2 | 8.383603e2 | 8.181513e-1 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.567481e0 | 7.545705e0 | 7.595191e0 | 1.768444e-2 |
| 5 | min_do_mg_per_l | 5 | 8.230476e0 | 8.228590e0 | 8.234526e0 | 2.078301e-3 |
| 5 | ph_range | 5 | 1.602971e0 | 1.602367e0 | 1.603452e0 | 3.774586e-4 |
| 5 | shrimp_survival_fraction | 5 | 3.871149e-1 | 3.181818e-1 | 4.726368e-1 | 4.984747e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.020000e1 | 1.700000e1 | 2.200000e1 | 1.720465e0 |
