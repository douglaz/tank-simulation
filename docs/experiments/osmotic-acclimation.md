# Experiment report

Scenario `medium_planted`, 45 days, 3 seeds per configuration.

54 runs, 0 failed an expectation or stopped with an error.

## water_change_osmotic_shock

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 0 | `water_change_percent=10.0`, `water_change_source_profile_id="hard_shrimp"` | 3/3 |
| 1 | `water_change_percent=10.0`, `water_change_source_profile_id="moderate"` | 3/3 |
| 2 | `water_change_percent=10.0`, `water_change_source_profile_id="ro_like"` | 3/3 |
| 3 | `water_change_percent=25.0`, `water_change_source_profile_id="hard_shrimp"` | 3/3 |
| 4 | `water_change_percent=25.0`, `water_change_source_profile_id="moderate"` | 3/3 |
| 5 | `water_change_percent=25.0`, `water_change_source_profile_id="ro_like"` | 3/3 |
| 6 | `water_change_percent=50.0`, `water_change_source_profile_id="hard_shrimp"` | 3/3 |
| 7 | `water_change_percent=50.0`, `water_change_source_profile_id="moderate"` | 3/3 |
| 8 | `water_change_percent=50.0`, `water_change_source_profile_id="ro_like"` | 3/3 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 0 | peak_osmotic_stress_index | 3 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 |
| 0 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.571429e-1 | 9.428571e-1 | 9.785714e-1 | 1.543033e-2 |
| 0 | final_adult_shrimp_count | 3 | 1.333333e1 | 1.300000e1 | 1.400000e1 | 4.714045e-1 |
| 0 | max_budget_residual_mg | 3 | 5.089817e-12 | 5.089817e-12 | 5.089817e-12 | 0.000000e0 |
| 1 | peak_osmotic_stress_index | 3 | 8.003899e-3 | 8.001230e-3 | 8.005233e-3 | 1.887234e-6 |
| 1 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.571429e-1 | 9.428571e-1 | 9.785714e-1 | 1.543033e-2 |
| 1 | final_adult_shrimp_count | 3 | 1.333333e1 | 1.300000e1 | 1.400000e1 | 4.714045e-1 |
| 1 | max_budget_residual_mg | 3 | 3.947231e-12 | 3.736900e-12 | 4.146850e-12 | 1.675327e-13 |
| 2 | peak_osmotic_stress_index | 3 | 2.038994e-1 | 2.023892e-1 | 2.048903e-1 | 1.085059e-3 |
| 2 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 8.785714e-1 | 8.500000e-1 | 9.000000e-1 | 2.102800e-2 |
| 2 | final_adult_shrimp_count | 3 | 1.166667e1 | 1.100000e1 | 1.200000e1 | 4.714045e-1 |
| 2 | max_budget_residual_mg | 3 | 4.184505e-12 | 3.870682e-12 | 4.341416e-12 | 2.219064e-13 |
| 3 | peak_osmotic_stress_index | 3 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 |
| 3 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.571429e-1 | 9.428571e-1 | 9.785714e-1 | 1.543033e-2 |
| 3 | final_adult_shrimp_count | 3 | 1.333333e1 | 1.300000e1 | 1.400000e1 | 4.714045e-1 |
| 3 | max_budget_residual_mg | 3 | 4.034550e-12 | 4.034550e-12 | 4.034550e-12 | 0.000000e0 |
| 4 | peak_osmotic_stress_index | 3 | 2.135938e-1 | 2.131205e-1 | 2.145359e-1 | 6.661527e-4 |
| 4 | peak_molt_stress_index | 3 | 1.132473e-1 | 1.130824e-1 | 1.134397e-1 | 1.471828e-4 |
| 4 | shrimp_survival_fraction | 3 | 9.357143e-1 | 9.071429e-1 | 9.642857e-1 | 2.332847e-2 |
| 4 | final_adult_shrimp_count | 3 | 1.333333e1 | 1.200000e1 | 1.400000e1 | 9.428090e-1 |
| 4 | max_budget_residual_mg | 3 | 3.977633e-12 | 3.736900e-12 | 4.459100e-12 | 3.404484e-13 |
| 5 | peak_osmotic_stress_index | 3 | 6.900547e-1 | 6.885639e-1 | 6.908812e-1 | 1.056234e-3 |
| 5 | peak_molt_stress_index | 3 | 3.157523e-1 | 3.146487e-1 | 3.169180e-1 | 9.274724e-4 |
| 5 | shrimp_survival_fraction | 3 | 7.362319e-1 | 6.956522e-1 | 7.739130e-1 | 3.201554e-2 |
| 5 | final_adult_shrimp_count | 3 | 8.666667e0 | 8.000000e0 | 9.000000e0 | 4.714045e-1 |
| 5 | max_budget_residual_mg | 3 | 4.672263e-12 | 4.672263e-12 | 4.672263e-12 | 0.000000e0 |
| 6 | peak_osmotic_stress_index | 3 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 |
| 6 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.571429e-1 | 9.428571e-1 | 9.785714e-1 | 1.543033e-2 |
| 6 | final_adult_shrimp_count | 3 | 1.333333e1 | 1.300000e1 | 1.400000e1 | 4.714045e-1 |
| 6 | max_budget_residual_mg | 3 | 3.789709e-12 | 3.736900e-12 | 3.860912e-12 | 5.227145e-14 |
| 7 | peak_osmotic_stress_index | 3 | 5.643352e-1 | 5.643352e-1 | 5.643352e-1 | 0.000000e0 |
| 7 | peak_molt_stress_index | 3 | 2.386098e-1 | 2.384144e-1 | 2.389573e-1 | 2.463348e-4 |
| 7 | shrimp_survival_fraction | 3 | 9.250518e-1 | 9.130435e-1 | 9.478261e-1 | 1.611186e-2 |
| 7 | final_adult_shrimp_count | 3 | 1.266667e1 | 1.200000e1 | 1.300000e1 | 4.714045e-1 |
| 7 | max_budget_residual_mg | 3 | 3.765136e-12 | 3.737455e-12 | 3.804068e-12 | 2.833445e-14 |
| 8 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 8 | peak_molt_stress_index | 3 | 6.052614e-1 | 6.044636e-1 | 6.061827e-1 | 7.072271e-4 |
| 8 | shrimp_survival_fraction | 3 | 6.772080e-1 | 5.538462e-1 | 7.777778e-1 | 9.282941e-2 |
| 8 | final_adult_shrimp_count | 3 | 4.000000e0 | 0.000000e0 | 7.000000e0 | 2.943920e0 |
| 8 | max_budget_residual_mg | 3 | 4.151235e-12 | 3.736900e-12 | 4.874323e-12 | 5.131143e-13 |

