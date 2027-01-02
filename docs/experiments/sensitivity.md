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
| 0 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 0 | peak_nitrite_mg_n_per_l | 5 | 9.967970e-2 | 9.757070e-2 | 1.027246e-1 | 1.762957e-3 |
| 0 | final_algae_biomass_g | 5 | 6.789730e-1 | 6.253717e-1 | 7.616751e-1 | 5.807618e-2 |
| 1 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 1 | peak_nitrite_mg_n_per_l | 5 | 9.784998e-2 | 9.535110e-2 | 1.013524e-1 | 2.068682e-3 |
| 1 | final_algae_biomass_g | 5 | 6.780803e-1 | 6.248139e-1 | 7.602277e-1 | 5.765488e-2 |
| 2 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 2 | peak_nitrite_mg_n_per_l | 5 | 1.012136e-1 | 9.946856e-2 | 1.038080e-1 | 1.492969e-3 |
| 2 | final_algae_biomass_g | 5 | 6.796764e-1 | 6.258169e-1 | 7.626099e-1 | 5.833117e-2 |
| 3 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 3 | peak_nitrite_mg_n_per_l | 5 | 1.116810e-1 | 1.093137e-1 | 1.150371e-1 | 1.956401e-3 |
| 3 | final_algae_biomass_g | 5 | 6.789779e-1 | 6.253739e-1 | 7.616846e-1 | 5.807907e-2 |
| 4 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 4 | peak_nitrite_mg_n_per_l | 5 | 9.022994e-2 | 8.829863e-2 | 9.309033e-2 | 1.642161e-3 |
| 4 | final_algae_biomass_g | 5 | 6.789693e-1 | 6.253701e-1 | 7.616677e-1 | 5.807392e-2 |
| 5 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 5 | peak_nitrite_mg_n_per_l | 5 | 1.004393e-1 | 9.842394e-2 | 1.033744e-1 | 1.694238e-3 |
| 5 | final_algae_biomass_g | 5 | 6.788520e-1 | 6.252984e-1 | 7.614790e-1 | 5.802432e-2 |
| 6 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 6 | peak_nitrite_mg_n_per_l | 5 | 9.884723e-2 | 9.667416e-2 | 1.019637e-1 | 1.810253e-3 |
| 6 | final_algae_biomass_g | 5 | 6.791030e-1 | 6.254508e-1 | 7.618858e-1 | 5.813203e-2 |
| 7 | shrimp_survival_fraction | 5 | 4.608454e-1 | 4.285714e-1 | 5.062500e-1 | 2.694627e-2 |
| 7 | peak_nitrite_mg_n_per_l | 5 | 9.933076e-2 | 9.734157e-2 | 1.022093e-1 | 1.667814e-3 |
| 7 | final_algae_biomass_g | 5 | 7.139993e-1 | 6.478997e-1 | 8.097030e-1 | 6.726292e-2 |
| 8 | shrimp_survival_fraction | 5 | 4.750577e-1 | 4.387755e-1 | 5.000000e-1 | 2.127997e-2 |
| 8 | peak_nitrite_mg_n_per_l | 5 | 1.000299e-1 | 9.781220e-2 | 1.032054e-1 | 1.839709e-3 |
| 8 | final_algae_biomass_g | 5 | 6.449760e-1 | 6.017247e-1 | 7.065716e-1 | 4.584802e-2 |
| 9 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 9 | peak_nitrite_mg_n_per_l | 5 | 9.966323e-2 | 9.754116e-2 | 1.027265e-1 | 1.775562e-3 |
| 9 | final_algae_biomass_g | 5 | 6.777835e-1 | 6.224745e-1 | 7.628908e-1 | 5.976142e-2 |
| 10 | shrimp_survival_fraction | 5 | 4.601247e-1 | 4.285714e-1 | 5.062500e-1 | 2.747358e-2 |
| 10 | peak_nitrite_mg_n_per_l | 5 | 9.969620e-2 | 9.760020e-2 | 1.027229e-1 | 1.750504e-3 |
| 10 | final_algae_biomass_g | 5 | 6.801675e-1 | 6.280064e-1 | 7.607573e-1 | 5.649643e-2 |
| 11 | shrimp_survival_fraction | 5 | 4.594917e-1 | 4.217687e-1 | 4.847458e-1 | 2.123179e-2 |
| 11 | peak_nitrite_mg_n_per_l | 5 | 9.900498e-2 | 9.730784e-2 | 1.015894e-1 | 1.470349e-3 |
| 11 | final_algae_biomass_g | 5 | 5.599895e-1 | 5.352062e-1 | 6.041374e-1 | 2.794130e-2 |
| 12 | shrimp_survival_fraction | 5 | 4.921495e-1 | 4.239130e-1 | 5.437500e-1 | 3.955721e-2 |
| 12 | peak_nitrite_mg_n_per_l | 5 | 1.004256e-1 | 9.785261e-2 | 1.039926e-1 | 2.151966e-3 |
| 12 | final_algae_biomass_g | 5 | 7.801458e-1 | 6.846572e-1 | 9.114906e-1 | 9.377126e-2 |
| 13 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 13 | peak_nitrite_mg_n_per_l | 5 | 9.967970e-2 | 9.757070e-2 | 1.027246e-1 | 1.762957e-3 |
| 13 | final_algae_biomass_g | 5 | 6.789730e-1 | 6.253717e-1 | 7.616751e-1 | 5.807618e-2 |
| 14 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 14 | peak_nitrite_mg_n_per_l | 5 | 9.967970e-2 | 9.757070e-2 | 1.027246e-1 | 1.762957e-3 |
| 14 | final_algae_biomass_g | 5 | 6.789730e-1 | 6.253717e-1 | 7.616751e-1 | 5.807618e-2 |
| 15 | shrimp_survival_fraction | 5 | 5.252156e-1 | 4.979424e-1 | 5.720000e-1 | 2.644137e-2 |
| 15 | peak_nitrite_mg_n_per_l | 5 | 9.956994e-2 | 9.758017e-2 | 1.010254e-1 | 1.295053e-3 |
| 15 | final_algae_biomass_g | 5 | 6.475061e-1 | 6.191138e-1 | 7.206917e-1 | 3.728616e-2 |
| 16 | shrimp_survival_fraction | 5 | 4.454626e-1 | 3.913043e-1 | 4.897119e-1 | 3.670845e-2 |
| 16 | peak_nitrite_mg_n_per_l | 5 | 1.000401e-1 | 9.838875e-2 | 1.010397e-1 | 9.511826e-4 |
| 16 | final_algae_biomass_g | 5 | 6.638619e-1 | 6.355322e-1 | 6.824331e-1 | 1.745437e-2 |
| 17 | shrimp_survival_fraction | 5 | 5.103152e-1 | 4.795539e-1 | 5.567568e-1 | 2.854277e-2 |
| 17 | peak_nitrite_mg_n_per_l | 5 | 9.955632e-2 | 9.757070e-2 | 1.010254e-1 | 1.113613e-3 |
| 17 | final_algae_biomass_g | 5 | 6.771083e-1 | 6.314884e-1 | 7.243947e-1 | 3.671733e-2 |
| 18 | shrimp_survival_fraction | 5 | 4.872985e-1 | 4.572491e-1 | 5.405405e-1 | 3.016916e-2 |
| 18 | peak_nitrite_mg_n_per_l | 5 | 9.906003e-2 | 9.757070e-2 | 1.007469e-1 | 1.139762e-3 |
| 18 | final_algae_biomass_g | 5 | 6.563531e-1 | 5.948406e-1 | 7.413840e-1 | 5.154053e-2 |
| 19 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 19 | peak_nitrite_mg_n_per_l | 5 | 9.963826e-2 | 9.756725e-2 | 1.026381e-1 | 1.734390e-3 |
| 19 | final_algae_biomass_g | 5 | 6.761458e-1 | 6.235156e-1 | 7.572347e-1 | 5.698685e-2 |
| 20 | shrimp_survival_fraction | 5 | 4.594444e-1 | 4.285714e-1 | 5.062500e-1 | 2.803026e-2 |
| 20 | peak_nitrite_mg_n_per_l | 5 | 9.972533e-2 | 9.757960e-2 | 1.028168e-1 | 1.791895e-3 |
| 20 | final_algae_biomass_g | 5 | 6.809506e-1 | 6.266805e-1 | 7.646443e-1 | 5.871693e-2 |

