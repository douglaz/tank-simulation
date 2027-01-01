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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.349969e2 | 8.341589e2 | 8.359797e2 | 6.392505e-1 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 9.130035e0 | 9.094577e0 | 9.158352e0 | 2.499454e-2 |
| 0 | min_do_mg_per_l | 5 | 7.814622e0 | 7.811836e0 | 7.816369e0 | 1.636411e-3 |
| 0 | ph_range | 5 | 1.596252e0 | 1.595014e0 | 1.597948e0 | 1.370604e-3 |
| 0 | shrimp_survival_fraction | 5 | 4.369106e-1 | 3.653846e-1 | 5.243243e-1 | 5.980375e-2 |
| 0 | final_adult_shrimp_count | 5 | 1.940000e1 | 1.500000e1 | 2.200000e1 | 2.332381e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.236278e2 | 7.223616e2 | 7.240985e2 | 6.511458e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 9.006492e0 | 8.969385e0 | 9.038781e0 | 2.647027e-2 |
| 1 | min_do_mg_per_l | 5 | 7.815275e0 | 7.808816e0 | 7.820743e0 | 4.278348e-3 |
| 1 | ph_range | 5 | 1.601957e0 | 1.600665e0 | 1.603175e0 | 1.028889e-3 |
| 1 | shrimp_survival_fraction | 5 | 4.364331e-1 | 3.142857e-1 | 5.243243e-1 | 7.675001e-2 |
| 1 | final_adult_shrimp_count | 5 | 1.960000e1 | 1.500000e1 | 2.400000e1 | 2.870540e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.383022e2 | 9.368883e2 | 9.402838e2 | 1.134184e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 9.175336e0 | 9.145512e0 | 9.205619e0 | 2.617562e-2 |
| 2 | min_do_mg_per_l | 5 | 7.812040e0 | 7.808414e0 | 7.815404e0 | 2.589618e-3 |
| 2 | ph_range | 5 | 1.591923e0 | 1.588496e0 | 1.593824e0 | 1.927660e-3 |
| 2 | shrimp_survival_fraction | 5 | 4.222609e-1 | 3.423077e-1 | 5.243243e-1 | 7.059626e-2 |
| 2 | final_adult_shrimp_count | 5 | 1.960000e1 | 1.500000e1 | 2.200000e1 | 2.576820e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.225545e2 | 8.214109e2 | 8.238208e2 | 9.577762e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 9.130737e0 | 9.102580e0 | 9.164522e0 | 2.622679e-2 |
| 3 | min_do_mg_per_l | 5 | 7.812298e0 | 7.807648e0 | 7.815459e0 | 3.275102e-3 |
| 3 | ph_range | 5 | 1.598931e0 | 1.597719e0 | 1.600337e0 | 1.177487e-3 |
| 3 | shrimp_survival_fraction | 5 | 4.249043e-1 | 3.021277e-1 | 5.243243e-1 | 7.735891e-2 |
| 3 | final_adult_shrimp_count | 5 | 1.960000e1 | 1.500000e1 | 2.300000e1 | 2.576820e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 1.020510e3 | 1.019411e3 | 1.022821e3 | 1.223485e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 9.193205e0 | 9.162164e0 | 9.222903e0 | 2.538567e-2 |
| 4 | min_do_mg_per_l | 5 | 7.811265e0 | 7.806230e0 | 7.814993e0 | 3.125080e-3 |
| 4 | ph_range | 5 | 1.588460e0 | 1.585737e0 | 1.591310e0 | 1.939576e-3 |
| 4 | shrimp_survival_fraction | 5 | 4.102283e-1 | 3.298246e-1 | 5.243243e-1 | 8.094428e-2 |
| 4 | final_adult_shrimp_count | 5 | 1.940000e1 | 1.500000e1 | 2.200000e1 | 2.332381e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.310563e2 | 9.299362e2 | 9.323642e2 | 8.725543e-1 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 9.178421e0 | 9.147552e0 | 9.206860e0 | 2.360969e-2 |
| 5 | min_do_mg_per_l | 5 | 7.811325e0 | 7.808044e0 | 7.815036e0 | 2.780291e-3 |
| 5 | ph_range | 5 | 1.594623e0 | 1.592135e0 | 1.596835e0 | 1.514154e-3 |
| 5 | shrimp_survival_fraction | 5 | 4.247322e-1 | 3.461538e-1 | 5.243243e-1 | 6.883631e-2 |
| 5 | final_adult_shrimp_count | 5 | 1.940000e1 | 1.500000e1 | 2.200000e1 | 2.416609e0 |
