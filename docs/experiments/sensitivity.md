# Experiment report

Scenario `medium_planted`, 120 days, 5 seeds per configuration.

105 runs, 0 failed an expectation or stopped with an error.

## process_heuristics

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 0 | Baseline | 5/5 |
| 1 | `aob_vmax_mg_n_per_g_per_hour=225` | 5/5 |
| 2 | `aob_vmax_mg_n_per_g_per_hour=275` | 5/5 |
| 3 | `nob_vmax_mg_n_per_g_per_hour=63` | 5/5 |
| 4 | `nob_vmax_mg_n_per_g_per_hour=77` | 5/5 |
| 5 | `comammox_vmax_fraction=0.36` | 5/5 |
| 6 | `comammox_vmax_fraction=0.44` | 5/5 |
| 7 | `plant_max_growth_rate_fast_stem_per_day=0.072` | 5/5 |
| 8 | `plant_max_growth_rate_fast_stem_per_day=0.088` | 5/5 |
| 9 | `algae_max_growth_rate_per_day=0.18` | 5/5 |
| 10 | `algae_max_growth_rate_per_day=0.22` | 5/5 |
| 11 | `periphyton_max_growth_rate_per_day=0.315` | 5/5 |
| 12 | `periphyton_max_growth_rate_per_day=0.385` | 5/5 |
| 13 | `shrimp_stress_mortality_scale=0.135` | 5/5 |
| 14 | `shrimp_stress_mortality_scale=0.165` | 5/5 |
| 15 | `shrimp_base_mortality_per_day=0.0018` | 5/5 |
| 16 | `shrimp_base_mortality_per_day=0.0022` | 5/5 |
| 17 | `hatch_success_base=0.63` | 5/5 |
| 18 | `hatch_success_base=0.77` | 5/5 |
| 19 | `reaeration_kla_base=0.315` | 5/5 |
| 20 | `reaeration_kla_base=0.385` | 5/5 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 0 | shrimp_survival_fraction | 5 | 3.826561e-1 | 3.024055e-1 | 4.650000e-1 | 5.682485e-2 |
| 0 | peak_nitrite_mg_n_per_l | 5 | 9.309268e-2 | 9.251329e-2 | 9.541025e-2 | 1.158784e-3 |
| 0 | final_algae_biomass_g | 5 | 8.872650e-1 | 8.715071e-1 | 9.180936e-1 | 1.624753e-2 |
| 1 | shrimp_survival_fraction | 5 | 3.761828e-1 | 3.262411e-1 | 4.700000e-1 | 5.192144e-2 |
| 1 | peak_nitrite_mg_n_per_l | 5 | 9.043353e-2 | 8.959323e-2 | 9.379471e-2 | 1.680591e-3 |
| 1 | final_algae_biomass_g | 5 | 8.856456e-1 | 8.722838e-1 | 9.100989e-1 | 1.338396e-2 |
| 2 | shrimp_survival_fraction | 5 | 3.802952e-1 | 3.024055e-1 | 4.650000e-1 | 5.829042e-2 |
| 2 | peak_nitrite_mg_n_per_l | 5 | 9.537168e-2 | 9.498417e-2 | 9.692172e-2 | 7.750190e-4 |
| 2 | final_algae_biomass_g | 5 | 8.857764e-1 | 8.713228e-1 | 9.180971e-1 | 1.650782e-2 |
| 3 | shrimp_survival_fraction | 5 | 3.826561e-1 | 3.024055e-1 | 4.650000e-1 | 5.682485e-2 |
| 3 | peak_nitrite_mg_n_per_l | 5 | 1.033054e-1 | 1.025860e-1 | 1.061831e-1 | 1.438858e-3 |
| 3 | final_algae_biomass_g | 5 | 8.872672e-1 | 8.715096e-1 | 9.180954e-1 | 1.624732e-2 |
| 4 | shrimp_survival_fraction | 5 | 3.826561e-1 | 3.024055e-1 | 4.650000e-1 | 5.682485e-2 |
| 4 | peak_nitrite_mg_n_per_l | 5 | 8.474973e-2 | 8.423800e-2 | 8.679669e-2 | 1.023475e-3 |
| 4 | final_algae_biomass_g | 5 | 8.872635e-1 | 8.715053e-1 | 9.180924e-1 | 1.624771e-2 |
| 5 | shrimp_survival_fraction | 5 | 3.826561e-1 | 3.024055e-1 | 4.650000e-1 | 5.682485e-2 |
| 5 | peak_nitrite_mg_n_per_l | 5 | 9.407378e-2 | 9.360559e-2 | 9.594656e-2 | 9.363903e-4 |
| 5 | final_algae_biomass_g | 5 | 8.871875e-1 | 8.714406e-1 | 9.180000e-1 | 1.623860e-2 |
| 6 | shrimp_survival_fraction | 5 | 3.826561e-1 | 3.024055e-1 | 4.650000e-1 | 5.682485e-2 |
| 6 | peak_nitrite_mg_n_per_l | 5 | 9.210092e-2 | 9.143220e-2 | 9.477581e-2 | 1.337444e-3 |
| 6 | final_algae_biomass_g | 5 | 8.873343e-1 | 8.715649e-1 | 9.181766e-1 | 1.625545e-2 |
| 7 | shrimp_survival_fraction | 5 | 3.701214e-1 | 3.000000e-1 | 4.676617e-1 | 5.470763e-2 |
| 7 | peak_nitrite_mg_n_per_l | 5 | 9.329347e-2 | 9.263003e-2 | 9.594722e-2 | 1.326876e-3 |
| 7 | final_algae_biomass_g | 5 | 9.683664e-1 | 9.526390e-1 | 1.011496e0 | 2.233036e-2 |
| 8 | shrimp_survival_fraction | 5 | 3.998177e-1 | 3.455882e-1 | 4.875622e-1 | 4.843758e-2 |
| 8 | peak_nitrite_mg_n_per_l | 5 | 9.287522e-2 | 9.236413e-2 | 9.491958e-2 | 1.022181e-3 |
| 8 | final_algae_biomass_g | 5 | 8.164035e-1 | 7.937169e-1 | 8.422632e-1 | 1.694298e-2 |
| 9 | shrimp_survival_fraction | 5 | 3.710201e-1 | 2.845188e-1 | 4.650000e-1 | 5.809937e-2 |
| 9 | peak_nitrite_mg_n_per_l | 5 | 9.309397e-2 | 9.249847e-2 | 9.547597e-2 | 1.191002e-3 |
| 9 | final_algae_biomass_g | 5 | 8.948738e-1 | 8.760493e-1 | 9.138859e-1 | 1.418263e-2 |
| 10 | shrimp_survival_fraction | 5 | 3.802952e-1 | 3.024055e-1 | 4.650000e-1 | 5.829042e-2 |
| 10 | peak_nitrite_mg_n_per_l | 5 | 9.309170e-2 | 9.252807e-2 | 9.534622e-2 | 1.127259e-3 |
| 10 | final_algae_biomass_g | 5 | 8.819229e-1 | 8.675058e-1 | 9.142165e-1 | 1.649490e-2 |
| 11 | shrimp_survival_fraction | 5 | 4.124099e-1 | 3.508772e-1 | 5.315789e-1 | 6.270509e-2 |
| 11 | peak_nitrite_mg_n_per_l | 5 | 9.245537e-2 | 9.245537e-2 | 9.245537e-2 | 0.000000e0 |
| 11 | final_algae_biomass_g | 5 | 7.085158e-1 | 6.874892e-1 | 7.379798e-1 | 1.639443e-2 |
| 12 | shrimp_survival_fraction | 5 | 3.825323e-1 | 2.979452e-1 | 4.861111e-1 | 6.506634e-2 |
| 12 | peak_nitrite_mg_n_per_l | 5 | 9.389851e-2 | 9.257107e-2 | 9.887797e-2 | 2.493012e-3 |
| 12 | final_algae_biomass_g | 5 | 1.136127e0 | 1.112567e0 | 1.161304e0 | 1.563522e-2 |
| 13 | shrimp_survival_fraction | 5 | 3.826561e-1 | 3.024055e-1 | 4.650000e-1 | 5.682485e-2 |
| 13 | peak_nitrite_mg_n_per_l | 5 | 9.309268e-2 | 9.251329e-2 | 9.541025e-2 | 1.158784e-3 |
| 13 | final_algae_biomass_g | 5 | 8.872650e-1 | 8.715071e-1 | 9.180936e-1 | 1.624753e-2 |
| 14 | shrimp_survival_fraction | 5 | 3.826561e-1 | 3.024055e-1 | 4.650000e-1 | 5.682485e-2 |
| 14 | peak_nitrite_mg_n_per_l | 5 | 9.309268e-2 | 9.251329e-2 | 9.541025e-2 | 1.158784e-3 |
| 14 | final_algae_biomass_g | 5 | 8.872650e-1 | 8.715071e-1 | 9.180936e-1 | 1.624753e-2 |
| 15 | shrimp_survival_fraction | 5 | 3.658833e-1 | 2.857143e-1 | 4.658635e-1 | 6.557970e-2 |
| 15 | peak_nitrite_mg_n_per_l | 5 | 9.313874e-2 | 9.251329e-2 | 9.564054e-2 | 1.250901e-3 |
| 15 | final_algae_biomass_g | 5 | 9.134681e-1 | 8.911016e-1 | 9.400278e-1 | 1.866718e-2 |
| 16 | shrimp_survival_fraction | 5 | 3.636866e-1 | 2.534247e-1 | 4.800000e-1 | 7.744812e-2 |
| 16 | peak_nitrite_mg_n_per_l | 5 | 9.309268e-2 | 9.251329e-2 | 9.541025e-2 | 1.158784e-3 |
| 16 | final_algae_biomass_g | 5 | 8.937715e-1 | 8.789685e-1 | 9.087264e-1 | 1.194947e-2 |
| 17 | shrimp_survival_fraction | 5 | 4.050505e-1 | 3.038462e-1 | 4.800000e-1 | 6.552328e-2 |
| 17 | peak_nitrite_mg_n_per_l | 5 | 9.326999e-2 | 9.251329e-2 | 9.629679e-2 | 1.513404e-3 |
| 17 | final_algae_biomass_g | 5 | 9.418619e-1 | 9.016655e-1 | 9.935903e-1 | 3.248970e-2 |
| 18 | shrimp_survival_fraction | 5 | 3.290116e-1 | 2.644377e-1 | 3.805970e-1 | 4.496522e-2 |
| 18 | peak_nitrite_mg_n_per_l | 5 | 9.251329e-2 | 9.251329e-2 | 9.251329e-2 | 0.000000e0 |
| 18 | final_algae_biomass_g | 5 | 9.080519e-1 | 8.830174e-1 | 9.261588e-1 | 1.589664e-2 |
| 19 | shrimp_survival_fraction | 5 | 3.785469e-1 | 3.092784e-1 | 4.700000e-1 | 5.690539e-2 |
| 19 | peak_nitrite_mg_n_per_l | 5 | 9.310845e-2 | 9.265725e-2 | 9.491324e-2 | 9.023975e-4 |
| 19 | final_algae_biomass_g | 5 | 8.683304e-1 | 8.493508e-1 | 8.970771e-1 | 1.591409e-2 |
| 20 | shrimp_survival_fraction | 5 | 3.709801e-1 | 2.761506e-1 | 4.900000e-1 | 7.084375e-2 |
| 20 | peak_nitrite_mg_n_per_l | 5 | 9.308560e-2 | 9.238005e-2 | 9.590778e-2 | 1.411090e-3 |
| 20 | final_algae_biomass_g | 5 | 9.073653e-1 | 8.890244e-1 | 9.434542e-1 | 2.130688e-2 |

