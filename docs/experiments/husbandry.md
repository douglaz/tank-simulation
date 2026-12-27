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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.651851e2 | 7.631485e2 | 7.676569e2 | 1.680718e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.311730e0 | 7.284166e0 | 7.340023e0 | 1.895422e-2 |
| 0 | min_do_mg_per_l | 5 | 8.271642e0 | 8.264293e0 | 8.275914e0 | 4.022750e-3 |
| 0 | ph_range | 5 | 1.597113e0 | 1.596624e0 | 1.597566e0 | 3.619200e-4 |
| 0 | shrimp_survival_fraction | 5 | 3.604659e-1 | 2.801205e-1 | 4.380665e-1 | 5.001345e-2 |
| 0 | final_adult_shrimp_count | 5 | 2.120000e1 | 1.900000e1 | 2.400000e1 | 1.600000e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.814314e2 | 6.808021e2 | 6.816603e2 | 3.175809e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.103818e0 | 7.080519e0 | 7.113103e0 | 1.222900e-2 |
| 1 | min_do_mg_per_l | 5 | 8.276453e0 | 8.275168e0 | 8.277826e0 | 1.023307e-3 |
| 1 | ph_range | 5 | 1.600507e0 | 1.600111e0 | 1.601118e0 | 4.124787e-4 |
| 1 | shrimp_survival_fraction | 5 | 3.823101e-1 | 3.611111e-1 | 4.218289e-1 | 2.149668e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.800000e1 | 2.400000e1 | 2.497999e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.438922e2 | 8.410121e2 | 8.474342e2 | 2.444954e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.409377e0 | 7.383880e0 | 7.436390e0 | 2.195322e-2 |
| 2 | min_do_mg_per_l | 5 | 8.268404e0 | 8.262167e0 | 8.272168e0 | 4.040014e-3 |
| 2 | ph_range | 5 | 1.596624e0 | 1.596624e0 | 1.596624e0 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 5 | 3.644684e-1 | 3.016304e-1 | 4.320242e-1 | 4.534376e-2 |
| 2 | final_adult_shrimp_count | 5 | 2.160000e1 | 1.900000e1 | 2.400000e1 | 2.059126e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.549511e2 | 7.533183e2 | 7.559324e2 | 8.774645e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.314375e0 | 7.283013e0 | 7.341843e0 | 1.961791e-2 |
| 3 | min_do_mg_per_l | 5 | 8.270685e0 | 8.265217e0 | 8.275477e0 | 3.977118e-3 |
| 3 | ph_range | 5 | 1.598536e0 | 1.597847e0 | 1.598973e0 | 3.877654e-4 |
| 3 | shrimp_survival_fraction | 5 | 3.612311e-1 | 3.279743e-1 | 4.240688e-1 | 3.422097e-2 |
| 3 | final_adult_shrimp_count | 5 | 2.120000e1 | 2.000000e1 | 2.400000e1 | 1.469694e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.076255e2 | 9.038155e2 | 9.117206e2 | 2.966249e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.457369e0 | 7.423982e0 | 7.487920e0 | 2.345948e-2 |
| 4 | min_do_mg_per_l | 5 | 8.268506e0 | 8.260989e0 | 8.273513e0 | 4.255068e-3 |
| 4 | ph_range | 5 | 1.596624e0 | 1.596624e0 | 1.596624e0 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 5 | 3.632726e-1 | 3.162393e-1 | 4.229607e-1 | 3.905553e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.140000e1 | 1.900000e1 | 2.500000e1 | 1.959592e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.376644e2 | 8.345887e2 | 8.416293e2 | 2.683711e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.413661e0 | 7.388410e0 | 7.438869e0 | 2.097705e-2 |
| 5 | min_do_mg_per_l | 5 | 8.267537e0 | 8.260883e0 | 8.271899e0 | 5.010633e-3 |
| 5 | ph_range | 5 | 1.596886e0 | 1.596624e0 | 1.597277e0 | 2.938064e-4 |
| 5 | shrimp_survival_fraction | 5 | 3.612190e-1 | 2.801205e-1 | 4.320242e-1 | 5.172940e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.100000e1 | 1.900000e1 | 2.400000e1 | 1.673320e0 |
