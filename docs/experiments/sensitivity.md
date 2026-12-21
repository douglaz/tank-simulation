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
| 11 | `periphyton_max_growth_rate_per_day=0.135` | 5/5 |
| 12 | `periphyton_max_growth_rate_per_day=0.165` | 5/5 |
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
| 0 | shrimp_survival_fraction | 5 | 8.785756e-1 | 8.580645e-1 | 9.087719e-1 | 1.737985e-2 |
| 0 | peak_nitrite_mg_n_per_l | 5 | 1.149755e-1 | 1.146676e-1 | 1.162074e-1 | 6.159170e-4 |
| 0 | final_algae_biomass_g | 5 | 4.805428e-2 | 4.741891e-2 | 4.912776e-2 | 7.038103e-4 |
| 1 | shrimp_survival_fraction | 5 | 8.792773e-1 | 8.580645e-1 | 9.087719e-1 | 1.723844e-2 |
| 1 | peak_nitrite_mg_n_per_l | 5 | 1.128282e-1 | 1.120933e-1 | 1.157676e-1 | 1.469706e-3 |
| 1 | final_algae_biomass_g | 5 | 4.814177e-2 | 4.740039e-2 | 4.936561e-2 | 7.987432e-4 |
| 2 | shrimp_survival_fraction | 5 | 8.778738e-1 | 8.580645e-1 | 9.052632e-1 | 1.617554e-2 |
| 2 | peak_nitrite_mg_n_per_l | 5 | 1.169853e-1 | 1.168293e-1 | 1.176095e-1 | 3.120873e-4 |
| 2 | final_algae_biomass_g | 5 | 4.804633e-2 | 4.739931e-2 | 4.912387e-2 | 7.020892e-4 |
| 3 | shrimp_survival_fraction | 5 | 8.785756e-1 | 8.580645e-1 | 9.087719e-1 | 1.737985e-2 |
| 3 | peak_nitrite_mg_n_per_l | 5 | 1.293902e-1 | 1.290015e-1 | 1.309449e-1 | 7.773225e-4 |
| 3 | final_algae_biomass_g | 5 | 4.805427e-2 | 4.741892e-2 | 4.912770e-2 | 7.037832e-4 |
| 4 | shrimp_survival_fraction | 5 | 8.785756e-1 | 8.580645e-1 | 9.087719e-1 | 1.737985e-2 |
| 4 | peak_nitrite_mg_n_per_l | 5 | 1.036509e-1 | 1.033034e-1 | 1.050410e-1 | 6.950539e-4 |
| 4 | final_algae_biomass_g | 5 | 4.805427e-2 | 4.741890e-2 | 4.912776e-2 | 7.038182e-4 |
| 5 | shrimp_survival_fraction | 5 | 8.792773e-1 | 8.580645e-1 | 9.087719e-1 | 1.723844e-2 |
| 5 | peak_nitrite_mg_n_per_l | 5 | 1.162846e-1 | 1.160221e-1 | 1.173347e-1 | 5.250505e-4 |
| 5 | final_algae_biomass_g | 5 | 4.805429e-2 | 4.741812e-2 | 4.912755e-2 | 7.039795e-4 |
| 6 | shrimp_survival_fraction | 5 | 8.785756e-1 | 8.580645e-1 | 9.087719e-1 | 1.737985e-2 |
| 6 | peak_nitrite_mg_n_per_l | 5 | 1.136460e-1 | 1.133039e-1 | 1.150142e-1 | 6.841154e-4 |
| 6 | final_algae_biomass_g | 5 | 4.805306e-2 | 4.741936e-2 | 4.912427e-2 | 7.021712e-4 |
| 7 | shrimp_survival_fraction | 5 | 8.772287e-1 | 8.580645e-1 | 9.052632e-1 | 1.662488e-2 |
| 7 | peak_nitrite_mg_n_per_l | 5 | 1.144359e-1 | 1.139426e-1 | 1.164091e-1 | 9.865905e-4 |
| 7 | final_algae_biomass_g | 5 | 6.673860e-2 | 6.457288e-2 | 6.850343e-2 | 1.270504e-3 |
| 8 | shrimp_survival_fraction | 5 | 8.799791e-1 | 8.580645e-1 | 9.087719e-1 | 1.721070e-2 |
| 8 | peak_nitrite_mg_n_per_l | 5 | 1.156716e-1 | 1.154024e-1 | 1.167480e-1 | 5.382168e-4 |
| 8 | final_algae_biomass_g | 5 | 3.706295e-2 | 3.613366e-2 | 3.848024e-2 | 9.324624e-4 |
| 9 | shrimp_survival_fraction | 5 | 8.785756e-1 | 8.580645e-1 | 9.087719e-1 | 1.737985e-2 |
| 9 | peak_nitrite_mg_n_per_l | 5 | 1.149792e-1 | 1.146740e-1 | 1.162002e-1 | 6.104779e-4 |
| 9 | final_algae_biomass_g | 5 | 4.333089e-2 | 4.276183e-2 | 4.428638e-2 | 6.279338e-4 |
| 10 | shrimp_survival_fraction | 5 | 8.785756e-1 | 8.580645e-1 | 9.087719e-1 | 1.737985e-2 |
| 10 | peak_nitrite_mg_n_per_l | 5 | 1.149715e-1 | 1.146607e-1 | 1.162146e-1 | 6.215773e-4 |
| 10 | final_algae_biomass_g | 5 | 5.276980e-2 | 5.206273e-2 | 5.396758e-2 | 7.822249e-4 |
| 11 | shrimp_survival_fraction | 5 | 8.778738e-1 | 8.580645e-1 | 9.052632e-1 | 1.617554e-2 |
| 11 | peak_nitrite_mg_n_per_l | 5 | 1.149699e-1 | 1.146618e-1 | 1.162025e-1 | 6.162882e-4 |
| 11 | final_algae_biomass_g | 5 | 4.802091e-2 | 4.738342e-2 | 4.909696e-2 | 7.055795e-4 |
| 12 | shrimp_survival_fraction | 5 | 8.792773e-1 | 8.580645e-1 | 9.087719e-1 | 1.723844e-2 |
| 12 | peak_nitrite_mg_n_per_l | 5 | 1.149811e-1 | 1.146734e-1 | 1.162122e-1 | 6.155431e-4 |
| 12 | final_algae_biomass_g | 5 | 4.808776e-2 | 4.745466e-2 | 4.915856e-2 | 7.019710e-4 |
| 13 | shrimp_survival_fraction | 5 | 8.792773e-1 | 8.580645e-1 | 9.087719e-1 | 1.723844e-2 |
| 13 | peak_nitrite_mg_n_per_l | 5 | 1.149755e-1 | 1.146676e-1 | 1.162074e-1 | 6.159170e-4 |
| 13 | final_algae_biomass_g | 5 | 4.805430e-2 | 4.741891e-2 | 4.912776e-2 | 7.038279e-4 |
| 14 | shrimp_survival_fraction | 5 | 8.772287e-1 | 8.580645e-1 | 9.052632e-1 | 1.662488e-2 |
| 14 | peak_nitrite_mg_n_per_l | 5 | 1.149755e-1 | 1.146676e-1 | 1.162074e-1 | 6.159170e-4 |
| 14 | final_algae_biomass_g | 5 | 4.805687e-2 | 4.741891e-2 | 4.914077e-2 | 7.077945e-4 |
| 15 | shrimp_survival_fraction | 5 | 8.857499e-1 | 8.580645e-1 | 9.157895e-1 | 2.015418e-2 |
| 15 | peak_nitrite_mg_n_per_l | 5 | 1.149755e-1 | 1.146676e-1 | 1.162074e-1 | 6.159170e-4 |
| 15 | final_algae_biomass_g | 5 | 4.757490e-2 | 4.719151e-2 | 4.792969e-2 | 2.429072e-4 |
| 16 | shrimp_survival_fraction | 5 | 8.693292e-1 | 8.451613e-1 | 9.017544e-1 | 2.059326e-2 |
| 16 | peak_nitrite_mg_n_per_l | 5 | 1.149755e-1 | 1.146676e-1 | 1.162074e-1 | 6.159170e-4 |
| 16 | final_algae_biomass_g | 5 | 4.774119e-2 | 4.720243e-2 | 4.831586e-2 | 4.013893e-4 |
| 17 | shrimp_survival_fraction | 5 | 8.792308e-1 | 8.653846e-1 | 9.000000e-1 | 1.206491e-2 |
| 17 | peak_nitrite_mg_n_per_l | 5 | 1.149755e-1 | 1.146676e-1 | 1.162074e-1 | 6.159170e-4 |
| 17 | final_algae_biomass_g | 5 | 4.756019e-2 | 4.719373e-2 | 4.842968e-2 | 4.559341e-4 |
| 18 | shrimp_survival_fraction | 5 | 8.620992e-1 | 8.149254e-1 | 8.955224e-1 | 2.822436e-2 |
| 18 | peak_nitrite_mg_n_per_l | 5 | 1.149755e-1 | 1.146676e-1 | 1.162074e-1 | 6.159170e-4 |
| 18 | final_algae_biomass_g | 5 | 4.778943e-2 | 4.719425e-2 | 4.937090e-2 | 8.047772e-4 |
| 19 | shrimp_survival_fraction | 5 | 8.772853e-1 | 8.548387e-1 | 9.087719e-1 | 1.857421e-2 |
| 19 | peak_nitrite_mg_n_per_l | 5 | 1.147815e-1 | 1.144592e-1 | 1.160706e-1 | 6.445545e-4 |
| 19 | final_algae_biomass_g | 5 | 4.858224e-2 | 4.752457e-2 | 5.083879e-2 | 1.162574e-3 |
| 20 | shrimp_survival_fraction | 5 | 8.778738e-1 | 8.580645e-1 | 9.052632e-1 | 1.617554e-2 |
| 20 | peak_nitrite_mg_n_per_l | 5 | 1.151222e-1 | 1.148269e-1 | 1.163034e-1 | 5.905880e-4 |
| 20 | final_algae_biomass_g | 5 | 4.770771e-2 | 4.721215e-2 | 4.866314e-2 | 5.893529e-4 |

