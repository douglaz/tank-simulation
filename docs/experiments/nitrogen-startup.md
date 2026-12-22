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
| 250 | 0.5 | 0.62078 | 0.24472 | 0.43275 |
| 250 | 0.35 | 0.61705 | 0.23682 | 0.42694 |
| 250 | 0.2 | 0.60962 | 0.23956 | 0.42459 |
| 200 | 0.5 | 0.71808 | 0.33967 | 0.52888 |
| 200 | 0.35 | 0.71499 | 0.34590 | 0.53045 |
| 200 | 0.2 | 0.70884 | 0.35944 | 0.53414 |
| 300 | 0.5 | 0.51641 | 0.22193 | 0.36917 |
| 300 | 0.35 | 0.51214 | 0.21317 | 0.36266 |
| 300 | 0.2 | 0.50368 | 0.19464 | 0.34916 |

Grid winner on aquariums 1 and 2 only, 300 mg N/g/h and 0.2 mg N/L.

## Aquarium 1 · calibration

Engine score 0.62078, M6 0.62078, persistence 0.66783, grid winner 0.50368.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.234 | +0.234 | — | 0/0 |
| M6 | 1 | 0.234 | +0.234 | — | 0/0 |
| Persistence | 1 | 0.160 | +0.160 | — | 0/0 |
| Grid winner | 1 | 0.156 | +0.156 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.220 | 0.220 | 0.220 | 0.220 | 0.220 |
| 12960 | 216 | 0.060 | 0.294 | 0.294 | 0.220 | 0.216 |
| 23040 | 384 | n.d. | 0.131 | 0.131 | 0.220 | 0.098 |
| 36000 | 600 | n.d. | 0.096 | 0.096 | 0.220 | 0.078 |

First sampled fall below 0.2 mg N/L (elapsed h), observed 216, Engine 384, M6 384, Persistence —, Grid winner 384.

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 2 | 0.349 | +0.242 | +0.00 | 1/1 |
| M6 | 2 | 0.349 | +0.242 | +0.00 | 1/1 |
| Persistence | 2 | 0.465 | -0.465 | — | 0/1 |
| Grid winner | 2 | 0.287 | +0.235 | +0.00 | 1/1 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | n.d. | 0.000 | 0.000 | 0.000 | 0.000 |
| 12960 | 216 | 0.430 | 0.323 | 0.323 | 0.000 | 0.377 |
| 23040 | 384 | 0.499 | 1.090 | 1.090 | 0.000 | 1.021 |
| 36000 | 600 | n.d. | 2.259 | 2.259 | 0.000 | 1.705 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine —, M6 —, Persistence —, Grid winner —.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 3 | 0.377 | +0.377 | +0.00 | 1/2 |
| M6 | 3 | 0.377 | +0.377 | +0.00 | 1/2 |
| Persistence | 3 | 0.433 | +0.167 | — | 0/2 |
| Grid winner | 3 | 0.608 | +0.608 | +0.00 | 2/2 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 2.700 | 2.700 | 2.700 | 2.700 | 2.700 |
| 12960 | 216 | 1.800 | 2.735 | 2.735 | 2.700 | 2.758 |
| 23040 | 384 | 2.800 | 2.823 | 2.823 | 2.700 | 2.924 |
| 36000 | 600 | 3.000 | 3.174 | 3.174 | 2.700 | 3.743 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.224 | 1.258 | 3.010 |
| 0.1 | 0.294 | 2.259 | 3.174 |
| 0.2 | 0.358 | 3.566 | 3.329 |

Maxima include all follow-up times, even when observations were censored (mg N/L).

## Aquarium 2 · calibration

Engine score 0.24472, M6 0.24472, persistence 0.56850, grid winner 0.19464.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.074 | +0.074 | — | 0/0 |
| M6 | 1 | 0.074 | +0.074 | — | 0/0 |
| Persistence | 1 | 0.030 | -0.030 | — | 0/0 |
| Grid winner | 1 | 0.036 | +0.036 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.190 | 0.190 | 0.190 | 0.190 | 0.190 |
| 10080 | 168 | 0.220 | 0.294 | 0.294 | 0.190 | 0.256 |
| 20160 | 336 | n.d. | 0.228 | 0.228 | 0.190 | 0.146 |
| 30240 | 504 | n.d. | 0.114 | 0.114 | 0.190 | 0.091 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine 504, M6 504, Persistence —, Grid winner 336.

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 2 | 0.079 | -0.052 | +0.00 | 1/1 |
| M6 | 2 | 0.079 | -0.052 | +0.00 | 1/1 |
| Persistence | 2 | 0.439 | -0.439 | — | 0/1 |
| Grid winner | 2 | 0.076 | -0.032 | +0.00 | 1/1 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.070 | 0.070 | 0.070 | 0.070 | 0.070 |
| 10080 | 168 | 0.330 | 0.199 | 0.199 | 0.070 | 0.222 |
| 20160 | 336 | 0.687 | 0.714 | 0.714 | 0.070 | 0.731 |
| 30240 | 504 | n.d. | 1.457 | 1.457 | 0.070 | 1.267 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine —, M6 —, Persistence —, Grid winner —.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 3 | 0.913 | -0.498 | +168.00 | 0/2 |
| M6 | 3 | 0.913 | -0.498 | +168.00 | 0/2 |
| Persistence | 3 | 1.000 | -0.600 | — | 0/2 |
| Grid winner | 3 | 0.826 | -0.401 | +168.00 | 1/2 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 2.100 | 2.100 | 2.100 | 2.100 | 2.100 |
| 10080 | 168 | 1.500 | 2.122 | 2.122 | 2.100 | 2.137 |
| 20160 | 336 | 3.400 | 2.178 | 2.178 | 2.100 | 2.242 |
| 30240 | 504 | 3.200 | 2.306 | 2.306 | 2.100 | 2.518 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.227 | 0.916 | 2.255 |
| 0.1 | 0.294 | 1.457 | 2.306 |
| 0.2 | 0.369 | 2.074 | 2.355 |

