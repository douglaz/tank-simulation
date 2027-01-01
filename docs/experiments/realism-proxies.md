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
| 0 | ph_range | 3 | 1.593809e0 | 1.592966e0 | 1.594238e0 | 5.959342e-4 |
| 0 | final_plant_biomass_g | 3 | 1.448625e1 | 1.448232e1 | 1.449352e1 | 5.151436e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.935003e-2 | 3.745647e-2 | 4.232194e-2 | 2.127651e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.160649e-1 | 1.141129e-1 | 1.179504e-1 | 1.567342e-3 |
| 0 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 1 | ph_range | 3 | 1.598058e0 | 1.597255e0 | 1.598536e0 | 5.713456e-4 |
| 1 | final_plant_biomass_g | 3 | 1.453237e1 | 1.452683e1 | 1.454142e1 | 6.453147e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 4.207324e-2 | 4.024759e-2 | 4.554713e-2 | 2.457480e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.191907e-1 | 1.164335e-1 | 1.213620e-1 | 2.054254e-3 |
| 1 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 2 | ph_range | 3 | 1.593799e0 | 1.592964e0 | 1.594237e0 | 5.905095e-4 |
| 2 | final_plant_biomass_g | 3 | 1.448489e1 | 1.448097e1 | 1.449214e1 | 5.134408e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.932722e-2 | 3.745165e-2 | 4.227916e-2 | 2.112683e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.160072e-1 | 1.140699e-1 | 1.178799e-1 | 1.556104e-3 |
| 2 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 3 | ph_range | 3 | 1.598498e0 | 1.597741e0 | 1.599034e0 | 5.507818e-4 |
| 3 | final_plant_biomass_g | 3 | 9.516169e0 | 9.513083e0 | 9.520312e0 | 3.044318e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.930301e-2 | 3.779820e-2 | 4.222944e-2 | 2.069577e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 1.111556e-1 | 1.094007e-1 | 1.120762e-1 | 1.241418e-3 |
| 3 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 4 | ph_range | 3 | 1.386709e0 | 1.384450e0 | 1.389112e0 | 1.906054e-3 |
| 4 | final_plant_biomass_g | 3 | 8.452611e0 | 8.451348e0 | 8.454005e0 | 1.088756e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.453304e-2 | 3.371557e-2 | 3.566360e-2 | 8.255195e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.030423e-1 | 1.029720e-1 | 1.031829e-1 | 9.945443e-5 |
| 4 | shrimp_survival_fraction | 3 | 7.511586e-1 | 7.058824e-1 | 8.181818e-1 | 4.835623e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 2.216742e-15 |
| 5 | final_plant_biomass_g | 3 | 1.503902e1 | 1.503269e1 | 1.504720e1 | 6.069938e-3 |
| 5 | peak_tan_mg_n_per_l | 3 | 4.188770e-2 | 4.088421e-2 | 4.289583e-2 | 8.212461e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.238324e-1 | 1.223198e-1 | 1.268575e-1 | 2.139101e-3 |
| 5 | shrimp_survival_fraction | 3 | 7.945006e-1 | 7.909091e-1 | 8.000000e-1 | 3.948959e-3 |
| 6 | ph_range | 3 | 1.218144e0 | 1.218144e0 | 1.218144e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 1.046293e1 | 1.046125e1 | 1.046620e1 | 2.306599e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.447407e0 | 1.441740e0 | 1.457496e0 | 7.152257e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 2.431755e-1 | 2.426765e-1 | 2.441736e-1 | 7.057484e-4 |
| 6 | shrimp_survival_fraction | 3 | 7.658009e-1 | 7.428571e-1 | 8.000000e-1 | 2.464873e-2 |
| 7 | ph_range | 3 | 1.602931e0 | 1.602931e0 | 1.602931e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.332797e1 | 1.331914e1 | 1.333997e1 | 8.793102e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.498008e-2 | 3.286726e-2 | 3.832645e-2 | 2.393310e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.037286e-2 | 7.620969e-2 | 8.536437e-2 | 3.783002e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 8 | ph_range | 3 | 1.588160e0 | 1.587513e0 | 1.589001e0 | 6.230142e-4 |
| 8 | final_plant_biomass_g | 3 | 1.499906e1 | 1.499314e1 | 1.500850e1 | 6.748427e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.897575e-2 | 3.737642e-2 | 4.182912e-2 | 2.022555e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.102029e-1 | 1.081868e-1 | 1.117819e-1 | 1.499886e-3 |
| 8 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
| 9 | ph_range | 3 | 1.601433e0 | 1.600773e0 | 1.601965e0 | 4.952288e-4 |
| 9 | final_plant_biomass_g | 3 | 1.441320e1 | 1.441009e1 | 1.441768e1 | 3.245623e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.918819e-2 | 3.771949e-2 | 4.192542e-2 | 1.937236e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.152445e-1 | 1.122778e-1 | 1.168689e-1 | 2.100975e-3 |
| 9 | shrimp_survival_fraction | 3 | 7.720143e-1 | 7.294118e-1 | 8.454545e-1 | 5.215176e-2 |
