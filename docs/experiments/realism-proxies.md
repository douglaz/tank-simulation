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
| 0 | ph_range | 3 | 1.600227e0 | 1.600042e0 | 1.600321e0 | 1.304816e-4 |
| 0 | final_plant_biomass_g | 3 | 1.277848e1 | 1.277390e1 | 1.278328e1 | 3.831979e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.467009e-2 | 3.307986e-2 | 3.623860e-2 | 1.289639e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.251329e-2 | 9.251329e-2 | 9.251329e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 1 | ph_range | 3 | 1.603159e0 | 1.602964e0 | 1.603358e0 | 1.606484e-4 |
| 1 | final_plant_biomass_g | 3 | 1.275544e1 | 1.275039e1 | 1.276055e1 | 4.148418e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.697274e-2 | 3.509925e-2 | 3.873930e-2 | 1.487967e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.369250e-2 | 9.369250e-2 | 9.369250e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 2 | ph_range | 3 | 1.600223e0 | 1.600041e0 | 1.600318e0 | 1.284392e-4 |
| 2 | final_plant_biomass_g | 3 | 1.277728e1 | 1.277271e1 | 1.278205e1 | 3.818479e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.464785e-2 | 3.307298e-2 | 3.620877e-2 | 1.280218e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.249337e-2 | 9.249337e-2 | 9.249337e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 3 | ph_range | 3 | 1.604137e0 | 1.603957e0 | 1.604341e0 | 1.575655e-4 |
| 3 | final_plant_biomass_g | 3 | 7.799323e0 | 7.795465e0 | 7.803343e0 | 3.218455e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.505870e-2 | 3.379268e-2 | 3.663172e-2 | 1.179185e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.673998e-2 | 8.673998e-2 | 8.673998e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 4 | ph_range | 3 | 1.516047e0 | 1.511749e0 | 1.522541e0 | 4.671664e-3 |
| 4 | final_plant_biomass_g | 3 | 7.674352e0 | 7.669498e0 | 7.679006e0 | 3.883925e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.175185e-2 | 3.045457e-2 | 3.255092e-2 | 9.255033e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.806535e-2 | 8.806535e-2 | 8.806535e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.493056e-1 | 6.740741e-1 | 7.925926e-1 | 5.339785e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 2.512148e-15 |
| 5 | final_plant_biomass_g | 3 | 1.306343e1 | 1.305332e1 | 1.307954e1 | 1.151328e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.753976e-2 | 3.605506e-2 | 3.874030e-2 | 1.114508e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.891356e-2 | 9.891356e-2 | 9.891356e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.534722e-1 | 6.740741e-1 | 7.937500e-1 | 5.614496e-2 |
| 6 | ph_range | 3 | 1.424369e0 | 1.424369e0 | 1.424369e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.582320e0 | 9.579517e0 | 9.585556e0 | 2.484042e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.641400e-1 | 8.573442e-1 | 8.757982e-1 | 8.281305e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.879270e-1 | 1.879270e-1 | 1.879270e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 7.000000e-1 | 6.727273e-1 | 7.181818e-1 | 1.963861e-2 |
| 7 | ph_range | 3 | 1.602931e0 | 1.602931e0 | 1.602931e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.334185e1 | 1.333660e1 | 1.334705e1 | 4.265571e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.494748e-2 | 3.357397e-2 | 3.653338e-2 | 1.217473e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.818827e-2 | 7.677059e-2 | 7.935422e-2 | 1.069676e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 8 | ph_range | 3 | 1.600476e0 | 1.600071e0 | 1.600987e0 | 3.810914e-4 |
| 8 | final_plant_biomass_g | 3 | 1.324107e1 | 1.323616e1 | 1.324603e1 | 4.029486e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.420054e-2 | 3.283500e-2 | 3.571965e-2 | 1.182649e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.462610e-2 | 8.462610e-2 | 8.462610e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 9 | ph_range | 3 | 1.604621e0 | 1.604426e0 | 1.604763e0 | 1.425547e-4 |
| 9 | final_plant_biomass_g | 3 | 1.266793e1 | 1.266529e1 | 1.267177e1 | 2.775854e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.446674e-2 | 3.280262e-2 | 3.612298e-2 | 1.355543e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.251329e-2 | 9.251329e-2 | 9.251329e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