Maxima include all follow-up times, even when observations were censored (mg N/L).

## Aquarium 3 · held out

Engine score 1.32199, M6 1.32199, persistence 1.38071, grid winner 1.43392.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 7 | 0.709 | -0.654 | -336.00 | 2/6 |
| M6 | 7 | 0.709 | -0.654 | -336.00 | 2/6 |
| Persistence | 7 | 0.626 | -0.609 | — | 0/6 |
| Grid winner | 7 | 0.721 | -0.680 | -336.00 | 2/6 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.170 | 0.170 | 0.170 | 0.170 | 0.170 |
| 11520 | 192 | 0.110 | 0.304 | 0.304 | 0.170 | 0.255 |
| 21600 | 360 | 0.830 | 0.191 | 0.191 | 0.170 | 0.126 |
| 31680 | 528 | 0.980 | 0.109 | 0.109 | 0.170 | 0.088 |
| 41760 | 696 | 0.870 | 0.095 | 0.095 | 0.170 | 0.077 |
| 51840 | 864 | 0.900 | 0.083 | 0.083 | 0.170 | 0.068 |
| 61920 | 1032 | 0.870 | 0.058 | 0.058 | 0.170 | 0.048 |
| 72000 | 1200 | 0.890 | 0.033 | 0.033 | 0.170 | 0.027 |
| 82080 | 1368 | n.d. | 0.029 | 0.029 | 0.170 | 0.024 |
| 92160 | 1536 | n.d. | 0.028 | 0.028 | 0.170 | 0.023 |
| 102240 | 1704 | n.d. | 0.027 | 0.027 | 0.170 | 0.022 |
| 112320 | 1872 | n.d. | 0.026 | 0.026 | 0.170 | 0.022 |
| 122400 | 2040 | n.d. | 0.026 | 0.026 | 0.170 | 0.021 |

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
| 11520 | 192 | n.d. | 0.175 | 0.175 | 0.000 | 0.211 |
| 21600 | 360 | n.d. | 0.804 | 0.804 | 0.000 | 0.809 |
| 31680 | 528 | n.d. | 1.626 | 1.626 | 0.000 | 1.433 |
| 41760 | 696 | n.d. | 2.575 | 2.575 | 0.000 | 1.856 |
| 51840 | 864 | n.d. | 3.359 | 3.359 | 0.000 | 1.062 |
| 61920 | 1032 | n.d. | 2.614 | 2.614 | 0.000 | 0.065 |
| 72000 | 1200 | 0.390 | 0.088 | 0.088 | 0.000 | 0.033 |
| 82080 | 1368 | n.d. | 0.070 | 0.070 | 0.000 | 0.028 |
| 92160 | 1536 | n.d. | 0.067 | 0.067 | 0.000 | 0.027 |
| 102240 | 1704 | n.d. | 0.065 | 0.065 | 0.000 | 0.026 |
| 112320 | 1872 | n.d. | 0.064 | 0.064 | 0.000 | 0.026 |
| 122400 | 2040 | n.d. | 0.064 | 0.064 | 0.000 | 0.025 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine 1200, M6 1200, Persistence —, Grid winner 1032.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 12 | 3.104 | +2.948 | +168.00 | 6/11 |
| M6 | 12 | 3.104 | +2.948 | +168.00 | 6/11 |
| Persistence | 12 | 3.650 | -3.567 | — | 0/11 |
| Grid winner | 12 | 3.555 | +3.461 | +168.00 | 7/11 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 1.500 | 1.500 | 1.500 | 1.500 | 1.500 |
| 11520 | 192 | 1.000 | 1.521 | 1.521 | 1.500 | 1.534 |
| 21600 | 360 | 2.200 | 1.581 | 1.581 | 1.500 | 1.641 |
| 31680 | 528 | 1.700 | 1.719 | 1.719 | 1.500 | 1.932 |
| 41760 | 696 | 2.400 | 2.084 | 2.084 | 1.500 | 2.817 |
| 51840 | 864 | 1.500 | 3.126 | 3.126 | 1.500 | 5.425 |
| 61920 | 1032 | 2.100 | 5.996 | 5.996 | 1.500 | 8.543 |
| 72000 | 1200 | 3.500 | 10.136 | 10.136 | 1.500 | 10.199 |
| 82080 | 1368 | 8.300 | 11.453 | 11.453 | 1.500 | 11.501 |
| 92160 | 1536 | 9.600 | 12.729 | 12.729 | 1.500 | 12.776 |
| 102240 | 1704 | 8.800 | 14.004 | 14.004 | 1.500 | 14.049 |
| 112320 | 1872 | 11.500 | 15.278 | 15.278 | 1.500 | 15.323 |
| 122400 | 2040 | 8.200 | 16.552 | 16.552 | 1.500 | 16.596 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.227 | 1.669 | 8.993 |
| 0.1 | 0.304 | 3.359 | 16.552 |
| 0.2 | 4.739 | 7.673 | 26.966 |

Maxima include all follow-up times, even when observations were censored (mg N/L).
