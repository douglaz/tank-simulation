# Empirical comparison

[Frozen evaluation](empirical-evaluation.md) · [Sources and licenses](../../data/observations/README.md)

The stock engine, pre-M5 revision `8c78f4a5da5b31d9c06201b6f0e698280012e001` and persistence start from the same
scored measurements. Seed 6001. Persistence repeats the initial value.

Aquarium concentrations are digitized estimates. Technical triplicate SD was plotted
by the authors (about ±3 mg N/L for nitrate at week 11). Weekly sampling limits
peak timing. RAS DO is colorimetric with unreported concentration accuracy, ±2 min
sample timing and up to 30 min engine alignment. Error statistics describe these
individual tanks under the documented proxies.

## McKnight et al. (2025), freshwater aquarium 3

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 7 | 0.701 | -0.650 | -336.00 | 2/6 |
| Pre-M5 | 7 | 0.707 | -0.655 | -336.00 | 2/6 |
| Persistence | 7 | 0.626 | -0.609 | — | 0/6 |

| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.170 | 0.170 | 0.170 | 0.170 |
| 10080 | 168 | 0.110 | 0.288 | 0.289 | 0.170 |
| 20160 | 336 | 0.830 | 0.221 | 0.218 | 0.170 |
| 30240 | 504 | 0.980 | 0.113 | 0.108 | 0.170 |
| 40320 | 672 | 0.870 | 0.097 | 0.090 | 0.170 |
| 50400 | 840 | 0.900 | 0.085 | 0.076 | 0.170 |
| 60480 | 1008 | 0.870 | 0.063 | 0.053 | 0.170 |
| 70560 | 1176 | 0.890 | 0.035 | 0.028 | 0.170 |
| 80640 | 1344 | — | 0.029 | 0.024 | 0.170 |
| 90720 | 1512 | — | 0.028 | 0.022 | 0.170 |
| 100800 | 1680 | — | 0.027 | 0.021 | 0.170 |
| 110880 | 1848 | — | 0.026 | 0.021 | 0.170 |
| 120960 | 2016 | — | 0.026 | 0.020 | 0.170 |

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 5 | 1.597 | +1.493 | -336.00 | 2/3 |
| Pre-M5 | 5 | 1.610 | +1.502 | -336.00 | 2/3 |
| Persistence | 5 | 0.116 | -0.116 | — | 0/3 |

| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.000 | 0.000 | 0.000 | 0.000 |
| 10080 | 168 | — | 0.132 | 0.134 | 0.000 |
| 20160 | 336 | 0.020 | 0.688 | 0.695 | 0.000 |
| 30240 | 504 | 0.040 | 1.502 | 1.513 | 0.000 |
| 40320 | 672 | 0.080 | 2.435 | 2.450 | 0.000 |
| 50400 | 840 | 0.050 | 3.291 | 3.313 | 0.000 |
| 60480 | 1008 | — | 2.917 | 2.940 | 0.000 |
| 70560 | 1176 | 0.390 | 0.131 | 0.121 | 0.000 |
| 80640 | 1344 | — | 0.071 | 0.065 | 0.000 |
| 90720 | 1512 | — | 0.068 | 0.062 | 0.000 |
| 100800 | 1680 | — | 0.066 | 0.060 | 0.000 |
| 110880 | 1848 | — | 0.064 | 0.059 | 0.000 |
| 120960 | 2016 | — | 0.064 | 0.058 | 0.000 |

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 12 | 2.946 | +2.774 | +168.00 | 6/11 |
| Pre-M5 | 12 | 2.957 | +2.784 | +168.00 | 6/11 |
| Persistence | 12 | 3.650 | -3.567 | — | 0/11 |

| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 1.500 | 1.500 | 1.500 | 1.500 |
| 10080 | 168 | 1.000 | 1.517 | 1.517 | 1.500 |
| 20160 | 336 | 2.200 | 1.569 | 1.569 | 1.500 |
| 30240 | 504 | 1.700 | 1.691 | 1.692 | 1.500 |
| 40320 | 672 | 2.400 | 2.006 | 2.006 | 1.500 |
| 50400 | 840 | 1.500 | 2.902 | 2.901 | 1.500 |
| 60480 | 1008 | 2.100 | 5.402 | 5.403 | 1.500 |
| 70560 | 1176 | 3.500 | 9.896 | 9.922 | 1.500 |
| 80640 | 1344 | 8.300 | 11.269 | 11.289 | 1.500 |
| 90720 | 1512 | 9.600 | 12.547 | 12.567 | 1.500 |
| 100800 | 1680 | 8.800 | 13.822 | 13.841 | 1.500 |
| 110880 | 1848 | 11.500 | 15.096 | 15.115 | 1.500 |
| 120960 | 2016 | 8.200 | 16.370 | 16.389 | 1.500 |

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
