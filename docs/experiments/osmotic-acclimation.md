# Experiment report

Scenario `medium_planted`, 45 days, 3 seeds per configuration.

48 runs, 0 failed an expectation or stopped with an error.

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
| 0 | max_budget_residual_mg | 3 | 3.642383e-12 | 3.403056e-12 | 4.076739e-12 | 3.076682e-13 |
| 1 | peak_osmotic_stress_index | 3 | 1.205556e-2 | 1.188134e-2 | 1.240400e-2 | 2.463857e-4 |
| 1 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.547619e-1 | 9.428571e-1 | 9.785714e-1 | 1.683588e-2 |
| 1 | final_adult_shrimp_count | 3 | 1.366667e1 | 1.300000e1 | 1.500000e1 | 9.428090e-1 |
| 1 | max_budget_residual_mg | 3 | 4.157045e-12 | 3.654632e-12 | 4.839240e-12 | 5.000435e-13 |
| 2 | peak_osmotic_stress_index | 3 | 2.179918e-1 | 2.162479e-1 | 2.194111e-1 | 1.311619e-3 |
| 2 | peak_molt_stress_index | 3 | 1.000560e-1 | 1.000000e-1 | 1.001679e-1 | 7.913724e-5 |
| 2 | shrimp_survival_fraction | 3 | 8.690476e-1 | 8.357143e-1 | 8.928571e-1 | 2.428105e-2 |
| 2 | final_adult_shrimp_count | 3 | 1.166667e1 | 1.100000e1 | 1.200000e1 | 4.714045e-1 |
| 2 | max_budget_residual_mg | 3 | 3.741785e-12 | 3.421818e-12 | 3.961276e-12 | 2.314087e-13 |
| 3 | peak_osmotic_stress_index | 3 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 |
| 3 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.571429e-1 | 9.428571e-1 | 9.785714e-1 | 1.543033e-2 |
| 3 | final_adult_shrimp_count | 3 | 1.333333e1 | 1.300000e1 | 1.400000e1 | 4.714045e-1 |
| 3 | max_budget_residual_mg | 3 | 4.330943e-12 | 3.643419e-12 | 4.674705e-12 | 4.861530e-13 |
| 4 | peak_osmotic_stress_index | 3 | 2.175286e-1 | 2.170873e-1 | 2.184072e-1 | 6.212562e-4 |
| 4 | peak_molt_stress_index | 3 | 1.175704e-1 | 1.172673e-1 | 1.178615e-1 | 2.427176e-4 |
| 4 | shrimp_survival_fraction | 3 | 9.333333e-1 | 9.000000e-1 | 9.642857e-1 | 2.629848e-2 |
| 4 | final_adult_shrimp_count | 3 | 1.266667e1 | 1.200000e1 | 1.400000e1 | 9.428090e-1 |
| 4 | max_budget_residual_mg | 3 | 3.290849e-12 | 3.233414e-12 | 3.405720e-12 | 8.122612e-14 |
| 5 | peak_osmotic_stress_index | 3 | 6.936017e-1 | 6.923193e-1 | 6.942888e-1 | 9.076010e-4 |
| 5 | peak_molt_stress_index | 3 | 3.243244e-1 | 3.232856e-1 | 3.255369e-1 | 9.272876e-4 |
| 5 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.956522e-1 | 7.739130e-1 | 3.201554e-2 |
| 5 | final_adult_shrimp_count | 3 | 7.333333e0 | 7.000000e0 | 8.000000e0 | 4.714045e-1 |
| 5 | max_budget_residual_mg | 3 | 3.510007e-12 | 3.233414e-12 | 3.943512e-12 | 3.104040e-13 |
| 6 | peak_osmotic_stress_index | 3 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 |
| 6 | peak_molt_stress_index | 3 | 1.000000e-1 | 1.000000e-1 | 1.000000e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.571429e-1 | 9.428571e-1 | 9.785714e-1 | 1.543033e-2 |
| 6 | final_adult_shrimp_count | 3 | 1.333333e1 | 1.300000e1 | 1.400000e1 | 4.714045e-1 |
| 6 | max_budget_residual_mg | 3 | 4.045061e-12 | 3.736567e-12 | 4.292122e-12 | 2.309271e-13 |
| 7 | peak_osmotic_stress_index | 3 | 5.637825e-1 | 5.637825e-1 | 5.637825e-1 | 0.000000e0 |
| 7 | peak_molt_stress_index | 3 | 2.437811e-1 | 2.434353e-1 | 2.439823e-1 | 2.456068e-4 |
| 7 | shrimp_survival_fraction | 3 | 9.130435e-1 | 8.782609e-1 | 9.478261e-1 | 2.839988e-2 |
| 7 | final_adult_shrimp_count | 3 | 1.266667e1 | 1.200000e1 | 1.300000e1 | 4.714045e-1 |
| 7 | max_budget_residual_mg | 3 | 3.535098e-12 | 3.233414e-12 | 3.978595e-12 | 3.203197e-13 |
| 8 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 8 | peak_molt_stress_index | 3 | 6.118311e-1 | 6.112739e-1 | 6.127936e-1 | 6.834412e-4 |
| 8 | shrimp_survival_fraction | 3 | 6.809117e-1 | 5.538462e-1 | 7.888889e-1 | 9.690045e-2 |
| 8 | final_adult_shrimp_count | 3 | 5.333333e0 | 2.000000e0 | 8.000000e0 | 2.494438e0 |
| 8 | max_budget_residual_mg | 3 | 3.921308e-12 | 3.822720e-12 | 4.097167e-12 | 1.246555e-13 |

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
| 9 | peak_molt_stress_index | 3 | 4.544918e-1 | 4.543430e-1 | 4.546226e-1 | 1.148350e-4 |
| 9 | shrimp_survival_fraction | 3 | 6.740741e-1 | 6.333333e-1 | 7.444444e-1 | 4.996569e-2 |
| 9 | final_adult_shrimp_count | 3 | 5.333333e0 | 4.000000e0 | 7.000000e0 | 1.247219e0 |
| 9 | max_budget_residual_mg | 3 | 3.850994e-12 | 3.622436e-12 | 4.279688e-12 | 3.033545e-13 |
| 10 | peak_osmotic_stress_index | 3 | 8.770629e-1 | 8.766998e-1 | 8.777830e-1 | 5.091900e-4 |
| 10 | peak_molt_stress_index | 3 | 2.689500e-1 | 2.687969e-1 | 2.691653e-1 | 1.567446e-4 |
| 10 | shrimp_survival_fraction | 3 | 8.985507e-1 | 8.782609e-1 | 9.130435e-1 | 1.477977e-2 |
| 10 | final_adult_shrimp_count | 3 | 1.200000e1 | 1.100000e1 | 1.300000e1 | 8.164966e-1 |
| 10 | max_budget_residual_mg | 3 | 3.488395e-12 | 3.233414e-12 | 3.770761e-12 | 2.202244e-13 |
| 11 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 11 | peak_molt_stress_index | 3 | 6.133756e-1 | 6.124164e-1 | 6.138700e-1 | 6.783795e-4 |
| 11 | shrimp_survival_fraction | 3 | 3.777778e-1 | 3.666667e-1 | 3.888889e-1 | 9.072184e-3 |
| 11 | final_adult_shrimp_count | 3 | 1.666667e0 | 1.000000e0 | 3.000000e0 | 9.428090e-1 |
| 11 | max_budget_residual_mg | 3 | 3.582616e-12 | 3.281819e-12 | 3.847589e-12 | 2.323593e-13 |
| 12 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 12 | peak_molt_stress_index | 3 | 4.004500e-1 | 4.001532e-1 | 4.006170e-1 | 2.104262e-4 |
| 12 | shrimp_survival_fraction | 3 | 8.219002e-1 | 7.913043e-1 | 8.521739e-1 | 2.485094e-2 |
| 12 | final_adult_shrimp_count | 3 | 1.133333e1 | 1.100000e1 | 1.200000e1 | 4.714045e-1 |
| 12 | max_budget_residual_mg | 3 | 4.461468e-12 | 3.546496e-12 | 5.842882e-12 | 9.938217e-13 |
| 13 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 13 | peak_molt_stress_index | 3 | 5.093343e-1 | 5.079723e-1 | 5.111879e-1 | 1.358026e-3 |
| 13 | shrimp_survival_fraction | 3 | 5.310541e-1 | 4.153846e-1 | 6.000000e-1 | 8.229230e-2 |
| 13 | final_adult_shrimp_count | 3 | 3.666667e0 | 1.000000e0 | 6.000000e0 | 2.054805e0 |
| 13 | max_budget_residual_mg | 3 | 3.649821e-12 | 3.331335e-12 | 4.113820e-12 | 3.356102e-13 |
| 14 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 14 | peak_molt_stress_index | 3 | 3.185216e-1 | 3.184152e-1 | 3.186179e-1 | 8.302139e-5 |
| 14 | shrimp_survival_fraction | 3 | 6.703704e-1 | 6.333333e-1 | 7.333333e-1 | 4.475202e-2 |
| 14 | final_adult_shrimp_count | 3 | 5.333333e0 | 4.000000e0 | 7.000000e0 | 1.247219e0 |
| 14 | max_budget_residual_mg | 3 | 3.850994e-12 | 3.622436e-12 | 4.279688e-12 | 3.033545e-13 |
| 15 | peak_osmotic_stress_index | 3 | 1.000000e0 | 1.000000e0 | 1.000000e0 | 0.000000e0 |
| 15 | peak_molt_stress_index | 3 | 5.839462e-1 | 5.838182e-1 | 5.840760e-1 | 1.052543e-4 |
| 15 | shrimp_survival_fraction | 3 | 6.666667e-1 | 6.333333e-1 | 7.333333e-1 | 4.714045e-2 |
| 15 | final_adult_shrimp_count | 3 | 5.666667e0 | 4.000000e0 | 7.000000e0 | 1.247219e0 |
| 15 | max_budget_residual_mg | 3 | 3.521923e-12 | 3.233414e-12 | 3.681500e-12 | 2.043905e-13 |

