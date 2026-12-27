# Nitrogen start-up comparison

[Frozen evaluation](nitrogen-startup-evaluation.md) · [Diagnosis](../NITROGEN_STARTUP.md) · [Sources and licenses](../../data/observations/README.md)

McKnight et al. (2025), freshwater fish tanks, seed 6001. M6 revision
`d004592d996a3c277d631bc86aa4dc93f36ccf09`. Persistence repeats the first reading.
Exclude initialization and nondetects (n.d.) from errors. Start nitrite
at zero where undetected. A dash means missing or undefined. Sampled
falls below 0.2 mg N/L require adjacent numeric values, including the
initial sample. Score sums TAN and nitrite MAE divided by 1 mg N/L
and nitrate MAE divided by 10 mg N/L. Lower scores are better.

Aquarium 3 was seen in M6 and held out of fitting. Roughly weekly
samples can miss peaks. Marker overlap and technical variation limit
precision (week 11 aquarium 3 nitrate SD about 3 mg N/L). Unknown
feed, plant uptake and inoculation limit transfer to shrimp tanks.

## Calibration sensitivity

| AOB maximum (mg N/g/h) | NOB K (mg N/L) | Aquarium 1 | Aquarium 2 | Mean score |
|---:|---:|---:|---:|---:|
| 250 | 0.5 | 0.60978 | 0.24106 | 0.42542 |
| 250 | 0.35 | 0.60591 | 0.23284 | 0.41938 |
| 250 | 0.2 | 0.59818 | 0.23224 | 0.41521 |
| 200 | 0.5 | 0.70954 | 0.33070 | 0.52012 |
| 200 | 0.35 | 0.70640 | 0.33716 | 0.52178 |
| 200 | 0.2 | 0.69999 | 0.35121 | 0.52560 |
| 300 | 0.5 | 0.50620 | 0.21545 | 0.36082 |
| 300 | 0.35 | 0.50177 | 0.20635 | 0.35406 |
| 300 | 0.2 | 0.49297 | 0.18704 | 0.34001 |

Grid winner on aquariums 1 and 2 only, 300 mg N/g/h and 0.2 mg N/L.

## Aquarium 1 · calibration

Engine score 0.60978, M6 0.62078, persistence 0.66783, grid winner 0.49297.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.227 | +0.227 | — | 0/0 |
| M6 | 1 | 0.234 | +0.234 | — | 0/0 |
| Persistence | 1 | 0.160 | +0.160 | — | 0/0 |
| Grid winner | 1 | 0.149 | +0.149 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.220 | 0.220 | 0.220 | 0.220 | 0.220 |
| 12960 | 216 | 0.060 | 0.287 | 0.294 | 0.220 | 0.209 |
| 23040 | 384 | n.d. | 0.129 | 0.131 | 0.220 | 0.098 |
| 36000 | 600 | n.d. | 0.096 | 0.096 | 0.220 | 0.078 |

First sampled fall below 0.2 mg N/L (elapsed h), observed 216, Engine 384, M6 384, Persistence —, Grid winner 384.

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 2 | 0.344 | +0.243 | +0.00 | 1/1 |
| M6 | 2 | 0.349 | +0.242 | +0.00 | 1/1 |
| Persistence | 2 | 0.465 | -0.465 | — | 0/1 |
| Grid winner | 2 | 0.282 | +0.233 | +0.00 | 1/1 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | n.d. | 0.000 | 0.000 | 0.000 | 0.000 |
| 12960 | 216 | 0.430 | 0.329 | 0.323 | 0.000 | 0.381 |
| 23040 | 384 | 0.499 | 1.086 | 1.090 | 0.000 | 1.014 |
| 36000 | 600 | n.d. | 2.243 | 2.259 | 0.000 | 1.673 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine —, M6 —, Persistence —, Grid winner —.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 3 | 0.381 | +0.381 | +0.00 | 1/2 |
| M6 | 3 | 0.377 | +0.377 | +0.00 | 1/2 |
| Persistence | 3 | 0.433 | +0.167 | — | 0/2 |
| Grid winner | 3 | 0.618 | +0.618 | +0.00 | 2/2 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 2.700 | 2.700 | 2.700 | 2.700 | 2.700 |
| 12960 | 216 | 1.800 | 2.736 | 2.735 | 2.700 | 2.760 |
| 23040 | 384 | 2.800 | 2.825 | 2.823 | 2.700 | 2.929 |
| 36000 | 600 | 3.000 | 3.182 | 3.174 | 2.700 | 3.766 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.217 | 1.245 | 3.020 |
| 0.1 | 0.287 | 2.243 | 3.182 |
| 0.2 | 0.352 | 3.545 | 3.334 |

