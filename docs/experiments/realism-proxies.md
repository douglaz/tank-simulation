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
| 0 | ph_range | 3 | 1.628082e0 | 1.627981e0 | 1.628237e0 | 1.113969e-4 |
| 0 | final_plant_biomass_g | 3 | 1.232074e1 | 1.230486e1 | 1.234553e1 | 1.776178e-2 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.537073e-2 | 3.516158e-2 | 3.578904e-2 | 2.957856e-4 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.102625e-1 | 1.102625e-1 | 1.102625e-1 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.631969e0 | 1.631969e0 | 1.631969e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.230930e1 | 1.229278e1 | 1.233607e1 | 1.910071e-2 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.565334e-2 | 3.532679e-2 | 3.630645e-2 | 4.618135e-4 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.107902e-1 | 1.107902e-1 | 1.107902e-1 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.628082e0 | 1.627981e0 | 1.628237e0 | 1.113969e-4 |
| 2 | final_plant_biomass_g | 3 | 1.232074e1 | 1.230486e1 | 1.234553e1 | 1.776178e-2 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.537073e-2 | 3.516158e-2 | 3.578904e-2 | 2.957856e-4 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.102625e-1 | 1.102625e-1 | 1.102625e-1 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.631176e0 | 1.630754e0 | 1.631930e0 | 5.338549e-4 |
| 3 | final_plant_biomass_g | 3 | 7.479822e0 | 7.465220e0 | 7.505354e0 | 1.811573e-2 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.409829e-2 | 3.409829e-2 | 3.409829e-2 | 0.000000e0 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 1.012665e-1 | 1.012665e-1 | 1.012665e-1 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.476282e0 | 1.476282e0 | 1.476282e0 | 0.000000e0 |
| 4 | final_plant_biomass_g | 3 | 7.195401e0 | 7.190408e0 | 7.197980e0 | 3.531170e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.386150e-2 | 3.386150e-2 | 3.386150e-2 | 0.000000e0 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.144448e-1 | 1.144448e-1 | 1.144448e-1 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.444444e-1 | 7.851852e-1 | 9.185185e-1 | 5.543196e-2 |
| 5 | ph_range | 3 | 1.175449e0 | 1.175449e0 | 1.175449e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.205014e1 | 1.203044e1 | 1.208368e1 | 2.384251e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.805303e-2 | 3.766151e-2 | 3.883605e-2 | 5.536834e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.252036e-1 | 1.252036e-1 | 1.252036e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.668447e0 | 1.668447e0 | 1.668447e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.083971e0 | 9.080055e0 | 9.091311e0 | 5.194076e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.032217e0 | 1.020628e0 | 1.042051e0 | 8.833429e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.942427e-1 | 1.942427e-1 | 1.942427e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.151515e-1 | 9.000000e-1 | 9.363636e-1 | 1.545157e-2 |
| 7 | ph_range | 3 | 1.604293e0 | 1.604293e0 | 1.604293e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.032979e1 | 1.032627e1 | 1.033447e1 | 3.447137e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 2.919543e-2 | 2.682681e-2 | 3.291786e-2 | 2.664562e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.823346e-2 | 7.573512e-2 | 8.227899e-2 | 2.886856e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.626282e0 | 1.626146e0 | 1.626491e0 | 1.501371e-4 |
| 8 | final_plant_biomass_g | 3 | 1.267472e1 | 1.265562e1 | 1.270420e1 | 2.114758e-2 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.185781e-2 | 3.124174e-2 | 3.308994e-2 | 8.712465e-4 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.021374e-1 | 1.021374e-1 | 1.021374e-1 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.629544e0 | 1.629417e0 | 1.629637e0 | 9.280898e-5 |
| 9 | final_plant_biomass_g | 3 | 1.211255e1 | 1.209582e1 | 1.213360e1 | 1.572321e-2 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.516158e-2 | 3.516158e-2 | 3.516158e-2 | 0.000000e0 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.102625e-1 | 1.102625e-1 | 1.102625e-1 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