### Sensitivity of `shrimp_survival_fraction`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `shrimp_base_mortality_per_day` | -10.0000 | -1.431538e0 | 6.577123e-2 | 2.803026e-2 | 2.644137e-2 | 4.124354e-2 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | -3.043194e-1 | -1.398179e-2 | 2.803026e-2 | 3.670845e-2 | 4.757886e-2 | 5 |
| `hatch_success_base` | -10.0000 | -1.107225e0 | 5.087081e-2 | 2.803026e-2 | 2.854277e-2 | 8.791465e-3 | 5 |
| `hatch_success_base` | +10.0000 | 6.062558e-1 | 2.785408e-2 | 2.803026e-2 | 3.016916e-2 | 2.470772e-2 | 5 |
| `periphyton_max_growth_rate_per_day` | -10.0000 | -1.028920e-3 | 4.727315e-5 | 2.803026e-2 | 2.123179e-2 | 3.074728e-2 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 7.118398e-1 | 3.270508e-2 | 2.803026e-2 | 3.955721e-2 | 2.654200e-2 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | -3.049349e-2 | 1.401006e-3 | 2.803026e-2 | 2.694627e-2 | 2.802013e-3 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | 3.398296e-1 | 1.561328e-2 | 2.803026e-2 | 2.127997e-2 | 2.534035e-2 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | -0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | 1.480641e-2 | 6.802721e-4 | 2.803026e-2 | 2.747358e-2 | 1.360544e-3 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | -0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | 0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `comammox_vmax_fraction` | -10.0000 | -0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `comammox_vmax_fraction` | +10.0000 | 0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | 0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `reaeration_kla_base` | -10.0000 | -0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `reaeration_kla_base` | +10.0000 | 0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 0.000000e0 | 0.000000e0 | 2.803026e-2 | 2.803026e-2 | 0.000000e0 | 5 |