### Sensitivity of `shrimp_survival_fraction`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `hatch_success_base` | -10.0000 | -5.852371e-1 | 2.239446e-2 | 5.682485e-2 | 6.552328e-2 | 2.323703e-2 | 5 |
| `hatch_success_base` | +10.0000 | -1.401898e0 | -5.364449e-2 | 5.682485e-2 | 4.496522e-2 | 7.155717e-2 | 5 |
| `periphyton_max_growth_rate_per_day` | -10.0000 | -7.775612e-1 | 2.975385e-2 | 5.682485e-2 | 6.270509e-2 | 2.703175e-2 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | -3.235724e-3 | -1.238169e-4 | 5.682485e-2 | 6.506634e-2 | 3.505550e-2 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | 4.383251e-1 | -1.677278e-2 | 5.682485e-2 | 6.557970e-2 | 5.520777e-2 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | -4.957322e-1 | -1.896949e-2 | 5.682485e-2 | 7.744812e-2 | 5.322228e-2 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | 3.275710e-1 | -1.253470e-2 | 5.682485e-2 | 5.470763e-2 | 2.070902e-2 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | 4.484873e-1 | 1.716164e-2 | 5.682485e-2 | 4.843758e-2 | 3.061680e-2 | 5 |
| `reaeration_kla_base` | -10.0000 | 1.073857e-1 | -4.109179e-3 | 5.682485e-2 | 5.690539e-2 | 8.818180e-3 | 5 |
| `reaeration_kla_base` | +10.0000 | -3.051292e-1 | -1.167595e-2 | 5.682485e-2 | 7.084375e-2 | 2.182409e-2 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | 3.040835e-1 | -1.163594e-2 | 5.682485e-2 | 5.809937e-2 | 1.591532e-2 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | -6.169823e-2 | -2.360920e-3 | 5.682485e-2 | 5.829042e-2 | 4.721841e-3 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | 1.691673e-1 | -6.473291e-3 | 5.682485e-2 | 5.192144e-2 | 2.211035e-2 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | -6.169823e-2 | -2.360920e-3 | 5.682485e-2 | 5.829042e-2 | 4.721841e-3 | 5 |
| `comammox_vmax_fraction` | -10.0000 | -0.000000e0 | 0.000000e0 | 5.682485e-2 | 5.682485e-2 | 0.000000e0 | 5 |
| `comammox_vmax_fraction` | +10.0000 | 0.000000e0 | 0.000000e0 | 5.682485e-2 | 5.682485e-2 | 0.000000e0 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -0.000000e0 | 0.000000e0 | 5.682485e-2 | 5.682485e-2 | 0.000000e0 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | 0.000000e0 | 0.000000e0 | 5.682485e-2 | 5.682485e-2 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -0.000000e0 | 0.000000e0 | 5.682485e-2 | 5.682485e-2 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 0.000000e0 | 0.000000e0 | 5.682485e-2 | 5.682485e-2 | 0.000000e0 | 5 |

