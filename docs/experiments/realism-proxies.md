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
| 0 | ph_range | 3 | 1.595378e0 | 1.595378e0 | 1.595378e0 | 0.000000e0 |
| 0 | final_plant_biomass_g | 3 | 1.184543e1 | 1.183080e1 | 1.186691e1 | 1.551753e-2 |
| 0 | peak_tan_mg_n_per_l | 3 | 2.992527e-2 | 2.777571e-2 | 3.360497e-2 | 2.614200e-3 |
| 0 | peak_nitrite_mg_n_per_l | 3 | 9.608540e-2 | 9.608540e-2 | 9.608540e-2 | 0.000000e0 |
| 0 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 1 | ph_range | 3 | 1.597997e0 | 1.597997e0 | 1.597997e0 | 0.000000e0 |
| 1 | final_plant_biomass_g | 3 | 1.184576e1 | 1.183081e1 | 1.186826e1 | 1.619373e-2 |
| 1 | peak_tan_mg_n_per_l | 3 | 3.034736e-2 | 2.826654e-2 | 3.405142e-2 | 2.625821e-3 |
| 1 | peak_nitrite_mg_n_per_l | 3 | 9.696379e-2 | 9.696379e-2 | 9.696379e-2 | 0.000000e0 |
| 1 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 2 | ph_range | 3 | 1.595378e0 | 1.595378e0 | 1.595378e0 | 0.000000e0 |
| 2 | final_plant_biomass_g | 3 | 1.184543e1 | 1.183080e1 | 1.186691e1 | 1.551753e-2 |
| 2 | peak_tan_mg_n_per_l | 3 | 2.992527e-2 | 2.777571e-2 | 3.360497e-2 | 2.614200e-3 |
| 2 | peak_nitrite_mg_n_per_l | 3 | 9.608540e-2 | 9.608540e-2 | 9.608540e-2 | 0.000000e0 |
| 2 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 3 | ph_range | 3 | 1.591246e0 | 1.591246e0 | 1.591246e0 | 0.000000e0 |
| 3 | final_plant_biomass_g | 3 | 6.939087e0 | 6.924003e0 | 6.960740e0 | 1.570102e-2 |
| 3 | peak_tan_mg_n_per_l | 3 | 2.982523e-2 | 2.806987e-2 | 3.322067e-2 | 2.401403e-3 |
| 3 | peak_nitrite_mg_n_per_l | 3 | 8.742197e-2 | 8.742197e-2 | 8.742197e-2 | 0.000000e0 |
| 3 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 4 | ph_range | 3 | 1.564727e0 | 1.562259e0 | 1.566911e0 | 1.909775e-3 |
| 4 | final_plant_biomass_g | 3 | 6.961188e0 | 6.953018e0 | 6.969965e0 | 6.931711e-3 |
| 4 | peak_tan_mg_n_per_l | 3 | 2.724324e-2 | 2.633703e-2 | 2.894553e-2 | 1.204541e-3 |
| 4 | peak_nitrite_mg_n_per_l | 3 | 9.228102e-2 | 9.228102e-2 | 9.228102e-2 | 0.000000e0 |
| 4 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 5 | ph_range | 3 | 1.104413e0 | 1.104413e0 | 1.104413e0 | 0.000000e0 |
| 5 | final_plant_biomass_g | 3 | 1.164342e1 | 1.162368e1 | 1.167420e1 | 2.205520e-2 |
| 5 | peak_tan_mg_n_per_l | 3 | 3.226840e-2 | 2.991079e-2 | 3.623682e-2 | 2.822613e-3 |
| 5 | peak_nitrite_mg_n_per_l | 3 | 1.081433e-1 | 1.081433e-1 | 1.081433e-1 | 0.000000e0 |
| 5 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 6 | ph_range | 3 | 1.672439e0 | 1.672439e0 | 1.672439e0 | 0.000000e0 |
| 6 | final_plant_biomass_g | 3 | 9.120657e0 | 9.117060e0 | 9.127554e0 | 4.878439e-3 |
| 6 | peak_tan_mg_n_per_l | 3 | 9.659401e-1 | 9.554150e-1 | 9.751940e-1 | 8.124628e-3 |
| 6 | peak_nitrite_mg_n_per_l | 3 | 1.853611e-1 | 1.853611e-1 | 1.853611e-1 | 0.000000e0 |
| 6 | shrimp_survival_fraction | 3 | 9.151515e-1 | 9.000000e-1 | 9.363636e-1 | 1.545157e-2 |
| 7 | ph_range | 3 | 1.599856e0 | 1.599856e0 | 1.599856e0 | 0.000000e0 |
| 7 | final_plant_biomass_g | 3 | 1.017916e1 | 1.017669e1 | 1.018383e1 | 3.299349e-3 |
| 7 | peak_tan_mg_n_per_l | 3 | 3.389592e-2 | 3.226220e-2 | 3.702853e-2 | 2.215775e-3 |
| 7 | peak_nitrite_mg_n_per_l | 3 | 8.560973e-2 | 8.112399e-2 | 9.090497e-2 | 4.033887e-3 |
| 7 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 8 | ph_range | 3 | 1.598553e0 | 1.598553e0 | 1.598553e0 | 0.000000e0 |
| 8 | final_plant_biomass_g | 3 | 1.224508e1 | 1.222862e1 | 1.226854e1 | 1.703281e-2 |
| 8 | peak_tan_mg_n_per_l | 3 | 3.022753e-2 | 2.852822e-2 | 3.351735e-2 | 2.326683e-3 |
| 8 | peak_nitrite_mg_n_per_l | 3 | 8.751122e-2 | 8.751122e-2 | 8.751122e-2 | 0.000000e0 |
| 8 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
| 9 | ph_range | 3 | 1.595482e0 | 1.595441e0 | 1.595545e0 | 4.489763e-5 |
| 9 | final_plant_biomass_g | 3 | 1.167905e1 | 1.166503e1 | 1.169676e1 | 1.321147e-2 |
| 9 | peak_tan_mg_n_per_l | 3 | 2.975089e-2 | 2.803472e-2 | 3.310598e-2 | 2.372616e-3 |
| 9 | peak_nitrite_mg_n_per_l | 3 | 9.608540e-2 | 9.608540e-2 | 9.608540e-2 | 0.000000e0 |
| 9 | shrimp_survival_fraction | 3 | 9.432099e-1 | 9.259259e-1 | 9.777778e-1 | 2.444320e-2 |