Mean paired response changes direction over the tested values for hatch_success_base, periphyton_max_growth_rate_per_day, plant_max_growth_rate_fast_stem_per_day.

### Sensitivity of `peak_nitrite_mg_n_per_l`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -1.203989e0 | 1.200133e-2 | 1.762957e-3 | 1.956401e-3 | 2.158898e-4 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | -9.480121e-1 | -9.449756e-3 | 1.762957e-3 | 1.642161e-3 | 1.439898e-4 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | 1.835593e-1 | -1.829714e-3 | 1.762957e-3 | 2.068682e-3 | 3.674393e-4 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | 1.538828e-1 | 1.533899e-3 | 1.762957e-3 | 1.492969e-3 | 3.706079e-4 | 5 |
| `comammox_vmax_fraction` | -10.0000 | -7.620633e-2 | 7.596223e-4 | 1.762957e-3 | 1.694238e-3 | 1.001547e-4 | 5 |
| `comammox_vmax_fraction` | +10.0000 | -8.351385e-2 | -8.324635e-4 | 1.762957e-3 | 1.810253e-3 | 7.141469e-5 | 5 |
| `periphyton_max_growth_rate_per_day` | -10.0000 | 6.768846e-2 | -6.747165e-4 | 1.762957e-3 | 1.470349e-3 | 4.532876e-4 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 7.483176e-2 | 7.459207e-4 | 1.762957e-3 | 2.151966e-3 | 4.940664e-4 | 5 |
| `hatch_success_base` | -10.0000 | 1.237757e-2 | -1.233793e-4 | 1.762957e-3 | 1.113613e-3 | 9.804054e-4 | 5 |
| `hatch_success_base` | +10.0000 | -6.216586e-2 | -6.196674e-4 | 1.762957e-3 | 1.139762e-3 | 1.177059e-3 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | 1.101125e-2 | -1.097599e-4 | 1.762957e-3 | 1.295053e-3 | 8.422891e-4 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | 3.615867e-2 | 3.604286e-4 | 1.762957e-3 | 9.511826e-4 | 1.574360e-3 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | 3.500524e-2 | -3.489312e-4 | 1.762957e-3 | 1.667814e-3 | 1.296366e-4 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | 3.513245e-2 | 3.501992e-4 | 1.762957e-3 | 1.839709e-3 | 9.175635e-5 | 5 |
| `reaeration_kla_base` | -10.0000 | 4.156491e-3 | -4.143178e-5 | 1.762957e-3 | 1.734390e-3 | 3.515963e-5 | 5 |
| `reaeration_kla_base` | +10.0000 | 4.578044e-3 | 4.563380e-5 | 1.762957e-3 | 1.791895e-3 | 3.507881e-5 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | 1.652188e-3 | -1.646896e-5 | 1.762957e-3 | 1.775562e-3 | 1.657834e-5 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | 1.656104e-3 | 1.650800e-5 | 1.762957e-3 | 1.750504e-3 | 1.646073e-5 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -0.000000e0 | 0.000000e0 | 1.762957e-3 | 1.762957e-3 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 0.000000e0 | 0.000000e0 | 1.762957e-3 | 1.762957e-3 | 0.000000e0 | 5 |