## osmotic_sensitivity

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 9 | Baseline | 3/3 |
| 10 | `osmotic_acclimation_tau_days=2` | 3/3 |
| 11 | `osmotic_acclimation_tau_days=6` | 3/3 |
| 12 | `osmotic_stress_response_scale=0.4` | 3/3 |
| 13 | `osmotic_stress_response_scale=1.2` | 3/3 |
| 14 | `osmotic_molt_risk_weight=0.3` | 3/3 |
| 15 | `osmotic_molt_risk_weight=0.9` | 3/3 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 9 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 9 | peak_molt_stress_index | 3 | 4.483794e-1 | 4.482530e-1 | 4.484922e-1 | 9.814883e-5 |
| 9 | shrimp_survival_fraction | 3 | 6.740741e-1 | 6.333333e-1 | 7.444444e-1 | 4.996569e-2 |
| 9 | final_adult_shrimp_count | 3 | 6.333333e0 | 5.000000e0 | 8.000000e0 | 1.247219e0 |
| 9 | max_budget_residual_mg | 3 | 3.745226e-12 | 3.736900e-12 | 3.761880e-12 | 1.177569e-14 |
| 10 | peak_osmotic_stress_index | 3 | 8.744274e-1 | 8.740309e-1 | 8.752139e-1 | 5.561509e-4 |
| 10 | peak_molt_stress_index | 3 | 2.646682e-1 | 2.645328e-1 | 2.649094e-1 | 1.709707e-4 |
| 10 | shrimp_survival_fraction | 3 | 8.956522e-1 | 8.782609e-1 | 9.043478e-1 | 1.229751e-2 |
| 10 | final_adult_shrimp_count | 3 | 1.233333e1 | 1.100000e1 | 1.300000e1 | 9.428090e-1 |
| 10 | max_budget_residual_mg | 3 | 3.949248e-12 | 3.736900e-12 | 4.245049e-12 | 2.156803e-13 |
| 11 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 11 | peak_molt_stress_index | 3 | 6.018691e-1 | 6.003086e-1 | 6.027034e-1 | 1.104312e-3 |
| 11 | shrimp_survival_fraction | 3 | 4.185185e-1 | 3.888889e-1 | 4.444444e-1 | 2.283116e-2 |
| 11 | final_adult_shrimp_count | 3 | 3.000000e0 | 2.000000e0 | 4.000000e0 | 8.164966e-1 |
| 11 | max_budget_residual_mg | 3 | 4.016602e-12 | 3.736900e-12 | 4.395595e-12 | 2.779255e-13 |
| 12 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 12 | peak_molt_stress_index | 3 | 3.946867e-1 | 3.942953e-1 | 3.949258e-1 | 2.789744e-4 |
| 12 | shrimp_survival_fraction | 3 | 8.260870e-1 | 7.826087e-1 | 8.521739e-1 | 3.094805e-2 |
| 12 | final_adult_shrimp_count | 3 | 1.100000e1 | 1.100000e1 | 1.100000e1 | 0.000000e0 |
| 12 | max_budget_residual_mg | 3 | 3.736900e-12 | 3.736900e-12 | 3.736900e-12 | 0.000000e0 |
| 13 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 13 | peak_molt_stress_index | 3 | 5.029796e-1 | 5.015885e-1 | 5.050239e-1 | 1.476595e-3 |
| 13 | shrimp_survival_fraction | 3 | 5.398860e-1 | 4.307692e-1 | 6.111111e-1 | 7.834810e-2 |
| 13 | final_adult_shrimp_count | 3 | 4.000000e0 | 2.000000e0 | 6.000000e0 | 1.632993e0 |
| 13 | max_budget_residual_mg | 3 | 3.786379e-12 | 3.736900e-12 | 3.885336e-12 | 6.997379e-14 |
| 14 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 14 | peak_molt_stress_index | 3 | 3.135343e-1 | 3.134614e-1 | 3.136086e-1 | 6.009551e-5 |
| 14 | shrimp_survival_fraction | 3 | 6.740741e-1 | 6.333333e-1 | 7.444444e-1 | 4.996569e-2 |
| 14 | final_adult_shrimp_count | 3 | 6.333333e0 | 5.000000e0 | 8.000000e0 | 1.247219e0 |
| 14 | max_budget_residual_mg | 3 | 3.851401e-12 | 3.736900e-12 | 4.055423e-12 | 1.446253e-13 |
| 15 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 15 | peak_molt_stress_index | 3 | 5.777646e-1 | 5.776409e-1 | 5.778795e-1 | 9.759928e-5 |
| 15 | shrimp_survival_fraction | 3 | 6.777778e-1 | 6.333333e-1 | 7.444444e-1 | 4.800549e-2 |
| 15 | final_adult_shrimp_count | 3 | 6.333333e0 | 5.000000e0 | 8.000000e0 | 1.247219e0 |
| 15 | max_budget_residual_mg | 3 | 3.745226e-12 | 3.736900e-12 | 3.761880e-12 | 1.177569e-14 |

