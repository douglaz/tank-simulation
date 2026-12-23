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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.318313e2 | 8.298516e2 | 8.333937e2 | 1.271179e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.079175e0 | 7.040652e0 | 7.146366e0 | 3.586333e-2 |
| 0 | min_do_mg_per_l | 5 | 8.154882e0 | 8.147526e0 | 8.165245e0 | 6.151282e-3 |
| 0 | ph_range | 5 | 1.631859e0 | 1.631587e0 | 1.632257e0 | 2.403208e-4 |
| 0 | shrimp_survival_fraction | 5 | 8.173741e-1 | 7.806452e-1 | 8.526316e-1 | 2.660598e-2 |
| 0 | final_adult_shrimp_count | 5 | 6.800000e0 | 5.000000e0 | 8.000000e0 | 9.797959e-1 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.189424e2 | 7.178689e2 | 7.197781e2 | 7.267030e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 6.846860e0 | 6.817520e0 | 6.879044e0 | 1.965651e-2 |
| 1 | min_do_mg_per_l | 5 | 8.161385e0 | 8.158106e0 | 8.167525e0 | 3.329044e-3 |
| 1 | ph_range | 5 | 1.632244e0 | 1.631421e0 | 1.632706e0 | 4.540330e-4 |
| 1 | shrimp_survival_fraction | 5 | 8.121562e-1 | 7.578947e-1 | 8.631579e-1 | 3.668334e-2 |
| 1 | final_adult_shrimp_count | 5 | 7.200000e0 | 6.000000e0 | 8.000000e0 | 7.483315e-1 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.381837e2 | 9.351972e2 | 9.408266e2 | 2.370161e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.146414e0 | 7.125744e0 | 7.189746e0 | 2.276250e-2 |
| 2 | min_do_mg_per_l | 5 | 8.156068e0 | 8.147791e0 | 8.165162e0 | 6.907058e-3 |
| 2 | ph_range | 5 | 1.631022e0 | 1.630727e0 | 1.631443e0 | 2.516148e-4 |
| 2 | shrimp_survival_fraction | 5 | 8.119298e-1 | 7.806452e-1 | 8.456140e-1 | 2.398814e-2 |
| 2 | final_adult_shrimp_count | 5 | 7.400000e0 | 6.000000e0 | 8.000000e0 | 8.000000e-1 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.177376e2 | 8.157997e2 | 8.188244e2 | 1.197826e0 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.075015e0 | 7.038556e0 | 7.139237e0 | 3.570958e-2 |
| 3 | min_do_mg_per_l | 5 | 8.157172e0 | 8.147879e0 | 8.167068e0 | 7.417285e-3 |
| 3 | ph_range | 5 | 1.631617e0 | 1.631299e0 | 1.632042e0 | 2.617614e-4 |
| 3 | shrimp_survival_fraction | 5 | 8.188908e-1 | 7.649123e-1 | 8.631579e-1 | 3.328398e-2 |
| 3 | final_adult_shrimp_count | 5 | 7.000000e0 | 6.000000e0 | 8.000000e0 | 8.944272e-1 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 1.024083e3 | 1.020022e3 | 1.028575e3 | 3.157600e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.184850e0 | 7.130362e0 | 7.244821e0 | 4.157185e-2 |
| 4 | min_do_mg_per_l | 5 | 8.155026e0 | 8.144300e0 | 8.164334e0 | 8.291155e-3 |
| 4 | ph_range | 5 | 1.630453e0 | 1.630177e0 | 1.630811e0 | 2.222686e-4 |
| 4 | shrimp_survival_fraction | 5 | 8.139785e-1 | 7.806452e-1 | 8.491228e-1 | 2.450694e-2 |
| 4 | final_adult_shrimp_count | 5 | 7.000000e0 | 5.000000e0 | 9.000000e0 | 1.673320e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.286366e2 | 9.264789e2 | 9.316549e2 | 2.043217e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.146240e0 | 7.124745e0 | 7.166180e0 | 1.514733e-2 |
| 5 | min_do_mg_per_l | 5 | 8.155122e0 | 8.146281e0 | 8.164909e0 | 7.720698e-3 |
| 5 | ph_range | 5 | 1.631206e0 | 1.630943e0 | 1.631520e0 | 2.059945e-4 |
| 5 | shrimp_survival_fraction | 5 | 8.138653e-1 | 7.806452e-1 | 8.456140e-1 | 2.562456e-2 |
| 5 | final_adult_shrimp_count | 5 | 7.600000e0 | 7.000000e0 | 9.000000e0 | 8.000000e-1 |
