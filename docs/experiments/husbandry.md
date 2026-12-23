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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.315443e2 | 8.295841e2 | 8.331254e2 | 1.258243e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.079419e0 | 7.044474e0 | 7.131930e0 | 2.912024e-2 |
| 0 | min_do_mg_per_l | 5 | 8.155708e0 | 8.149822e0 | 8.164954e0 | 5.152924e-3 |
| 0 | ph_range | 5 | 1.632375e0 | 1.632074e0 | 1.632887e0 | 2.898005e-4 |
| 0 | shrimp_survival_fraction | 5 | 8.173741e-1 | 7.806452e-1 | 8.526316e-1 | 2.660598e-2 |
| 0 | final_adult_shrimp_count | 5 | 7.000000e0 | 6.000000e0 | 8.000000e0 | 6.324555e-1 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.188256e2 | 7.177475e2 | 7.196704e2 | 7.315293e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 6.849821e0 | 6.820635e0 | 6.881964e0 | 1.960684e-2 |
| 1 | min_do_mg_per_l | 5 | 8.161205e0 | 8.157867e0 | 8.167487e0 | 3.395701e-3 |
| 1 | ph_range | 5 | 1.632980e0 | 1.632471e0 | 1.633476e0 | 3.542623e-4 |
| 1 | shrimp_survival_fraction | 5 | 8.121562e-1 | 7.578947e-1 | 8.631579e-1 | 3.668334e-2 |
| 1 | final_adult_shrimp_count | 5 | 7.200000e0 | 6.000000e0 | 8.000000e0 | 7.483315e-1 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.378383e2 | 9.348436e2 | 9.404942e2 | 2.380642e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.150283e0 | 7.129697e0 | 7.193363e0 | 2.263050e-2 |
| 2 | min_do_mg_per_l | 5 | 8.155711e0 | 8.147386e0 | 8.164729e0 | 6.918432e-3 |
| 2 | ph_range | 5 | 1.631499e0 | 1.631162e0 | 1.632031e0 | 3.047891e-4 |
| 2 | shrimp_survival_fraction | 5 | 8.119298e-1 | 7.806452e-1 | 8.456140e-1 | 2.398814e-2 |
| 2 | final_adult_shrimp_count | 5 | 7.400000e0 | 6.000000e0 | 8.000000e0 | 8.000000e-1 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.175092e2 | 8.155580e2 | 8.186111e2 | 1.206070e0 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.078657e0 | 7.042416e0 | 7.142176e0 | 3.536704e-2 |
| 3 | min_do_mg_per_l | 5 | 8.156913e0 | 8.147694e0 | 8.166666e0 | 7.339775e-3 |
| 3 | ph_range | 5 | 1.631946e0 | 1.631595e0 | 1.632456e0 | 3.025215e-4 |
| 3 | shrimp_survival_fraction | 5 | 8.188908e-1 | 7.649123e-1 | 8.631579e-1 | 3.328398e-2 |
| 3 | final_adult_shrimp_count | 5 | 7.000000e0 | 6.000000e0 | 8.000000e0 | 8.944272e-1 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 1.024298e3 | 1.020748e3 | 1.028158e3 | 2.904136e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.200421e0 | 7.134486e0 | 7.248307e0 | 3.822761e-2 |
| 4 | min_do_mg_per_l | 5 | 8.153140e0 | 8.144145e0 | 8.163806e0 | 6.971459e-3 |
| 4 | ph_range | 5 | 1.631196e0 | 1.630881e0 | 1.631691e0 | 2.838966e-4 |
| 4 | shrimp_survival_fraction | 5 | 8.143181e-1 | 7.870968e-1 | 8.491228e-1 | 2.152169e-2 |
| 4 | final_adult_shrimp_count | 5 | 6.800000e0 | 5.000000e0 | 9.000000e0 | 1.326650e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.283083e2 | 9.261481e2 | 9.313309e2 | 2.047668e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.149940e0 | 7.128447e0 | 7.169935e0 | 1.513987e-2 |
| 5 | min_do_mg_per_l | 5 | 8.154740e0 | 8.145868e0 | 8.164469e0 | 7.736453e-3 |
| 5 | ph_range | 5 | 1.631986e0 | 1.631686e0 | 1.632474e0 | 2.777046e-4 |
| 5 | shrimp_survival_fraction | 5 | 8.138653e-1 | 7.806452e-1 | 8.456140e-1 | 2.562456e-2 |
| 5 | final_adult_shrimp_count | 5 | 7.600000e0 | 7.000000e0 | 9.000000e0 | 8.000000e-1 |
