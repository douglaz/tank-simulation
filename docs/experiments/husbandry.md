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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.646425e2 | 7.627726e2 | 7.671731e2 | 1.463017e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.421667e0 | 7.397781e0 | 7.441063e0 | 1.543756e-2 |
| 0 | min_do_mg_per_l | 5 | 8.234368e0 | 8.229942e0 | 8.242851e0 | 4.865252e-3 |
| 0 | ph_range | 5 | 1.604639e0 | 1.604041e0 | 1.605176e0 | 3.868809e-4 |
| 0 | shrimp_survival_fraction | 5 | 3.511118e-1 | 3.143813e-1 | 4.169611e-1 | 3.483291e-2 |
| 0 | final_adult_shrimp_count | 5 | 2.180000e1 | 1.900000e1 | 2.500000e1 | 1.939072e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.801195e2 | 6.790983e2 | 6.807099e2 | 6.279381e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.206998e0 | 7.193358e0 | 7.220741e0 | 1.122967e-2 |
| 1 | min_do_mg_per_l | 5 | 8.237641e0 | 8.235280e0 | 8.243108e0 | 2.783076e-3 |
| 1 | ph_range | 5 | 1.607644e0 | 1.607169e0 | 1.608172e0 | 3.384199e-4 |
| 1 | shrimp_survival_fraction | 5 | 3.276572e-1 | 2.985507e-1 | 3.913043e-1 | 3.442111e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.280000e1 | 2.100000e1 | 2.600000e1 | 2.227106e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.444298e2 | 8.408517e2 | 8.472531e2 | 2.848673e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.513504e0 | 7.482413e0 | 7.534159e0 | 1.962549e-2 |
| 2 | min_do_mg_per_l | 5 | 8.235911e0 | 8.229833e0 | 8.240593e0 | 4.807376e-3 |
| 2 | ph_range | 5 | 1.601373e0 | 1.601048e0 | 1.601594e0 | 2.445686e-4 |
| 2 | shrimp_survival_fraction | 5 | 3.588999e-1 | 2.973684e-1 | 4.395973e-1 | 5.522814e-2 |
| 2 | final_adult_shrimp_count | 5 | 2.180000e1 | 1.900000e1 | 2.500000e1 | 2.315167e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.539573e2 | 7.526486e2 | 7.553443e2 | 1.059445e0 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.419838e0 | 7.396633e0 | 7.448251e0 | 1.662027e-2 |
| 3 | min_do_mg_per_l | 5 | 8.233105e0 | 8.229491e0 | 8.240344e0 | 3.851501e-3 |
| 3 | ph_range | 5 | 1.606016e0 | 1.605591e0 | 1.606446e0 | 3.435647e-4 |
| 3 | shrimp_survival_fraction | 5 | 3.596832e-1 | 3.213296e-1 | 4.464286e-1 | 4.459950e-2 |
| 3 | final_adult_shrimp_count | 5 | 2.220000e1 | 1.900000e1 | 2.500000e1 | 2.400000e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.087732e2 | 9.038985e2 | 9.132868e2 | 3.789477e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.574297e0 | 7.549374e0 | 7.600697e0 | 1.828870e-2 |
| 4 | min_do_mg_per_l | 5 | 8.233449e0 | 8.224259e0 | 8.242660e0 | 6.563459e-3 |
| 4 | ph_range | 5 | 1.599914e0 | 1.599914e0 | 1.599914e0 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 5 | 3.480821e-1 | 2.651297e-1 | 4.646465e-1 | 6.813336e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.100000e1 | 1.900000e1 | 2.500000e1 | 2.280351e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.372856e2 | 8.341582e2 | 8.410964e2 | 2.720697e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.522893e0 | 7.502933e0 | 7.554401e0 | 1.922438e-2 |
| 5 | min_do_mg_per_l | 5 | 8.231195e0 | 8.225525e0 | 8.234947e0 | 3.340406e-3 |
| 5 | ph_range | 5 | 1.603325e0 | 1.602918e0 | 1.603680e0 | 2.703966e-4 |
| 5 | shrimp_survival_fraction | 5 | 3.384233e-1 | 2.708934e-1 | 4.169611e-1 | 5.555311e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.180000e1 | 1.800000e1 | 2.500000e1 | 2.227106e0 |