Mean paired response changes direction over the tested values for hatch_success_base.

### Sensitivity of `final_algae_biomass_g`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `periphyton_max_growth_rate_per_day` | -10.0000 | 1.752403e0 | -1.189834e-1 | 5.807618e-2 | 2.794130e-2 | 3.051804e-2 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 1.490086e0 | 1.011728e-1 | 5.807618e-2 | 9.377126e-2 | 3.665888e-2 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | -5.158722e-1 | 3.502633e-2 | 5.807618e-2 | 6.726292e-2 | 9.890061e-3 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | -5.007109e-1 | -3.399692e-2 | 5.807618e-2 | 4.584802e-2 | 1.256651e-2 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | 4.634479e-1 | -3.146686e-2 | 5.807618e-2 | 3.728616e-2 | 5.088203e-2 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | -2.225574e-1 | -1.511105e-2 | 5.807618e-2 | 1.745437e-2 | 4.352321e-2 | 5 |
| `hatch_success_base` | -10.0000 | 2.746229e-2 | -1.864615e-3 | 5.807618e-2 | 3.671733e-2 | 2.502297e-2 | 5 |
| `hatch_success_base` | +10.0000 | -3.331474e-1 | -2.261981e-2 | 5.807618e-2 | 5.154053e-2 | 2.923007e-2 | 5 |
| `reaeration_kla_base` | -10.0000 | 4.163848e-2 | -2.827140e-3 | 5.807618e-2 | 5.698685e-2 | 1.091510e-3 | 5 |
| `reaeration_kla_base` | +10.0000 | 2.912667e-2 | 1.977622e-3 | 5.807618e-2 | 5.871693e-2 | 6.474829e-4 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | 1.751810e-2 | -1.189432e-3 | 5.807618e-2 | 5.976142e-2 | 1.687531e-3 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | 1.759338e-2 | 1.194543e-3 | 5.807618e-2 | 5.649643e-2 | 1.584639e-3 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | 1.314715e-2 | -8.926562e-4 | 5.807618e-2 | 5.765488e-2 | 4.265354e-4 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | 1.036111e-2 | 7.034916e-4 | 5.807618e-2 | 5.833117e-2 | 2.716191e-4 | 5 |
| `comammox_vmax_fraction` | -10.0000 | 1.781645e-3 | -1.209689e-4 | 5.807618e-2 | 5.802432e-2 | 5.187379e-5 | 5 |
| `comammox_vmax_fraction` | +10.0000 | 1.915328e-3 | 1.300456e-4 | 5.807618e-2 | 5.813203e-2 | 5.585884e-5 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -7.273939e-5 | 4.938808e-6 | 5.807618e-2 | 5.807907e-2 | 2.920338e-6 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | -5.406930e-5 | -3.671159e-6 | 5.807618e-2 | 5.807392e-2 | 2.285139e-6 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -0.000000e0 | 0.000000e0 | 5.807618e-2 | 5.807618e-2 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 0.000000e0 | 0.000000e0 | 5.807618e-2 | 5.807618e-2 | 0.000000e0 | 5 |

Mean paired response changes direction over the tested values for shrimp_base_mortality_per_day, hatch_success_base.
