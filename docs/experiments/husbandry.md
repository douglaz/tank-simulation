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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 8.198970e2 | 8.166279e2 | 8.260875e2 | 3.490553e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.616547e0 | 7.561275e0 | 7.699235e0 | 4.901873e-2 |
| 0 | min_do_mg_per_l | 5 | 8.074885e0 | 8.067828e0 | 8.087145e0 | 6.598742e-3 |
| 0 | ph_range | 5 | 1.647317e0 | 1.645477e0 | 1.649986e0 | 1.489888e-3 |
| 0 | shrimp_survival_fraction | 5 | 8.743144e-1 | 8.580645e-1 | 9.087719e-1 | 1.964485e-2 |
| 0 | final_adult_shrimp_count | 5 | 7.200000e0 | 5.000000e0 | 9.000000e0 | 1.326650e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 7.113682e2 | 7.096972e2 | 7.138401e2 | 1.495564e0 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.354206e0 | 7.310495e0 | 7.403023e0 | 3.462630e-2 |
| 1 | min_do_mg_per_l | 5 | 8.090058e0 | 8.084663e0 | 8.099686e0 | 5.345511e-3 |
| 1 | ph_range | 5 | 1.646086e0 | 1.644778e0 | 1.648011e0 | 1.059993e-3 |
| 1 | shrimp_survival_fraction | 5 | 8.750794e-1 | 8.548387e-1 | 9.087719e-1 | 2.017850e-2 |
| 1 | final_adult_shrimp_count | 5 | 7.600000e0 | 6.000000e0 | 9.000000e0 | 1.200000e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 9.220740e2 | 9.181510e2 | 9.316087e2 | 5.144207e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.720334e0 | 7.673638e0 | 7.828894e0 | 5.725810e-2 |
| 2 | min_do_mg_per_l | 5 | 8.065882e0 | 8.060537e0 | 8.073154e0 | 4.514934e-3 |
| 2 | ph_range | 5 | 1.649368e0 | 1.646576e0 | 1.652632e0 | 2.215303e-3 |
| 2 | shrimp_survival_fraction | 5 | 8.741085e-1 | 8.553191e-1 | 9.087719e-1 | 1.989226e-2 |
| 2 | final_adult_shrimp_count | 5 | 7.200000e0 | 4.000000e0 | 9.000000e0 | 1.720465e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 8.072166e2 | 8.038051e2 | 8.138936e2 | 3.619199e0 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.620895e0 | 7.564798e0 | 7.713643e0 | 5.226050e-2 |
| 3 | min_do_mg_per_l | 5 | 8.074572e0 | 8.067097e0 | 8.085795e0 | 6.128595e-3 |
| 3 | ph_range | 5 | 1.648632e0 | 1.646480e0 | 1.651385e0 | 1.758727e-3 |
| 3 | shrimp_survival_fraction | 5 | 8.743144e-1 | 8.580645e-1 | 9.087719e-1 | 1.964485e-2 |
| 3 | final_adult_shrimp_count | 5 | 7.200000e0 | 5.000000e0 | 9.000000e0 | 1.326650e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 1.003521e3 | 9.989740e2 | 1.014671e3 | 5.683524e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.753542e0 | 7.716868e0 | 7.864044e0 | 5.552852e-2 |
| 4 | min_do_mg_per_l | 5 | 8.071100e0 | 8.054544e0 | 8.077762e0 | 8.785579e-3 |
| 4 | ph_range | 5 | 1.650959e0 | 1.650063e0 | 1.653138e0 | 1.113608e-3 |
| 4 | shrimp_survival_fraction | 5 | 8.762251e-1 | 8.553191e-1 | 9.161290e-1 | 2.231418e-2 |
| 4 | final_adult_shrimp_count | 5 | 7.400000e0 | 4.000000e0 | 9.000000e0 | 1.743560e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 9.139358e2 | 9.103425e2 | 9.238002e2 | 5.025707e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.727002e0 | 7.676613e0 | 7.831320e0 | 5.574293e-2 |
| 5 | min_do_mg_per_l | 5 | 8.067388e0 | 8.057804e0 | 8.075219e0 | 6.860508e-3 |
| 5 | ph_range | 5 | 1.649175e0 | 1.648220e0 | 1.650797e0 | 8.729439e-4 |
| 5 | shrimp_survival_fraction | 5 | 8.747537e-1 | 8.553191e-1 | 9.087719e-1 | 1.951480e-2 |
| 5 | final_adult_shrimp_count | 5 | 7.200000e0 | 4.000000e0 | 9.000000e0 | 1.720465e0 |