### Sensitivity of `peak_osmotic_stress_index`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | 2.511452e-1 | -1.255726e-1 | 0.000000e0 | 5.561509e-4 | 5.561509e-4 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | -0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | -0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |

### Sensitivity of `peak_molt_stress_index`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | 8.194454e-1 | -1.837112e-1 | 9.814883e-5 | 1.709707e-4 | 1.013727e-4 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | 6.846419e-1 | 1.534897e-1 | 9.814883e-5 | 1.104312e-3 | 1.122098e-3 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | 6.014776e-1 | -1.348451e-1 | 9.814883e-5 | 6.009551e-5 | 3.906072e-5 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 5.771235e-1 | 1.293851e-1 | 9.814883e-5 | 9.759928e-5 | 3.506059e-6 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | 2.394970e-1 | -5.369275e-2 | 9.814883e-5 | 2.789744e-4 | 3.683184e-4 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | 2.435447e-1 | 5.460021e-2 | 9.814883e-5 | 1.476595e-3 | 1.572536e-3 | 3 |

### Sensitivity of `shrimp_survival_fraction`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | -6.574295e-1 | 2.215781e-1 | 4.996569e-2 | 1.229751e-2 | 4.403708e-2 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | -7.582418e-1 | -2.555556e-1 | 4.996569e-2 | 2.283116e-2 | 5.051178e-2 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | -4.510272e-1 | 1.520129e-1 | 4.996569e-2 | 3.094805e-2 | 4.441701e-2 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | -3.981403e-1 | -1.341880e-1 | 4.996569e-2 | 7.834810e-2 | 5.548319e-2 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | -0.000000e0 | 0.000000e0 | 4.996569e-2 | 4.996569e-2 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 1.098901e-2 | 3.703704e-3 | 4.996569e-2 | 4.800549e-2 | 5.237828e-3 | 3 |