### Sensitivity of `peak_osmotic_stress_index`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | 2.458742e-1 | -1.229371e-1 | 0.000000e0 | 5.091900e-4 | 5.091900e-4 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | -0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | -0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 0.000000e0 | 3 |

### Sensitivity of `peak_molt_stress_index`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | 8.164805e-1 | -1.855419e-1 | 1.148350e-4 | 1.567446e-4 | 6.737838e-5 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | 6.991712e-1 | 1.588838e-1 | 1.148350e-4 | 6.783795e-4 | 6.984732e-4 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | 5.983396e-1 | -1.359702e-1 | 1.148350e-4 | 8.302139e-5 | 3.190786e-5 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 5.696665e-1 | 1.294544e-1 | 1.148350e-4 | 1.052543e-4 | 1.660939e-5 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | 2.378121e-1 | -5.404183e-2 | 1.148350e-4 | 2.104262e-4 | 3.069558e-4 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | 2.413353e-1 | 5.484245e-2 | 1.148350e-4 | 1.358026e-3 | 1.471703e-3 | 3 |

### Sensitivity of `shrimp_survival_fraction`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | -6.660296e-1 | 2.244767e-1 | 4.996569e-2 | 1.477977e-2 | 4.232931e-2 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | -8.791209e-1 | -2.962963e-1 | 4.996569e-2 | 9.072184e-3 | 5.158662e-2 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | -4.386049e-1 | 1.478261e-1 | 4.996569e-2 | 2.485094e-2 | 5.759270e-2 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | -4.243449e-1 | -1.430199e-1 | 4.996569e-2 | 8.229230e-2 | 7.083998e-2 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | 1.098901e-2 | -3.703704e-3 | 4.996569e-2 | 4.475202e-2 | 5.237828e-3 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | -2.197802e-2 | -7.407407e-3 | 4.996569e-2 | 4.714045e-2 | 5.237828e-3 | 3 |

