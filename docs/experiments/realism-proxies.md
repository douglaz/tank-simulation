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
| 0 | ph_range | 3 | 1.598099e0 | 1.597866e0 | 1.598254e0 | 1.678901e-4 |
| 0 | final_plant_biomass_g | 3 | 1.276740e1 | 1.276328e1 | 1.277268e1 | 3.925855e-3 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.211144e-2 | 3.039948e-2 | 3.376145e-2 | 1.373218e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 8.804162e-2 | 8.804162e-2 | 8.804162e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 1 | ph_range | 3 | 1.601238e0 | 1.600976e0 | 1.601454e0 | 1.977176e-4 |
| 1 | final_plant_biomass_g | 3 | 1.274101e1 | 1.273626e1 | 1.274648e1 | 4.202609e-3 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.443573e-2 | 3.244103e-2 | 3.629082e-2 | 1.574768e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 8.954479e-2 | 8.954479e-2 | 8.954479e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 2 | ph_range | 3 | 1.598094e0 | 1.597863e0 | 1.598244e0 | 1.653877e-4 |
| 2 | final_plant_biomass_g | 3 | 1.276620e1 | 1.276208e1 | 1.277145e1 | 3.908836e-3 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.208676e-2 | 3.038941e-2 | 3.372934e-2 | 1.364070e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 8.802176e-2 | 8.802176e-2 | 8.802176e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 3 | ph_range | 3 | 1.603119e0 | 1.602887e0 | 1.603425e0 | 2.254196e-4 |
| 3 | final_plant_biomass_g | 3 | 7.853583e0 | 7.849912e0 | 7.858152e0 | 3.423085e-3 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.236767e-2 | 3.096958e-2 | 3.402939e-2 | 1.262995e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.226032e-2 | 8.226032e-2 | 8.226032e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 4 | ph_range | 3 | 1.474102e0 | 1.466683e0 | 1.481691e0 | 6.128074e-3 |
| 4 | final_plant_biomass_g | 3 | 7.402127e0 | 7.397805e0 | 7.406266e0 | 3.456841e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.842318e-2 | 2.712629e-2 | 2.920382e-2 | 9.233712e-4 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 8.607588e-2 | 8.607588e-2 | 8.607588e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 7.493056e-1 | 6.740741e-1 | 7.925926e-1 | 5.339785e-2 |
| 5 | ph_range | 3 | 1.106016e0 | 1.106016e0 | 1.106016e0 | 2.512148e-15 |
| 5 | final_plant_biomass_g | 3 | 1.302299e1 | 1.301338e1 | 1.303902e1 | 1.140728e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.501085e-2 | 3.338115e-2 | 3.635713e-2 | 1.231357e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 9.538699e-2 | 9.538699e-2 | 9.538699e-2 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 7.555556e-1 | 6.740741e-1 | 8.000000e-1 | 5.769541e-2 |
| 6 | ph_range | 3 | 1.402216e0 | 1.402216e0 | 1.402216e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.487181e0 | 9.485365e0 | 9.489168e0 | 1.557193e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 8.590213e-1 | 8.542608e-1 | 8.664167e-1 | 5.300850e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.789888e-1 | 1.789888e-1 | 1.789888e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 6.969697e-1 | 6.636364e-1 | 7.181818e-1 | 2.386063e-2 |
| 7 | ph_range | 3 | 1.597818e0 | 1.597060e0 | 1.598835e0 | 7.473770e-4 |
| 7 | final_plant_biomass_g | 3 | 1.230363e1 | 1.229857e1 | 1.231104e1 | 5.357101e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.450775e-2 | 3.282322e-2 | 3.621082e-2 | 1.383042e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.207572e-2 | 8.052792e-2 | 8.366330e-2 | 1.280324e-3 |
| 7 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 8 | ph_range | 3 | 1.598233e0 | 1.597917e0 | 1.598753e0 | 3.708401e-4 |
| 8 | final_plant_biomass_g | 3 | 1.326438e1 | 1.325978e1 | 1.326976e1 | 4.109735e-3 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.198638e-2 | 3.049349e-2 | 3.357271e-2 | 1.258822e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.087076e-2 | 8.087076e-2 | 8.087076e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
| 9 | ph_range | 3 | 1.602789e0 | 1.602551e0 | 1.602995e0 | 1.824023e-4 |
| 9 | final_plant_biomass_g | 3 | 1.265637e1 | 1.265398e1 | 1.266062e1 | 3.012591e-3 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.194903e-2 | 3.024071e-2 | 3.365385e-2 | 1.393408e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 8.804162e-2 | 8.804162e-2 | 8.804162e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 7.333333e-1 | 6.592593e-1 | 7.925926e-1 | 5.543196e-2 |
