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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.652678e2 | 7.632773e2 | 7.680284e2 | 1.756234e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.311878e0 | 7.281440e0 | 7.369057e0 | 3.100646e-2 |
| 0 | min_do_mg_per_l | 5 | 8.274772e0 | 8.271722e0 | 8.277106e0 | 2.061135e-3 |
| 0 | ph_range | 5 | 1.597108e0 | 1.596622e0 | 1.597558e0 | 3.597194e-4 |
| 0 | shrimp_survival_fraction | 5 | 3.460916e-1 | 2.947368e-1 | 4.171779e-1 | 5.029929e-2 |
| 0 | final_adult_shrimp_count | 5 | 2.140000e1 | 1.700000e1 | 2.500000e1 | 2.653300e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.812459e2 | 6.807386e2 | 6.817443e2 | 3.987649e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.102727e0 | 7.076868e0 | 7.148734e0 | 2.630389e-2 |
| 1 | min_do_mg_per_l | 5 | 8.276749e0 | 8.271112e0 | 8.280436e0 | 3.318189e-3 |
| 1 | ph_range | 5 | 1.600503e0 | 1.600108e0 | 1.601112e0 | 4.114231e-4 |
| 1 | shrimp_survival_fraction | 5 | 3.574404e-1 | 3.255814e-1 | 4.192635e-1 | 3.237408e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.060000e1 | 1.700000e1 | 2.400000e1 | 2.416609e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.437811e2 | 8.412265e2 | 8.477334e2 | 2.575490e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.407257e0 | 7.372112e0 | 7.448955e0 | 2.509661e-2 |
| 2 | min_do_mg_per_l | 5 | 8.267006e0 | 8.260865e0 | 8.272372e0 | 4.814169e-3 |
| 2 | ph_range | 5 | 1.596622e0 | 1.596622e0 | 1.596622e0 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 5 | 3.404698e-1 | 3.011050e-1 | 4.079755e-1 | 3.620084e-2 |
| 2 | final_adult_shrimp_count | 5 | 2.180000e1 | 1.800000e1 | 2.500000e1 | 2.561250e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.545732e2 | 7.533279e2 | 7.558256e2 | 8.509042e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.299861e0 | 7.280531e0 | 7.314842e0 | 1.195251e-2 |
| 3 | min_do_mg_per_l | 5 | 8.271967e0 | 8.265374e0 | 8.276641e0 | 3.733290e-3 |
| 3 | ph_range | 5 | 1.598531e0 | 1.597843e0 | 1.598966e0 | 3.876207e-4 |
| 3 | shrimp_survival_fraction | 5 | 3.321651e-1 | 2.947368e-1 | 3.628319e-1 | 2.653096e-2 |
| 3 | final_adult_shrimp_count | 5 | 2.220000e1 | 2.100000e1 | 2.500000e1 | 1.600000e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.075148e2 | 9.040869e2 | 9.121368e2 | 3.101925e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.451159e0 | 7.425169e0 | 7.498818e0 | 2.529717e-2 |
| 4 | min_do_mg_per_l | 5 | 8.269018e0 | 8.262184e0 | 8.271894e0 | 3.566662e-3 |
| 4 | ph_range | 5 | 1.596622e0 | 1.596622e0 | 1.596622e0 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 5 | 3.376669e-1 | 2.973684e-1 | 4.079755e-1 | 4.089828e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.220000e1 | 1.800000e1 | 2.500000e1 | 2.481935e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.375139e2 | 8.347907e2 | 8.419062e2 | 2.787620e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.406907e0 | 7.375804e0 | 7.453928e0 | 2.702572e-2 |
| 5 | min_do_mg_per_l | 5 | 8.268377e0 | 8.260254e0 | 8.273086e0 | 4.537122e-3 |
| 5 | ph_range | 5 | 1.596883e0 | 1.596622e0 | 1.597270e0 | 2.923208e-4 |
| 5 | shrimp_survival_fraction | 5 | 3.391373e-1 | 3.000000e-1 | 4.079755e-1 | 4.041353e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.200000e1 | 1.800000e1 | 2.500000e1 | 2.607681e0 |