Maxima include all follow-up times, even when observations were censored (mg N/L).

## Aquarium 2 · calibration

Engine score 0.24106, M6 0.24472, persistence 0.56850, grid winner 0.18704.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.070 | +0.070 | — | 0/0 |
| M6 | 1 | 0.074 | +0.074 | — | 0/0 |
| Persistence | 1 | 0.030 | -0.030 | — | 0/0 |
| Grid winner | 1 | 0.031 | +0.031 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.190 | 0.190 | 0.190 | 0.190 | 0.190 |
| 10080 | 168 | 0.220 | 0.290 | 0.294 | 0.190 | 0.251 |
| 20160 | 336 | n.d. | 0.220 | 0.228 | 0.190 | 0.142 |
| 30240 | 504 | n.d. | 0.114 | 0.114 | 0.190 | 0.091 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine 504, M6 504, Persistence —, Grid winner 336.

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 2 | 0.080 | -0.048 | +0.00 | 1/1 |
| M6 | 2 | 0.079 | -0.052 | +0.00 | 1/1 |
| Persistence | 2 | 0.439 | -0.439 | — | 0/1 |
| Grid winner | 2 | 0.074 | -0.031 | +0.00 | 1/1 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.070 | 0.070 | 0.070 | 0.070 | 0.070 |
| 10080 | 168 | 0.330 | 0.202 | 0.199 | 0.070 | 0.225 |
| 20160 | 336 | 0.687 | 0.719 | 0.714 | 0.070 | 0.730 |
| 30240 | 504 | n.d. | 1.448 | 1.457 | 0.070 | 1.250 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine —, M6 —, Persistence —, Grid winner —.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 3 | 0.911 | -0.496 | +168.00 | 0/2 |
| M6 | 3 | 0.913 | -0.498 | +168.00 | 0/2 |
| Persistence | 3 | 1.000 | -0.600 | — | 0/2 |
| Grid winner | 3 | 0.820 | -0.395 | +168.00 | 1/2 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 2.100 | 2.100 | 2.100 | 2.100 | 2.100 |
| 10080 | 168 | 1.500 | 2.122 | 2.122 | 2.100 | 2.138 |
| 20160 | 336 | 3.400 | 2.180 | 2.178 | 2.100 | 2.246 |
| 30240 | 504 | 3.200 | 2.311 | 2.306 | 2.100 | 2.531 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.223 | 0.911 | 2.261 |
| 0.1 | 0.290 | 1.448 | 2.311 |
| 0.2 | 0.365 | 2.063 | 2.359 |

Maxima include all follow-up times, even when observations were censored (mg N/L).

## Aquarium 3 · held out