### Sensitivity of `shrimp_survival_fraction`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `hatch_success_base` | -10.0000 | -7.457229e-3 | 6.551739e-4 | 1.737985e-2 | 1.206491e-2 | 5.607410e-3 | 5 |
| `hatch_success_base` | +10.0000 | -1.875355e-1 | -1.647641e-2 | 1.737985e-2 | 2.822436e-2 | 1.965048e-2 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | -8.165789e-2 | 7.174263e-3 | 1.737985e-2 | 2.015418e-2 | 4.887766e-3 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | -1.052435e-1 | -9.246441e-3 | 1.737985e-2 | 2.059326e-2 | 6.230559e-3 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | 1.533067e-2 | -1.346916e-3 | 1.737985e-2 | 1.662488e-2 | 1.652053e-3 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | 1.597482e-2 | 1.403509e-3 | 1.737985e-2 | 1.721070e-2 | 2.807018e-3 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -7.987410e-3 | 7.017544e-4 | 1.737985e-2 | 1.723844e-2 | 1.403509e-3 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | -1.533067e-2 | -1.346916e-3 | 1.737985e-2 | 1.662488e-2 | 1.652053e-3 | 5 |
| `reaeration_kla_base` | -10.0000 | 1.468653e-2 | -1.290323e-3 | 1.737985e-2 | 1.857421e-2 | 1.580316e-3 | 5 |
| `reaeration_kla_base` | +10.0000 | -7.987410e-3 | -7.017544e-4 | 1.737985e-2 | 1.617554e-2 | 1.403509e-3 | 5 |
| `periphyton_max_growth_rate_per_day` | -10.0000 | 7.987410e-3 | -7.017544e-4 | 1.737985e-2 | 1.617554e-2 | 1.403509e-3 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 7.987410e-3 | 7.017544e-4 | 1.737985e-2 | 1.723844e-2 | 1.403509e-3 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | -7.987410e-3 | 7.017544e-4 | 1.737985e-2 | 1.723844e-2 | 1.403509e-3 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | -7.987410e-3 | -7.017544e-4 | 1.737985e-2 | 1.617554e-2 | 1.403509e-3 | 5 |
| `comammox_vmax_fraction` | -10.0000 | -7.987410e-3 | 7.017544e-4 | 1.737985e-2 | 1.723844e-2 | 1.403509e-3 | 5 |
| `comammox_vmax_fraction` | +10.0000 | 0.000000e0 | 0.000000e0 | 1.737985e-2 | 1.737985e-2 | 0.000000e0 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | -0.000000e0 | 0.000000e0 | 1.737985e-2 | 1.737985e-2 | 0.000000e0 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | 0.000000e0 | 0.000000e0 | 1.737985e-2 | 1.737985e-2 | 0.000000e0 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -0.000000e0 | 0.000000e0 | 1.737985e-2 | 1.737985e-2 | 0.000000e0 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | 0.000000e0 | 0.000000e0 | 1.737985e-2 | 1.737985e-2 | 0.000000e0 | 5 |