Mean paired response changes direction over the tested values for shrimp_base_mortality_per_day, reaeration_kla_base, algae_max_growth_rate_per_day, aob_vmax_mg_n_per_g_per_hour.

### Sensitivity of `peak_nitrite_mg_n_per_l`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -1.097048e0 | 1.021272e-2 | 1.158784e-3 | 1.438858e-3 | 2.800742e-4 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | -8.961976e-1 | -8.342944e-3 | 1.158784e-3 | 1.023475e-3 | 1.353089e-4 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | 2.856455e-1 | -2.659150e-3 | 1.158784e-3 | 1.680591e-3 | 5.218071e-4 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | 2.448099e-1 | 2.279001e-3 | 1.158784e-3 | 7.750190e-4 | 3.837653e-4 | 5 |
| `comammox_vmax_fraction` | -10.0000 | -1.053900e-1 | 9.811034e-4 | 1.158784e-3 | 9.363903e-4 | 2.223940e-4 | 5 |
| `comammox_vmax_fraction` | +10.0000 | -1.065342e-1 | -9.917558e-4 | 1.158784e-3 | 1.337444e-3 | 1.786593e-4 | 5 |
| `periphyton_max_growth_rate_per_day` | -10.0000 | 6.845985e-2 | -6.373111e-4 | 1.158784e-3 | 0.000000e0 | 1.158784e-3 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 8.656256e-2 | 8.058341e-4 | 1.158784e-3 | 2.493012e-3 | 1.337077e-3 | 5 |
| `hatch_success_base` | -10.0000 | -1.904657e-2 | 1.773096e-4 | 1.158784e-3 | 1.513404e-3 | 3.546192e-4 | 5 |
| `hatch_success_base` | +10.0000 | -6.223821e-2 | -5.793921e-4 | 1.158784e-3 | 0.000000e0 | 1.158784e-3 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | -2.156872e-2 | 2.007890e-4 | 1.158784e-3 | 1.326876e-3 | 1.680917e-4 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | -2.335946e-2 | -2.174594e-4 | 1.158784e-3 | 1.022181e-3 | 1.366035e-4 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | -4.947604e-3 | 4.605857e-5 | 1.158784e-3 | 1.250901e-3 | 1.905859e-3 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | 0.000000e0 | 0.000000e0 | 1.158784e-3 | 1.158784e-3 | 0.000000e0 | 5 |
| `reaeration_kla_base` | -10.0000 | -1.694074e-3 | 1.577059e-5 | 1.158784e-3 | 9.023975e-4 | 2.563868e-4 | 5 |
| `reaeration_kla_base` | +10.0000 | -7.604662e-4 | -7.079383e-6 | 1.158784e-3 | 1.411090e-3 | 2.523059e-4 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | -1.386025e-4 | 1.290288e-6 | 1.158784e-3 | 1.191002e-3 | 3.221802e-5 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | -1.046136e-4 | -9.738759e-7 | 1.158784e-3 | 1.127259e-3 | 3.152530e-5 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -0.000000e0 | 0.000000e0 | 1.158784e-3 | 1.158784e-3 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 0.000000e0 | 0.000000e0 | 1.158784e-3 | 1.158784e-3 | 0.000000e0 | 5 |

