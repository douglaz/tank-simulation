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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.613338e2 | 7.592862e2 | 7.644136e2 | 1.924214e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.301986e0 | 7.268067e0 | 7.328794e0 | 2.391940e-2 |
| 0 | min_do_mg_per_l | 5 | 8.277049e0 | 8.272248e0 | 8.282917e0 | 3.485855e-3 |
| 0 | ph_range | 5 | 1.603400e0 | 1.602760e0 | 1.604039e0 | 4.487647e-4 |
| 0 | shrimp_survival_fraction | 5 | 3.383601e-1 | 3.000000e-1 | 4.169611e-1 | 4.334373e-2 |
| 0 | final_adult_shrimp_count | 5 | 2.240000e1 | 1.900000e1 | 2.500000e1 | 2.059126e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.784525e2 | 6.777343e2 | 6.796346e2 | 7.194599e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.090830e0 | 7.067129e0 | 7.124974e0 | 2.007221e-2 |
| 1 | min_do_mg_per_l | 5 | 8.277816e0 | 8.271249e0 | 8.282831e0 | 3.775919e-3 |
| 1 | ph_range | 5 | 1.606898e0 | 1.606507e0 | 1.607370e0 | 3.511327e-4 |
| 1 | shrimp_survival_fraction | 5 | 3.330958e-1 | 2.840580e-1 | 4.243323e-1 | 4.768631e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.240000e1 | 1.900000e1 | 2.600000e1 | 3.006659e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.409270e2 | 8.371987e2 | 8.437177e2 | 2.701287e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.410665e0 | 7.385118e0 | 7.429340e0 | 1.612184e-2 |
| 2 | min_do_mg_per_l | 5 | 8.275506e0 | 8.269093e0 | 8.280216e0 | 3.831352e-3 |
| 2 | ph_range | 5 | 1.599785e0 | 1.599320e0 | 1.600317e0 | 3.580259e-4 |
| 2 | shrimp_survival_fraction | 5 | 3.603850e-1 | 3.000000e-1 | 4.429530e-1 | 5.544809e-2 |
| 2 | final_adult_shrimp_count | 5 | 2.160000e1 | 1.900000e1 | 2.500000e1 | 2.154066e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.509960e2 | 7.498337e2 | 7.522358e2 | 8.667429e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.295972e0 | 7.274413e0 | 7.324539e0 | 1.794030e-2 |
| 3 | min_do_mg_per_l | 5 | 8.274146e0 | 8.270986e0 | 8.277170e0 | 2.201208e-3 |
| 3 | ph_range | 5 | 1.604997e0 | 1.604550e0 | 1.605286e0 | 2.661174e-4 |
| 3 | shrimp_survival_fraction | 5 | 3.260196e-1 | 2.892562e-1 | 3.532764e-1 | 2.309743e-2 |
| 3 | final_adult_shrimp_count | 5 | 2.340000e1 | 2.100000e1 | 2.600000e1 | 1.854724e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.045428e2 | 8.996225e2 | 9.079155e2 | 3.513105e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.464568e0 | 7.435898e0 | 7.502885e0 | 2.383336e-2 |
| 4 | min_do_mg_per_l | 5 | 8.273295e0 | 8.268049e0 | 8.279068e0 | 4.373388e-3 |
| 4 | ph_range | 5 | 1.597778e0 | 1.597778e0 | 1.597778e0 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 5 | 3.513178e-1 | 2.973684e-1 | 4.362416e-1 | 4.943957e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.140000e1 | 1.900000e1 | 2.500000e1 | 2.244994e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.342547e2 | 8.305423e2 | 8.376042e2 | 2.854239e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.419279e0 | 7.387971e0 | 7.446549e0 | 2.179170e-2 |
| 5 | min_do_mg_per_l | 5 | 8.272020e0 | 8.268749e0 | 8.274749e0 | 2.259172e-3 |
| 5 | ph_range | 5 | 1.601868e0 | 1.601300e0 | 1.602561e0 | 4.561623e-4 |
| 5 | shrimp_survival_fraction | 5 | 3.520435e-1 | 3.011050e-1 | 4.169611e-1 | 4.743501e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.120000e1 | 1.800000e1 | 2.500000e1 | 2.561250e0 |