Mean paired response changes direction over the tested values for reaeration_kla_base.

### Sensitivity of `peak_nitrite_mg_n_per_l`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | -1.253717e0 | 1.441468e-2 | 6.159170e-4 | 7.773225e-4 | 1.614055e-4 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | -9.849577e-1 | -1.132460e-2 | 6.159170e-4 | 6.950539e-4 | 7.913693e-5 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | 1.867669e-1 | -2.147363e-3 | 6.159170e-4 | 1.469706e-3 | 8.537885e-4 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | 1.748021e-1 | 2.009796e-3 | 6.159170e-4 | 3.120873e-4 | 3.038297e-4 | 5 |
| `comammox_vmax_fraction` | -10.0000 | -1.138562e-1 | 1.309068e-3 | 6.159170e-4 | 5.250505e-4 | 9.086649e-5 | 5 |
| `comammox_vmax_fraction` | +10.0000 | -1.156360e-1 | -1.329531e-3 | 6.159170e-4 | 6.841154e-4 | 6.819840e-5 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | 4.693600e-2 | -5.396492e-4 | 6.159170e-4 | 9.865905e-4 | 3.706735e-4 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | 6.053621e-2 | 6.960183e-4 | 6.159170e-4 | 5.382168e-4 | 7.770020e-5 | 5 |
| `reaeration_kla_base` | -10.0000 | 1.687751e-2 | -1.940501e-4 | 6.159170e-4 | 6.445545e-4 | 2.863756e-5 | 5 |
| `reaeration_kla_base` | +10.0000 | 1.275587e-2 | 1.466613e-4 | 6.159170e-4 | 5.905880e-4 | 2.532896e-5 | 5 |
| `periphyton_max_growth_rate_per_day` | -10.0000 | 4.860724e-4 | -5.588643e-6 | 6.159170e-4 | 6.162882e-4 | 3.712118e-7 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 4.864074e-4 | 5.592495e-6 | 6.159170e-4 | 6.155431e-4 | 3.739075e-7 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | -3.227652e-4 | 3.711011e-6 | 6.159170e-4 | 6.104779e-4 | 5.439070e-6 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | -3.523714e-4 | -4.051409e-6 | 6.159170e-4 | 6.215773e-4 | 5.660299e-6 | 5 |
| `hatch_success_base` | -10.0000 | -0.000000e0 | 0.000000e0 | 6.159170e-4 | 6.159170e-4 | 0.000000e0 | 5 |
| `hatch_success_base` | +10.0000 | 0.000000e0 | 0.000000e0 | 6.159170e-4 | 6.159170e-4 | 0.000000e0 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | -0.000000e0 | 0.000000e0 | 6.159170e-4 | 6.159170e-4 | 0.000000e0 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | 0.000000e0 | 0.000000e0 | 6.159170e-4 | 6.159170e-4 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -0.000000e0 | 0.000000e0 | 6.159170e-4 | 6.159170e-4 | 0.000000e0 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 0.000000e0 | 0.000000e0 | 6.159170e-4 | 6.159170e-4 | 0.000000e0 | 5 |