### Sensitivity of `final_algae_biomass_g`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `periphyton_max_growth_rate_per_day` | -10.0000 | 2.014609e0 | -1.787492e-1 | 1.624753e-2 | 1.639443e-2 | 5.331618e-3 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 2.804825e0 | 2.488623e-1 | 1.624753e-2 | 1.563522e-2 | 1.170149e-2 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | -9.140604e-1 | 8.110138e-2 | 1.624753e-2 | 2.233036e-2 | 1.006798e-2 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | -7.986511e-1 | -7.086152e-2 | 1.624753e-2 | 1.694298e-2 | 9.294295e-3 | 5 |
| `hatch_success_base` | -10.0000 | -6.153392e-1 | 5.459689e-2 | 1.624753e-2 | 3.248970e-2 | 3.654489e-2 | 5 |
| `hatch_success_base` | +10.0000 | 2.342807e-1 | 2.078691e-2 | 1.624753e-2 | 1.589664e-2 | 2.360170e-2 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | -2.953241e-1 | 2.620308e-2 | 1.624753e-2 | 1.866718e-2 | 2.659294e-2 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | 7.333219e-2 | 6.506508e-3 | 1.624753e-2 | 1.194947e-2 | 1.838936e-2 | 5 |
| `reaeration_kla_base` | -10.0000 | 2.134039e-1 | -1.893458e-2 | 1.624753e-2 | 1.591409e-2 | 2.223007e-3 | 5 |
| `reaeration_kla_base` | +10.0000 | 2.265425e-1 | 2.010032e-2 | 1.624753e-2 | 2.130688e-2 | 1.274684e-2 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | -8.575615e-2 | 7.608842e-3 | 1.624753e-2 | 1.418263e-2 | 1.142620e-2 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | -6.020856e-2 | -5.342095e-3 | 1.624753e-2 | 1.649490e-2 | 2.755327e-3 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | 1.825128e-2 | -1.619372e-3 | 1.624753e-2 | 1.338396e-2 | 7.516794e-3 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | -1.677727e-2 | -1.488589e-3 | 1.624753e-2 | 1.650782e-2 | 2.756244e-3 | 5 |
| `comammox_vmax_fraction` | -10.0000 | 8.728631e-4 | -7.744609e-5 | 1.624753e-2 | 1.623860e-2 | 9.196405e-6 | 5 |
| `comammox_vmax_fraction` | +10.0000 | 7.809625e-4 | 6.929207e-5 | 1.624753e-2 | 1.625545e-2 | 8.441105e-6 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -2.488317e-5 | 2.207797e-6 | 1.624753e-2 | 1.624732e-2 | 2.131544e-7 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | -1.724624e-5 | -1.530198e-6 | 1.624753e-2 | 1.624771e-2 | 1.848402e-7 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -0.000000e0 | 0.000000e0 | 1.624753e-2 | 1.624753e-2 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 0.000000e0 | 0.000000e0 | 1.624753e-2 | 1.624753e-2 | 0.000000e0 | 5 |

Mean paired response changes direction over the tested values for hatch_success_base, shrimp_base_mortality_per_day, aob_vmax_mg_n_per_g_per_hour.