Engine score 1.32146, M6 1.32199, persistence 1.38071, grid winner 1.43357.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 7 | 0.709 | -0.655 | -336.00 | 2/6 |
| M6 | 7 | 0.709 | -0.654 | -336.00 | 2/6 |
| Persistence | 7 | 0.626 | -0.609 | — | 0/6 |
| Grid winner | 7 | 0.721 | -0.681 | -336.00 | 2/6 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.170 | 0.170 | 0.170 | 0.170 | 0.170 |
| 11520 | 192 | 0.110 | 0.299 | 0.304 | 0.170 | 0.249 |
| 21600 | 360 | 0.830 | 0.185 | 0.191 | 0.170 | 0.123 |
| 31680 | 528 | 0.980 | 0.109 | 0.109 | 0.170 | 0.088 |
| 41760 | 696 | 0.870 | 0.095 | 0.095 | 0.170 | 0.077 |
| 51840 | 864 | 0.900 | 0.084 | 0.083 | 0.170 | 0.069 |
| 61920 | 1032 | 0.870 | 0.059 | 0.058 | 0.170 | 0.049 |
| 72000 | 1200 | 0.890 | 0.033 | 0.033 | 0.170 | 0.028 |
| 82080 | 1368 | n.d. | 0.029 | 0.029 | 0.170 | 0.024 |
| 92160 | 1536 | n.d. | 0.028 | 0.028 | 0.170 | 0.023 |
| 102240 | 1704 | n.d. | 0.027 | 0.027 | 0.170 | 0.022 |
| 112320 | 1872 | n.d. | 0.026 | 0.026 | 0.170 | 0.022 |
| 122400 | 2040 | n.d. | 0.026 | 0.026 | 0.170 | 0.022 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine 360, M6 360, Persistence —, Grid winner 360.

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.302 | -0.302 | — | 0/0 |
| M6 | 1 | 0.302 | -0.302 | — | 0/0 |
| Persistence | 1 | 0.390 | -0.390 | — | 0/0 |
| Grid winner | 1 | 0.357 | -0.357 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | n.d. | 0.000 | 0.000 | 0.000 | 0.000 |
| 11520 | 192 | n.d. | 0.179 | 0.175 | 0.000 | 0.215 |
| 21600 | 360 | n.d. | 0.806 | 0.804 | 0.000 | 0.805 |
| 31680 | 528 | n.d. | 1.616 | 1.626 | 0.000 | 1.416 |
| 41760 | 696 | n.d. | 2.551 | 2.575 | 0.000 | 1.810 |
| 51840 | 864 | n.d. | 3.312 | 3.359 | 0.000 | 0.973 |
| 61920 | 1032 | n.d. | 2.554 | 2.614 | 0.000 | 0.067 |
| 72000 | 1200 | 0.390 | 0.088 | 0.088 | 0.000 | 0.033 |
| 82080 | 1368 | n.d. | 0.070 | 0.070 | 0.000 | 0.029 |
| 92160 | 1536 | n.d. | 0.068 | 0.067 | 0.000 | 0.027 |
| 102240 | 1704 | n.d. | 0.066 | 0.065 | 0.000 | 0.026 |
| 112320 | 1872 | n.d. | 0.065 | 0.064 | 0.000 | 0.026 |
| 122400 | 2040 | n.d. | 0.065 | 0.064 | 0.000 | 0.026 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine 1200, M6 1200, Persistence —, Grid winner 1032.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 12 | 3.108 | +2.954 | +168.00 | 6/11 |
| M6 | 12 | 3.104 | +2.948 | +168.00 | 6/11 |
| Persistence | 12 | 3.650 | -3.567 | — | 0/11 |
| Grid winner | 12 | 3.561 | +3.469 | +168.00 | 7/11 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 1.500 | 1.500 | 1.500 | 1.500 | 1.500 |
| 11520 | 192 | 1.000 | 1.522 | 1.521 | 1.500 | 1.535 |
| 21600 | 360 | 2.200 | 1.583 | 1.581 | 1.500 | 1.645 |
| 31680 | 528 | 1.700 | 1.724 | 1.719 | 1.500 | 1.943 |
| 41760 | 696 | 2.400 | 2.095 | 2.084 | 1.500 | 2.850 |
| 51840 | 864 | 1.500 | 3.151 | 3.126 | 1.500 | 5.493 |
| 61920 | 1032 | 2.100 | 6.036 | 5.996 | 1.500 | 8.522 |
| 72000 | 1200 | 3.500 | 10.132 | 10.136 | 1.500 | 10.196 |
| 82080 | 1368 | 8.300 | 11.452 | 11.453 | 1.500 | 11.500 |
| 92160 | 1536 | 9.600 | 12.728 | 12.729 | 1.500 | 12.775 |
| 102240 | 1704 | 8.800 | 14.002 | 14.004 | 1.500 | 14.048 |
| 112320 | 1872 | 11.500 | 15.276 | 15.278 | 1.500 | 15.321 |
| 122400 | 2040 | 8.200 | 16.549 | 16.552 | 1.500 | 16.594 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.222 | 1.628 | 8.991 |
| 0.1 | 0.299 | 3.312 | 16.549 |
| 0.2 | 4.739 | 7.583 | 26.966 |

Maxima include all follow-up times, even when observations were censored (mg N/L).
