# Empirical comparison

[Frozen evaluation](empirical-evaluation.md) · [Sources and licenses](../../data/observations/README.md)

The stock engine, pre-M5 revision `8c78f4a5da5b31d9c06201b6f0e698280012e001` and persistence share the initial
conditions. The first sample is used for initialization and excluded from scoring.
Seed 6001. Persistence repeats the initial value.

Aquarium concentrations are digitized estimates. Technical triplicate SD was plotted
by the authors (about ±3 mg N/L for nitrate at week 11). Weekly sampling limits
peak timing. RAS DO is colorimetric with unreported concentration accuracy, ±2 min
sample timing and up to 30 min engine alignment. Error statistics describe these
individual tanks under the documented proxies. "n.d." marks a nondetect, with
its detection limit when available. A dash marks a missing observation or
undefined peak timing.

## McKnight et al. (2025), freshwater aquarium 3

The models use an assumed initial nitrite of 0 mg N/L because the post-fish reading has no numeric measurement.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 7 | 0.709 | -0.654 | -336.00 | 2/6 |
| Pre-M5 | 7 | 0.715 | -0.659 | -336.00 | 2/6 |
| Persistence | 7 | 0.626 | -0.609 | — | 0/6 |

| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.170 | 0.170 | 0.170 | 0.170 |
| 11520 | 192 | 0.110 | 0.304 | 0.305 | 0.170 |
| 21600 | 360 | 0.830 | 0.191 | 0.187 | 0.170 |
| 31680 | 528 | 0.980 | 0.109 | 0.104 | 0.170 |
| 41760 | 696 | 0.870 | 0.095 | 0.088 | 0.170 |
| 51840 | 864 | 0.900 | 0.083 | 0.074 | 0.170 |
| 61920 | 1032 | 0.870 | 0.058 | 0.049 | 0.170 |
| 72000 | 1200 | 0.890 | 0.033 | 0.027 | 0.170 |
| 82080 | 1368 | n.d. | 0.029 | 0.023 | 0.170 |
| 92160 | 1536 | n.d. | 0.028 | 0.022 | 0.170 |
| 102240 | 1704 | n.d. | 0.027 | 0.021 | 0.170 |
| 112320 | 1872 | n.d. | 0.026 | 0.021 | 0.170 |
| 122400 | 2040 | n.d. | 0.026 | 0.020 | 0.170 |

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.302 | -0.302 | — | 0/0 |
| Pre-M5 | 1 | 0.310 | -0.310 | — | 0/0 |
| Persistence | 1 | 0.390 | -0.390 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | n.d. | 0.000 | 0.000 | 0.000 |
| 11520 | 192 | n.d. | 0.175 | 0.177 | 0.000 |
| 21600 | 360 | n.d. | 0.804 | 0.812 | 0.000 |
| 31680 | 528 | n.d. | 1.626 | 1.637 | 0.000 |
| 41760 | 696 | n.d. | 2.575 | 2.591 | 0.000 |
| 51840 | 864 | n.d. | 3.359 | 3.381 | 0.000 |
| 61920 | 1032 | n.d. | 2.614 | 2.635 | 0.000 |
| 72000 | 1200 | 0.390 | 0.088 | 0.080 | 0.000 |
| 82080 | 1368 | n.d. | 0.070 | 0.064 | 0.000 |
| 92160 | 1536 | n.d. | 0.067 | 0.062 | 0.000 |
| 102240 | 1704 | n.d. | 0.065 | 0.060 | 0.000 |
| 112320 | 1872 | n.d. | 0.064 | 0.059 | 0.000 |
| 122400 | 2040 | n.d. | 0.064 | 0.058 | 0.000 |

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 12 | 3.104 | +2.948 | +168.00 | 6/11 |
| Pre-M5 | 12 | 3.114 | +2.958 | +168.00 | 6/11 |
| Persistence | 12 | 3.650 | -3.567 | — | 0/11 |

| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 1.500 | 1.500 | 1.500 | 1.500 |
| 11520 | 192 | 1.000 | 1.521 | 1.521 | 1.500 |
| 21600 | 360 | 2.200 | 1.581 | 1.581 | 1.500 |
| 31680 | 528 | 1.700 | 1.719 | 1.720 | 1.500 |
| 41760 | 696 | 2.400 | 2.084 | 2.084 | 1.500 |
| 51840 | 864 | 1.500 | 3.126 | 3.126 | 1.500 |
| 61920 | 1032 | 2.100 | 5.996 | 5.997 | 1.500 |
| 72000 | 1200 | 3.500 | 10.136 | 10.159 | 1.500 |
| 82080 | 1368 | 8.300 | 11.453 | 11.472 | 1.500 |
| 92160 | 1536 | 9.600 | 12.729 | 12.749 | 1.500 |
| 102240 | 1704 | 8.800 | 14.004 | 14.023 | 1.500 |
| 112320 | 1872 | 11.500 | 15.278 | 15.298 | 1.500 |
| 122400 | 2040 | 8.200 | 16.552 | 16.571 | 1.500 |

## Ortega Fernández et al. (2026), goldfish RAS

### DO (mg/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 11 | 2.517 | -0.579 | -23.57 | 0/8 |
| Pre-M5 | 11 | 2.509 | -0.592 | -23.57 | 0/8 |
| Persistence | 11 | 2.382 | +0.564 | — | 0/8 |

| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 9.200 | 9.200 | 9.200 | 9.200 |
| 345 | 6 | 7.300 | 8.249 | 8.194 | 9.200 |
| 510 | 9 | 11.200 | 8.119 | 8.085 | 9.200 |
| 630 | 11 | 6.700 | 8.075 | 8.052 | 9.200 |
| 675 | 11 | 4.400 | 8.075 | 8.052 | 9.200 |
| 765 | 13 | 7.100 | 8.050 | 8.035 | 9.200 |
| 1759 | 29 | 13.100 | 8.010 | 8.011 | 9.200 |
| 1930 | 32 | 10.200 | 8.011 | 8.012 | 9.200 |
| 2120 | 35 | 10.200 | 8.010 | 8.012 | 9.200 |
| 2160 | 36 | 10.100 | 8.010 | 8.011 | 9.200 |
| 2235 | 37 | 4.300 | 8.010 | 8.011 | 9.200 |
| 2310 | 39 | 10.400 | 8.010 | 8.011 | 9.200 |