Mean paired response changes direction over the tested values for osmotic_molt_risk_weight.

### Sensitivity of `final_adult_shrimp_count`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_acclimation_tau_days` | -50.0000 | -2.500000e0 | 6.666667e0 | 1.247219e0 | 8.164966e-1 | 2.054805e0 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | -1.375000e0 | -3.666667e0 | 1.247219e0 | 9.428090e-1 | 4.714045e-1 | 3 |
| `osmotic_stress_response_scale` | -50.0000 | -2.250000e0 | 6.000000e0 | 1.247219e0 | 4.714045e-1 | 1.414214e0 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | -6.250000e-1 | -1.666667e0 | 1.247219e0 | 2.054805e0 | 2.624669e0 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | -0.000000e0 | 0.000000e0 | 1.247219e0 | 1.247219e0 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | 1.250000e-1 | 3.333333e-1 | 1.247219e0 | 1.247219e0 | 4.714045e-1 | 3 |

### Sensitivity of `max_budget_residual_mg`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `osmotic_stress_response_scale` | -50.0000 | -3.170479e-1 | 6.104746e-13 | 3.033545e-13 | 9.938217e-13 | 1.121566e-12 | 3 |
| `osmotic_stress_response_scale` | +50.0000 | -1.044782e-1 | -2.011724e-13 | 3.033545e-13 | 3.356102e-13 | 5.791518e-13 | 3 |
| `osmotic_acclimation_tau_days` | -50.0000 | 1.883144e-1 | -3.625988e-13 | 3.033545e-13 | 2.202244e-13 | 1.315962e-13 | 3 |
| `osmotic_acclimation_tau_days` | +50.0000 | -1.393811e-1 | -2.683779e-13 | 3.033545e-13 | 2.323593e-13 | 3.688057e-13 | 3 |
| `osmotic_molt_risk_weight` | -50.0000 | -0.000000e0 | 0.000000e0 | 3.033545e-13 | 3.033545e-13 | 0.000000e0 | 3 |
| `osmotic_molt_risk_weight` | +50.0000 | -1.709014e-1 | -3.290701e-13 | 3.033545e-13 | 2.043905e-13 | 5.077128e-13 | 3 |

Mean paired response changes direction over the tested values for osmotic_acclimation_tau_days.
