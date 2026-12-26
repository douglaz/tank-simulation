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
| 0 | ph_range | 3 | 1.643452e0 | 1.642787e0 | 1.644642e0 | 8.434485e-4 |
| 0 | final_plant_biomass_g | 3 | 1.202563e1 | 1.200903e1 | 1.204871e1 | 1.683360e-2 |
| 0 | peak_tan_mg_n_per_l | 3 | 3.086595e-2 | 2.875493e-2 | 3.453258e-2 | 2.602599e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.537172e-2 | 9.537172e-2 | 9.537172e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.643941e0 | 1.643710e0 | 1.644339e0 | 2.827906e-4 |
| 1 | final_plant_biomass_g | 3 | 1.201141e1 | 1.199419e1 | 1.203562e1 | 1.761854e-2 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.129855e-2 | 2.927546e-2 | 3.499503e-2 | 2.617703e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.623155e-2 | 9.623155e-2 | 9.623155e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.643452e0 | 1.642787e0 | 1.644642e0 | 8.434485e-4 |
| 2 | final_plant_biomass_g | 3 | 1.202563e1 | 1.200903e1 | 1.204871e1 | 1.683360e-2 |
| 2 | peak_tan_mg_n_per_l | 3 | 3.086595e-2 | 2.875493e-2 | 3.453258e-2 | 2.602599e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.537172e-2 | 9.537172e-2 | 9.537172e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.649238e0 | 1.648236e0 | 1.651053e0 | 1.286167e-3 |
| 3 | final_plant_biomass_g | 3 | 7.071470e0 | 7.054376e0 | 7.094623e0 | 1.697996e-2 |
| 3 | peak_tan_mg_n_per_l | 3 | 3.100188e-2 | 2.928456e-2 | 3.429364e-2 | 2.328356e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.775781e-2 | 8.697740e-2 | 8.931864e-2 | 1.103670e-3 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.564776e0 | 1.562304e0 | 1.566963e0 | 1.912734e-3 |
| 4 | final_plant_biomass_g | 3 | 6.961300e0 | 6.953129e0 | 6.970077e0 | 6.932304e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.724199e-2 | 2.633660e-2 | 2.894341e-2 | 1.203916e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 9.228261e-2 | 9.228261e-2 | 9.228261e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 5 | ph_range | 3 | 1.178659e0 | 1.178659e0 | 1.178659e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.182115e1 | 1.179843e1 | 1.185433e1 | 2.399132e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.327088e-2 | 3.088695e-2 | 3.730372e-2 | 2.867395e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.073942e-1 | 1.073942e-1 | 1.073942e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.671289e0 | 1.671289e0 | 1.671289e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.119285e0 | 9.115644e0 | 9.126204e0 | 4.895218e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 9.638509e-1 | 9.533369e-1 | 9.730962e-1 | 8.116426e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.853495e-1 | 1.853495e-1 | 1.853495e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.151515e-1 | 9.000000e-1 | 9.363636e-1 | 1.545157e-2 |
| 7 | ph_range | 3 | 1.614360e0 | 1.614360e0 | 1.614360e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.017960e1 | 1.017712e1 | 1.018425e1 | 3.294618e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.389350e-2 | 3.225766e-2 | 3.703060e-2 | 2.218945e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.562269e-2 | 8.114371e-2 | 9.091400e-2 | 4.029850e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.636354e0 | 1.636180e0 | 1.636643e0 | 2.057383e-4 |
| 8 | final_plant_biomass_g | 3 | 1.239549e1 | 1.237872e1 | 1.241957e1 | 1.745650e-2 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.105868e-2 | 2.940172e-2 | 3.424827e-2 | 2.255958e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.682918e-2 | 8.682918e-2 | 8.682918e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.643908e0 | 1.643497e0 | 1.644509e0 | 4.344398e-4 |
| 9 | final_plant_biomass_g | 3 | 1.183690e1 | 1.182213e1 | 1.185498e1 | 1.361364e-2 |
| 9 | peak_tan_mg_n_per_l | 3 | 3.067892e-2 | 2.897926e-2 | 3.397240e-2 | 2.329243e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.537172e-2 | 9.537172e-2 | 9.537172e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