### Sensitivity of `final_algae_biomass_g`

| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |
|:---|---:|---:|---:|---:|---:|---:|---:|
| `plant_max_growth_rate_fast_stem_per_day` | -10.0000 | -3.888171e0 | 1.868432e-2 | 7.038103e-4 | 1.270504e-3 | 1.099221e-3 | 5 |
| `plant_max_growth_rate_fast_stem_per_day` | +10.0000 | -2.287273e0 | -1.099133e-2 | 7.038103e-4 | 9.324624e-4 | 2.394376e-4 | 5 |
| `algae_max_growth_rate_per_day` | -10.0000 | 9.829270e-1 | -4.723385e-3 | 7.038103e-4 | 6.279338e-4 | 7.595384e-5 | 5 |
| `algae_max_growth_rate_per_day` | +10.0000 | 9.812915e-1 | 4.715525e-3 | 7.038103e-4 | 7.822249e-4 | 7.852028e-5 | 5 |
| `reaeration_kla_base` | -10.0000 | -1.098689e-1 | 5.279671e-4 | 7.038103e-4 | 1.162574e-3 | 1.552197e-3 | 5 |
| `reaeration_kla_base` | +10.0000 | -7.211975e-2 | -3.465662e-4 | 7.038103e-4 | 5.893529e-4 | 1.596271e-4 | 5 |
| `hatch_success_base` | -10.0000 | 1.028175e-1 | -4.940820e-4 | 7.038103e-4 | 4.559341e-4 | 8.990676e-4 | 5 |
| `hatch_success_base` | +10.0000 | -5.511380e-2 | -2.648454e-4 | 7.038103e-4 | 8.047772e-4 | 4.309377e-4 | 5 |
| `shrimp_base_mortality_per_day` | -10.0000 | 9.975629e-2 | -4.793716e-4 | 7.038103e-4 | 2.429072e-4 | 7.098044e-4 | 5 |
| `shrimp_base_mortality_per_day` | +10.0000 | -6.515256e-2 | -3.130859e-4 | 7.038103e-4 | 4.013893e-4 | 5.613944e-4 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | -10.0000 | -1.820769e-2 | 8.749575e-5 | 7.038103e-4 | 7.987432e-4 | 9.579366e-5 | 5 |
| `aob_vmax_mg_n_per_g_per_hour` | +10.0000 | -1.653317e-3 | -7.944896e-6 | 7.038103e-4 | 7.020892e-4 | 1.100569e-5 | 5 |
| `periphyton_max_growth_rate_per_day` | -10.0000 | 6.942624e-3 | -3.336228e-5 | 7.038103e-4 | 7.055795e-4 | 1.816205e-6 | 5 |
| `periphyton_max_growth_rate_per_day` | +10.0000 | 6.968079e-3 | 3.348460e-5 | 7.038103e-4 | 7.019710e-4 | 1.924346e-6 | 5 |
| `shrimp_stress_mortality_scale` | -10.0000 | -4.300956e-6 | 2.066793e-8 | 7.038103e-4 | 7.038279e-4 | 4.133587e-8 | 5 |
| `shrimp_stress_mortality_scale` | +10.0000 | 5.404015e-4 | 2.596860e-6 | 7.038103e-4 | 7.077945e-4 | 5.209566e-6 | 5 |
| `comammox_vmax_fraction` | -10.0000 | -2.950530e-6 | 1.417856e-8 | 7.038103e-4 | 7.039795e-4 | 5.694741e-7 | 5 |
| `comammox_vmax_fraction` | +10.0000 | -2.531788e-4 | -1.216632e-6 | 7.038103e-4 | 7.021712e-4 | 1.861321e-6 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | -10.0000 | 2.315236e-6 | -1.112570e-8 | 7.038103e-4 | 7.037832e-4 | 2.985129e-8 | 5 |
| `nob_vmax_mg_n_per_g_per_hour` | +10.0000 | -1.694273e-6 | -8.141705e-9 | 7.038103e-4 | 7.038182e-4 | 1.308046e-8 | 5 |

Mean paired response changes direction over the tested values for hatch_success_base, shrimp_base_mortality_per_day, shrimp_stress_mortality_scale, nob_vmax_mg_n_per_g_per_hour.
