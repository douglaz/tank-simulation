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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.309591e2 | 8.294744e2 | 8.331154e2 | 1.401525e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.061788e0 | 7.039019e0 | 7.083486e0 | 1.699428e-2 |
| 0 | min_do_mg_per_l | 5 | 8.158583e0 | 8.150051e0 | 8.167557e0 | 6.446882e-3 |
| 0 | ph_range | 5 | 1.632414e0 | 1.632113e0 | 1.632931e0 | 2.919814e-4 |
| 0 | shrimp_survival_fraction | 5 | 8.154386e-1 | 7.806452e-1 | 8.526316e-1 | 2.854980e-2 |
| 0 | final_adult_shrimp_count | 5 | 7.600000e0 | 7.000000e0 | 9.000000e0 | 8.000000e-1 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.188287e2 | 7.177510e2 | 7.196714e2 | 7.313971e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 6.850971e0 | 6.821766e0 | 6.883139e0 | 1.961853e-2 |
| 1 | min_do_mg_per_l | 5 | 8.161214e0 | 8.157889e0 | 8.167608e0 | 3.420218e-3 |
| 1 | ph_range | 5 | 1.632990e0 | 1.632432e0 | 1.633477e0 | 3.653913e-4 |
| 1 | shrimp_survival_fraction | 5 | 8.121562e-1 | 7.578947e-1 | 8.631579e-1 | 3.668334e-2 |
| 1 | final_adult_shrimp_count | 5 | 7.200000e0 | 6.000000e0 | 8.000000e0 | 7.483315e-1 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.377235e2 | 9.347923e2 | 9.404556e2 | 2.456042e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.144558e0 | 7.100501e0 | 7.194507e0 | 3.050132e-2 |
| 2 | min_do_mg_per_l | 5 | 8.159143e0 | 8.149001e0 | 8.165007e0 | 6.201058e-3 |
| 2 | ph_range | 5 | 1.631552e0 | 1.631217e0 | 1.632076e0 | 3.012952e-4 |
| 2 | shrimp_survival_fraction | 5 | 8.119298e-1 | 7.806452e-1 | 8.456140e-1 | 2.398814e-2 |
| 2 | final_adult_shrimp_count | 5 | 7.600000e0 | 6.000000e0 | 9.000000e0 | 1.019804e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.178696e2 | 8.155496e2 | 8.193968e2 | 1.288451e0 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.094518e0 | 7.043405e0 | 7.152008e0 | 3.904307e-2 |
| 3 | min_do_mg_per_l | 5 | 8.151951e0 | 8.146601e0 | 8.163668e0 | 6.349705e-3 |
| 3 | ph_range | 5 | 1.632013e0 | 1.631664e0 | 1.632513e0 | 2.982235e-4 |
| 3 | shrimp_survival_fraction | 5 | 8.188908e-1 | 7.649123e-1 | 8.631579e-1 | 3.328398e-2 |
| 3 | final_adult_shrimp_count | 5 | 6.400000e0 | 5.000000e0 | 8.000000e0 | 1.019804e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 1.024089e3 | 1.020966e3 | 1.028197e3 | 2.646926e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.192612e0 | 7.162067e0 | 7.223601e0 | 2.378238e-2 |
| 4 | min_do_mg_per_l | 5 | 8.155337e0 | 8.147030e0 | 8.164017e0 | 6.264668e-3 |
| 4 | ph_range | 5 | 1.631237e0 | 1.630920e0 | 1.631746e0 | 2.894986e-4 |
| 4 | shrimp_survival_fraction | 5 | 8.172609e-1 | 7.870968e-1 | 8.526316e-1 | 2.368822e-2 |
| 4 | final_adult_shrimp_count | 5 | 7.200000e0 | 6.000000e0 | 8.000000e0 | 7.483315e-1 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.286823e2 | 9.259280e2 | 9.312816e2 | 2.232028e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.150269e0 | 7.105177e0 | 7.201459e0 | 3.243981e-2 |
| 5 | min_do_mg_per_l | 5 | 8.159329e0 | 8.151546e0 | 8.164888e0 | 5.724780e-3 |
| 5 | ph_range | 5 | 1.632019e0 | 1.631719e0 | 1.632508e0 | 2.780829e-4 |
| 5 | shrimp_survival_fraction | 5 | 8.152122e-1 | 7.838710e-1 | 8.491228e-1 | 2.571075e-2 |
| 5 | final_adult_shrimp_count | 5 | 7.600000e0 | 6.000000e0 | 9.000000e0 | 1.200000e0 |
