# Experiment report

Scenario `medium_planted`, 60 days, 3 seeds per configuration.

30 runs, 0 failed an expectation or stopped with an error.

## proxies

| Configuration | Varied parameters | Passed seeds |
|---:|:---|---:|
| 0 | Baseline | 3/3 |
| 1 | `filter_flow_lph=50.0` | 3/3 |
| 2 | `filter_flow_lph=500.0` | 3/3 |
| 3 | `plant_selection="fast_stem_only"` | 3/3 |
| 4 | `plant_selection="root_feeding_rosette_only"` | 3/3 |
| 5 | `source_water_profile_id="hard_shrimp"` | 3/3 |
| 6 | `source_water_profile_id="ro_like"` | 3/3 |
| 7 | `substrate_preset="inert_sand"` | 3/3 |
| 8 | `substrate_preset="active_planted"` | 3/3 |
| 9 | `water_change_percent=50.0` | 3/3 |

| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |
|---:|:---|---:|---:|---:|---:|---:|
| 0 | ph_range | 3 | 1.595946e0 | 1.595835e0 | 1.596112e0 | 1.197964e-4 |
| 0 | final_plant_biomass_g | 3 | 1.447086e1 | 1.446344e1 | 1.448467e1 | 9.776829e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.938696e-2 | 3.743966e-2 | 4.262998e-2 | 2.308536e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.160348e-1 | 1.141129e-1 | 1.179504e-1 | 1.566643e-3 |
| 0 | shrimp_survival_fraction | 3 | 7.331551e-1 | 7.000000e-1 | 7.818182e-1 | 3.515611e-2 |
| 1 | ph_range | 3 | 1.600125e0 | 1.600027e0 | 1.600254e0 | 9.512608e-5 |
| 1 | final_plant_biomass_g | 3 | 1.451894e1 | 1.451086e1 | 1.453406e1 | 1.070061e-2 |
| 1 | peak_tan_mg_n_per_l | 3 | 4.207957e-2 | 4.016338e-2 | 4.589874e-2 | 2.700570e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.191692e-1 | 1.164335e-1 | 1.213620e-1 | 2.048329e-3 |
| 1 | shrimp_survival_fraction | 3 | 7.331551e-1 | 7.000000e-1 | 7.818182e-1 | 3.515611e-2 |
| 2 | ph_range | 3 | 1.595934e0 | 1.595831e0 | 1.596107e0 | 1.233943e-4 |
| 2 | final_plant_biomass_g | 3 | 1.446948e1 | 1.446208e1 | 1.448325e1 | 9.749822e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.936659e-2 | 3.744317e-2 | 4.258667e-2 | 2.291272e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.159763e-1 | 1.140699e-1 | 1.178799e-1 | 1.555437e-3 |
| 2 | shrimp_survival_fraction | 3 | 7.331551e-1 | 7.000000e-1 | 7.818182e-1 | 3.515611e-2 |
| 3 | ph_range | 3 | 1.600216e0 | 1.600022e0 | 1.600403e0 | 1.553542e-4 |
| 3 | final_plant_biomass_g | 3 | 9.498438e0 | 9.492328e0 | 9.509431e0 | 7.789091e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.941507e-2 | 3.785308e-2 | 4.252800e-2 | 2.201176e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 1.112017e-1 | 1.096551e-1 | 1.120762e-1 | 1.096729e-3 |
| 3 | shrimp_survival_fraction | 3 | 7.331551e-1 | 7.000000e-1 | 7.818182e-1 | 3.515611e-2 |
| 4 | ph_range | 3 | 1.402036e0 | 1.401435e0 | 1.402720e0 | 5.277590e-4 |
| 4 | final_plant_biomass_g | 3 | 8.440398e0 | 8.438288e0 | 8.443310e0 | 2.127203e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.457588e-2 | 3.394543e-2 | 3.578357e-2 | 8.542409e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.030423e-1 | 1.029720e-1 | 1.031829e-1 | 9.945443e-5 |
| 4 | shrimp_survival_fraction | 3 | 7.310160e-1 | 7.000000e-1 | 7.636364e-1 | 2.600419e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 4.662937e-15 |
| 5 | final_plant_biomass_g | 3 | 1.503441e1 | 1.502106e1 | 1.505475e1 | 1.461124e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 4.286560e-2 | 4.168337e-2 | 4.414642e-2 | 1.007949e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.238324e-1 | 1.223198e-1 | 1.268575e-1 | 2.139101e-3 |
| 5 | shrimp_survival_fraction | 3 | 7.661385e-1 | 7.411765e-1 | 8.090909e-1 | 3.050500e-2 |
| 6 | ph_range | 3 | 1.218144e0 | 1.218144e0 | 1.218144e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 1.046489e1 | 1.046071e1 | 1.046700e1 | 2.954399e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.458963e0 | 1.445104e0 | 1.468878e0 | 1.009846e-2 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 2.431755e-1 | 2.426765e-1 | 2.441736e-1 | 7.057484e-4 |
| 6 | shrimp_survival_fraction | 3 | 7.385281e-1 | 7.090909e-1 | 7.636364e-1 | 2.247750e-2 |
| 7 | ph_range | 3 | 1.603840e0 | 1.603607e0 | 1.604052e0 | 1.821342e-4 |
| 7 | final_plant_biomass_g | 3 | 1.331546e1 | 1.330574e1 | 1.333383e1 | 1.299361e-2 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.519385e-2 | 3.353293e-2 | 3.851269e-2 | 2.346773e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.043728e-2 | 7.620969e-2 | 8.566522e-2 | 3.924476e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.331551e-1 | 7.000000e-1 | 7.818182e-1 | 3.515611e-2 |
| 8 | ph_range | 3 | 1.590397e0 | 1.589746e0 | 1.590931e0 | 4.908315e-4 |
| 8 | final_plant_biomass_g | 3 | 1.498684e1 | 1.497893e1 | 1.500161e1 | 1.044941e-2 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.902937e-2 | 3.748835e-2 | 4.209199e-2 | 2.165618e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.101609e-1 | 1.081868e-1 | 1.117819e-1 | 1.488764e-3 |
| 8 | shrimp_survival_fraction | 3 | 7.331551e-1 | 7.000000e-1 | 7.818182e-1 | 3.515611e-2 |
| 9 | ph_range | 3 | 1.603017e0 | 1.602828e0 | 1.603237e0 | 1.687488e-4 |
| 9 | final_plant_biomass_g | 3 | 1.439668e1 | 1.439049e1 | 1.440794e1 | 7.974536e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.950768e-2 | 3.814325e-2 | 4.223231e-2 | 1.926609e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.152051e-1 | 1.122778e-1 | 1.168689e-1 | 2.076399e-3 |
| 9 | shrimp_survival_fraction | 3 | 7.331551e-1 | 7.000000e-1 | 7.818182e-1 | 3.515611e-2 |
