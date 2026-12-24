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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.316638e2 | 8.294900e2 | 8.358310e2 | 2.372778e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.087785e0 | 7.048743e0 | 7.140191e0 | 3.144504e-2 |
| 0 | min_do_mg_per_l | 5 | 8.153313e0 | 8.147741e0 | 8.160042e0 | 3.938033e-3 |
| 0 | ph_range | 5 | 1.632404e0 | 1.631947e0 | 1.632912e0 | 4.010335e-4 |
| 0 | shrimp_survival_fraction | 5 | 8.178534e-1 | 7.677419e-1 | 8.653846e-1 | 3.757941e-2 |
| 0 | final_adult_shrimp_count | 5 | 6.800000e0 | 6.000000e0 | 8.000000e0 | 9.797959e-1 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.186188e2 | 7.171872e2 | 7.208622e2 | 1.348014e0 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 6.830685e0 | 6.793970e0 | 6.858247e0 | 2.828861e-2 |
| 1 | min_do_mg_per_l | 5 | 8.164799e0 | 8.161467e0 | 8.167608e0 | 2.429955e-3 |
| 1 | ph_range | 5 | 1.632730e0 | 1.632346e0 | 1.633205e0 | 2.926718e-4 |
| 1 | shrimp_survival_fraction | 5 | 8.159179e-1 | 7.548387e-1 | 8.653846e-1 | 4.062403e-2 |
| 1 | final_adult_shrimp_count | 5 | 7.800000e0 | 6.000000e0 | 9.000000e0 | 1.166190e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.386482e2 | 9.349224e2 | 9.456336e2 | 3.871104e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.182896e0 | 7.149497e0 | 7.224801e0 | 2.459918e-2 |
| 2 | min_do_mg_per_l | 5 | 8.149355e0 | 8.144743e0 | 8.158692e0 | 5.079312e-3 |
| 2 | ph_range | 5 | 1.631381e0 | 1.630661e0 | 1.632650e0 | 6.706150e-4 |
| 2 | shrimp_survival_fraction | 5 | 8.204906e-1 | 7.677419e-1 | 8.653846e-1 | 3.761965e-2 |
| 2 | final_adult_shrimp_count | 5 | 6.600000e0 | 6.000000e0 | 8.000000e0 | 8.000000e-1 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.177679e2 | 8.154252e2 | 8.224574e2 | 2.555664e0 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.076551e0 | 7.045409e0 | 7.098693e0 | 1.894172e-2 |
| 3 | min_do_mg_per_l | 5 | 8.154717e0 | 8.150496e0 | 8.161070e0 | 3.699831e-3 |
| 3 | ph_range | 5 | 1.632118e0 | 1.631523e0 | 1.633141e0 | 6.111957e-4 |
| 3 | shrimp_survival_fraction | 5 | 8.159179e-1 | 7.580645e-1 | 8.653846e-1 | 4.026383e-2 |
| 3 | final_adult_shrimp_count | 5 | 7.200000e0 | 6.000000e0 | 8.000000e0 | 9.797959e-1 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 1.025350e3 | 1.021780e3 | 1.033348e3 | 4.135062e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.194677e0 | 7.152627e0 | 7.232345e0 | 2.539346e-2 |
| 4 | min_do_mg_per_l | 5 | 8.154285e0 | 8.148125e0 | 8.164026e0 | 5.855569e-3 |
| 4 | ph_range | 5 | 1.630961e0 | 1.630487e0 | 1.631180e0 | 2.573811e-4 |
| 4 | shrimp_survival_fraction | 5 | 8.256519e-1 | 7.903226e-1 | 8.653846e-1 | 3.132816e-2 |
| 4 | final_adult_shrimp_count | 5 | 7.000000e0 | 6.000000e0 | 9.000000e0 | 1.095445e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.291392e2 | 9.257990e2 | 9.366598e2 | 3.935590e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.181321e0 | 7.151760e0 | 7.230518e0 | 2.684966e-2 |
| 5 | min_do_mg_per_l | 5 | 8.149954e0 | 8.144382e0 | 8.159786e0 | 5.515786e-3 |
| 5 | ph_range | 5 | 1.631574e0 | 1.631080e0 | 1.631761e0 | 2.571882e-4 |
| 5 | shrimp_survival_fraction | 5 | 8.204906e-1 | 7.677419e-1 | 8.653846e-1 | 3.761965e-2 |
| 5 | final_adult_shrimp_count | 5 | 6.800000e0 | 6.000000e0 | 8.000000e0 | 7.483315e-1 |
