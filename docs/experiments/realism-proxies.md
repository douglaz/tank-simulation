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
| 0 | ph_range | 3 | 1.702958e0 | 1.702958e0 | 1.702958e0 | 0.000000e0 |
| 0 | final_plant_biomass_g | 3 | 8.420399e0 | 8.417236e0 | 8.424962e0 | 3.305955e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 4.071984e-2 | 3.935109e-2 | 4.211501e-2 | 1.128521e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 1.159358e-1 | 1.158271e-1 | 1.161532e-1 | 1.537233e-4 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.708879e0 | 1.708879e0 | 1.708879e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 8.476743e0 | 8.470191e0 | 8.481169e0 | 4.727016e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 4.027572e-2 | 3.858543e-2 | 4.254223e-2 | 1.665950e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 1.174819e-1 | 1.168808e-1 | 1.186840e-1 | 8.500616e-4 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.702958e0 | 1.702958e0 | 1.702958e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 8.420399e0 | 8.417236e0 | 8.424962e0 | 3.305955e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 4.071984e-2 | 3.935109e-2 | 4.211501e-2 | 1.128521e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 1.159358e-1 | 1.158271e-1 | 1.161532e-1 | 1.537233e-4 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.677462e0 | 1.677462e0 | 1.677462e0 | 0.000000e0 |
| 3 | final_plant_biomass_g | 3 | 5.719990e0 | 5.714291e0 | 5.723717e0 | 4.092631e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.124838e-2 | 3.041758e-2 | 3.272924e-2 | 1.049725e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.799992e-2 | 8.505107e-2 | 9.324689e-2 | 3.719668e-3 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.664233e0 | 1.664233e0 | 1.664233e0 | 0.000000e0 |
| 4 | final_plant_biomass_g | 3 | 3.644682e0 | 3.644304e0 | 3.644886e0 | 2.676386e-4 |
| 4 | peak_tan_mg_n_per_l | 3 | 3.190391e-2 | 3.074364e-2 | 3.330042e-2 | 1.057083e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 1.031214e-1 | 1.030860e-1 | 1.031921e-1 | 5.000037e-5 |
| 4 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 5 | ph_range | 3 | 1.283983e0 | 1.283983e0 | 1.283983e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 9.410273e0 | 9.407715e0 | 9.413403e0 | 2.356856e-3 |
| 5 | peak_tan_mg_n_per_l | 3 | 4.515309e-2 | 4.323126e-2 | 4.629095e-2 | 1.366597e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.287246e-1 | 1.270368e-1 | 1.308767e-1 | 1.601636e-3 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.872544e0 | 1.872544e0 | 1.872544e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 5.810132e0 | 5.802518e0 | 5.814189e0 | 5.388038e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 1.564551e0 | 1.554646e0 | 1.573064e0 | 7.583278e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 2.774840e-1 | 2.758753e-1 | 2.807015e-1 | 2.275109e-3 |
| 6 | shrimp_survival_fraction | 3 | 9.121212e-1 | 8.909091e-1 | 9.454545e-1 | 2.386063e-2 |
| 7 | ph_range | 3 | 1.607454e0 | 1.607454e0 | 1.607454e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 7.214280e0 | 7.211779e0 | 7.215558e0 | 1.768351e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.331740e-2 | 3.177564e-2 | 3.503759e-2 | 1.337649e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 1.068150e-1 | 1.065061e-1 | 1.074328e-1 | 4.368252e-4 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.710464e0 | 1.710464e0 | 1.710464e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 8.877585e0 | 8.874892e0 | 8.880910e0 | 2.497208e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.837629e-2 | 3.697425e-2 | 3.930868e-2 | 1.009230e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 1.125753e-1 | 1.108431e-1 | 1.151504e-1 | 1.856671e-3 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.702958e0 | 1.702958e0 | 1.702958e0 | 0.000000e0 |
| 9 | final_plant_biomass_g | 3 | 8.299694e0 | 8.296357e0 | 8.303147e0 | 2.773312e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 4.011904e-2 | 3.780808e-2 | 4.134725e-2 | 1.635173e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 1.121618e-1 | 1.089676e-1 | 1.178601e-1 | 4.039149e-3 |
| 9 | shrimp_survival_fraction | 3 | 9.359147e-1 | 9.090909e-1 | 9.727273e-1 | 2.692246e-2 |
