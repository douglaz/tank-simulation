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
| 0 | nitrate_exposure_mg_n_day_per_l | 5 | 7.654630e2 | 7.630296e2 | 7.679839e2 | 1.764614e0 |
| 0 | nitrite_exposure_mg_n_day_per_l | 5 | 7.309676e0 | 7.291219e0 | 7.320143e0 | 1.062448e-2 |
| 0 | min_do_mg_per_l | 5 | 8.275894e0 | 8.270328e0 | 8.280216e0 | 3.817663e-3 |
| 0 | ph_range | 5 | 1.597003e0 | 1.596740e0 | 1.597371e0 | 2.794902e-4 |
| 0 | shrimp_survival_fraction | 5 | 3.438718e-1 | 2.766571e-1 | 4.049296e-1 | 4.602278e-2 |
| 0 | final_adult_shrimp_count | 5 | 2.220000e1 | 2.000000e1 | 2.400000e1 | 1.326650e0 |
| 1 | nitrate_exposure_mg_n_day_per_l | 5 | 6.814504e2 | 6.806226e2 | 6.819894e2 | 5.362088e-1 |
| 1 | nitrite_exposure_mg_n_day_per_l | 5 | 7.100655e0 | 7.075197e0 | 7.131695e0 | 1.908406e-2 |
| 1 | min_do_mg_per_l | 5 | 8.279184e0 | 8.273567e0 | 8.282420e0 | 3.337037e-3 |
| 1 | ph_range | 5 | 1.600374e0 | 1.600002e0 | 1.600961e0 | 3.966367e-4 |
| 1 | shrimp_survival_fraction | 5 | 3.554337e-1 | 3.076923e-1 | 4.375000e-1 | 4.447500e-2 |
| 1 | final_adult_shrimp_count | 5 | 2.200000e1 | 2.000000e1 | 2.600000e1 | 2.097618e0 |
| 2 | nitrate_exposure_mg_n_day_per_l | 5 | 8.452663e2 | 8.415210e2 | 8.483471e2 | 2.714589e0 |
| 2 | nitrite_exposure_mg_n_day_per_l | 5 | 7.421783e0 | 7.390320e0 | 7.440237e0 | 1.949235e-2 |
| 2 | min_do_mg_per_l | 5 | 8.272635e0 | 8.269682e0 | 8.275795e0 | 2.252106e-3 |
| 2 | ph_range | 5 | 1.596740e0 | 1.596740e0 | 1.596740e0 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 5 | 3.635960e-1 | 3.113456e-1 | 4.107143e-1 | 3.419727e-2 |
| 2 | final_adult_shrimp_count | 5 | 2.080000e1 | 1.700000e1 | 2.400000e1 | 2.561250e0 |
| 3 | nitrate_exposure_mg_n_day_per_l | 5 | 7.554697e2 | 7.538706e2 | 7.561513e2 | 8.340221e-1 |
| 3 | nitrite_exposure_mg_n_day_per_l | 5 | 7.310518e0 | 7.286095e0 | 7.341222e0 | 1.823893e-2 |
| 3 | min_do_mg_per_l | 5 | 8.276301e0 | 8.273415e0 | 8.278699e0 | 1.989759e-3 |
| 3 | ph_range | 5 | 1.598385e0 | 1.597680e0 | 1.598805e0 | 3.991054e-4 |
| 3 | shrimp_survival_fraction | 5 | 3.478404e-1 | 3.143813e-1 | 3.821839e-1 | 2.810206e-2 |
| 3 | final_adult_shrimp_count | 5 | 2.240000e1 | 1.900000e1 | 2.600000e1 | 2.244994e0 |
| 4 | nitrate_exposure_mg_n_day_per_l | 5 | 9.087107e2 | 9.043192e2 | 9.126023e2 | 3.166066e0 |
| 4 | nitrite_exposure_mg_n_day_per_l | 5 | 7.461436e0 | 7.439831e0 | 7.494342e0 | 2.186673e-2 |
| 4 | min_do_mg_per_l | 5 | 8.271181e0 | 8.269720e0 | 8.274696e0 | 1.791149e-3 |
| 4 | ph_range | 5 | 1.596740e0 | 1.596740e0 | 1.596740e0 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 5 | 3.461016e-1 | 3.006993e-1 | 4.190141e-1 | 4.225828e-2 |
| 4 | final_adult_shrimp_count | 5 | 2.120000e1 | 1.800000e1 | 2.400000e1 | 2.135416e0 |
| 5 | nitrate_exposure_mg_n_day_per_l | 5 | 8.389069e2 | 8.349534e2 | 8.417623e2 | 2.949388e0 |
| 5 | nitrite_exposure_mg_n_day_per_l | 5 | 7.418460e0 | 7.389864e0 | 7.441745e0 | 1.936319e-2 |
| 5 | min_do_mg_per_l | 5 | 8.273278e0 | 8.269237e0 | 8.278265e0 | 3.319610e-3 |
| 5 | ph_range | 5 | 1.596870e0 | 1.596740e0 | 1.597109e0 | 1.617994e-4 |
| 5 | shrimp_survival_fraction | 5 | 3.638203e-1 | 3.113456e-1 | 4.107143e-1 | 3.935690e-2 |
| 5 | final_adult_shrimp_count | 5 | 2.100000e1 | 1.700000e1 | 2.400000e1 | 2.449490e0 |