### Sensitivity of `final_adult_shrimp_count`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | -1.894737e0 | 6.000000e0 | 1.247219e0 | 9.428090e-1 | 2.160247e0 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | -1.052632e0 | -3.333333e0 | 1.247219e0 | 8.164966e-1 | 4.714045e-1 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | -1.473684e0 | 4.666667e0 | 1.247219e0 | 0.000000e0 | 1.247219e0 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | -7.368421e-1 | -2.333333e0 | 1.247219e0 | 1.632993e0 | 2.357023e0 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | -0.000000e0 | 0.000000e0 | 1.247219e0 | 1.247219e0 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 0.000000e0 | 0.000000e0 | 1.247219e0 | 1.247219e0 | 0.000000e0 | 3 |

### Sensitivity of `max_budget_residual_mg`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | -1.089504e-1 | 2.040220e-13 | 1.177569e-14 | 2.156803e-13 | 2.240379e-13 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | 1.449181e-1 | 2.713755e-13 | 1.177569e-14 | 2.779255e-13 | 2.665891e-13 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | -5.669848e-2 | 1.061743e-13 | 1.177569e-14 | 1.446253e-13 | 1.501532e-13 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 0.000000e0 | 0.000000e0 | 1.177569e-14 | 1.177569e-14 | 0.000000e0 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | 4.446552e-3 | -8.326673e-15 | 1.177569e-14 | 0.000000e0 | 1.177569e-14 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | 2.197585e-2 | 4.115227e-14 | 1.177569e-14 | 6.997379e-14 | 7.654402e-14 | 3 |

Mean paired response changes direction over the tested values for osmotic_acclimation_tau_days.

## equal_replacement_sudden

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 16 | Baseline | 3/3 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 16 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 16 | peak_molt_stress_index | 3 | 4.962974e-1 | 4.953442e-1 | 4.970899e-1 | 7.216983e-4 |
| 16 | shrimp_survival_fraction | 3 | 8.888889e-1 | 8.555556e-1 | 9.444444e-1 | 3.954473e-2 |
| 16 | final_adult_shrimp_count | 3 | 9.000000e0 | 7.000000e0 | 1.100000e1 | 1.632993e0 |
| 16 | max_budget_residual_mg | 3 | 4.946488e-12 | 4.560352e-12 | 5.709211e-12 | 5.393408e-13 |

## equal_replacement_staged

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 17 | Baseline | 3/3 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 17 | peak_osmotic_stress_index | 3 | 4.337313e-1 | 4.329245e-1 | 4.343643e-1 | 6.005115e-4 |
| 17 | peak_molt_stress_index | 3 | 2.245482e-1 | 2.243380e-1 | 2.249148e-1 | 2.601525e-4 |
| 17 | shrimp_survival_fraction | 3 | 8.405797e-1 | 8.086957e-1 | 8.869565e-1 | 3.355315e-2 |
| 17 | final_adult_shrimp_count | 3 | 1.000000e1 | 8.000000e0 | 1.100000e1 | 1.414214e0 |
| 17 | max_budget_residual_mg | 3 | 4.581113e-12 | 4.089729e-12 | 4.826806e-12 | 3.474615e-13 |
