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
| 0 | ph_range | 3 | 1.628064e0 | 1.627981e0 | 1.628210e0 | 1.034009e-4 |
| 0 | final_plant_biomass_g | 3 | 1.230542e1 | 1.230428e1 | 1.230711e1 | 1.221540e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.516158e-2 | 3.516158e-2 | 3.516158e-2 | 0.000000e0 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.102625e-1 | 1.102625e-1 | 1.102625e-1 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.631969e0 | 1.631969e0 | 1.631969e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.229390e1 | 1.229252e1 | 1.229639e1 | 1.766997e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.532679e-2 | 3.532679e-2 | 3.532679e-2 | 0.000000e0 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.107902e-1 | 1.107902e-1 | 1.107902e-1 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.628064e0 | 1.627981e0 | 1.628210e0 | 1.034009e-4 |
| 2 | final_plant_biomass_g | 3 | 1.230542e1 | 1.230428e1 | 1.230711e1 | 1.221540e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.516158e-2 | 3.516158e-2 | 3.516158e-2 | 0.000000e0 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.102625e-1 | 1.102625e-1 | 1.102625e-1 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.630034e0 | 1.628476e0 | 1.630846e0 | 1.102454e-3 |
| 3 | final_plant_biomass_g | 3 | 7.464256e0 | 7.460896e0 | 7.466654e0 | 2.447178e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.409829e-2 | 3.409829e-2 | 3.409829e-2 | 0.000000e0 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 1.012665e-1 | 1.012665e-1 | 1.012665e-1 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.476282e0 | 1.476282e0 | 1.476282e0 | 0.000000e0 |
| 4 | final_plant_biomass_g | 3 | 7.195402e0 | 7.190408e0 | 7.197980e0 | 3.532102e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.386150e-2 | 3.386150e-2 | 3.386150e-2 | 0.000000e0 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.144448e-1 | 1.144448e-1 | 1.144448e-1 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 8.444444e-1 | 7.851852e-1 | 9.185185e-1 | 5.543196e-2 |
| 5 | ph_range | 3 | 1.175449e0 | 1.175449e0 | 1.175449e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.205014e1 | 1.203044e1 | 1.208368e1 | 2.384251e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.805303e-2 | 3.766151e-2 | 3.883605e-2 | 5.536834e-4 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.252036e-1 | 1.252036e-1 | 1.252036e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.668447e0 | 1.668447e0 | 1.668447e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.081228e0 | 9.071892e0 | 9.091570e0 | 8.064921e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.024159e0 | 1.008985e0 | 1.042561e0 | 1.389594e-2 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.942427e-1 | 1.942427e-1 | 1.942427e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.000000e-1 | 8.818182e-1 | 9.181818e-1 | 1.484539e-2 |
| 7 | ph_range | 3 | 1.604293e0 | 1.604293e0 | 1.604293e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.032648e1 | 1.032252e1 | 1.032863e1 | 2.805081e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 2.830756e-2 | 2.682676e-2 | 3.046985e-2 | 1.563406e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 7.811226e-2 | 7.552578e-2 | 8.212475e-2 | 2.876538e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.626092e0 | 1.625957e0 | 1.626172e0 | 9.559292e-5 |
| 8 | final_plant_biomass_g | 3 | 1.265623e1 | 1.265375e1 | 1.265932e1 | 2.314387e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.124174e-2 | 3.124174e-2 | 3.124174e-2 | 0.000000e0 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.021374e-1 | 1.021374e-1 | 1.021374e-1 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.629233e0 | 1.628812e0 | 1.629468e0 | 2.980212e-4 |
| 9 | final_plant_biomass_g | 3 | 1.209835e1 | 1.209582e1 | 1.210020e1 | 1.850417e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.516158e-2 | 3.516158e-2 | 3.516158e-2 | 0.000000e0 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.102625e-1 | 1.102625e-1 | 1.102625e-1 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
