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
| 250 | 0.5 | 0.61112 | 0.24178 | 0.42645 |
| 250 | 0.35 | 0.60726 | 0.23356 | 0.42041 |
| 250 | 0.2 | 0.59952 | 0.23184 | 0.41568 |
| 200 | 0.5 | 0.71095 | 0.33045 | 0.52070 |
| 200 | 0.35 | 0.70780 | 0.33691 | 0.52236 |
| 200 | 0.2 | 0.70139 | 0.35097 | 0.52618 |
| 300 | 0.5 | 0.50745 | 0.21620 | 0.36183 |
| 300 | 0.35 | 0.50302 | 0.20710 | 0.35506 |
| 300 | 0.2 | 0.49422 | 0.18778 | 0.34100 |

Grid winner on aquariums 1 and 2 only, 300 mg N/g/h and 0.2 mg N/L.

## Aquarium 1 · calibration

Engine score 0.61112, M6 0.62078, persistence 0.66783, grid winner 0.49422.

### TAN (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.228 | +0.228 | — | 0/0 |
| M6 | 1 | 0.234 | +0.234 | — | 0/0 |
| Persistence | 1 | 0.160 | +0.160 | — | 0/0 |
| Grid winner | 1 | 0.150 | +0.150 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0.220 | 0.220 | 0.220 | 0.220 | 0.220 |
| 12960 | 216 | 0.060 | 0.288 | 0.294 | 0.220 | 0.210 |
| 23040 | 384 | n.d. | 0.129 | 0.131 | 0.220 | 0.098 |
| 36000 | 600 | n.d. | 0.096 | 0.096 | 0.220 | 0.078 |

First sampled fall below 0.2 mg N/L (elapsed h), observed 216, Engine 384, M6 384, Persistence —, Grid winner 384.

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 2 | 0.345 | +0.244 | +0.00 | 1/1 |
| M6 | 2 | 0.349 | +0.242 | +0.00 | 1/1 |
| Persistence | 2 | 0.465 | -0.465 | — | 0/1 |
| Grid winner | 2 | 0.283 | +0.234 | +0.00 | 1/1 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | n.d. | 0.000 | 0.000 | 0.000 | 0.000 |
| 12960 | 216 | 0.430 | 0.329 | 0.323 | 0.000 | 0.382 |
| 23040 | 384 | 0.499 | 1.089 | 1.090 | 0.000 | 1.016 |
| 36000 | 600 | n.d. | 2.251 | 2.259 | 0.000 | 1.681 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine —, M6 —, Persistence —, Grid winner —.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 3 | 0.381 | +0.381 | +0.00 | 1/2 |
| M6 | 3 | 0.377 | +0.377 | +0.00 | 1/2 |
| Persistence | 3 | 0.433 | +0.167 | — | 0/2 |
| Grid winner | 3 | 0.619 | +0.619 | +0.00 | 2/2 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 2.700 | 2.700 | 2.700 | 2.700 | 2.700 |
| 12960 | 216 | 1.800 | 2.736 | 2.735 | 2.700 | 2.760 |
| 23040 | 384 | 2.800 | 2.826 | 2.823 | 2.700 | 2.929 |
| 36000 | 600 | 3.000 | 3.182 | 3.174 | 2.700 | 3.767 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.217 | 1.248 | 3.020 |
| 0.1 | 0.288 | 2.251 | 3.182 |
| 0.2 | 0.352 | 3.561 | 3.335 |

Maxima include all follow-up times, even when observations were censored (mg N/L).

## Aquarium 2 · calibration

Engine score 0.24178, M6 0.24472, persistence 0.56850, grid winner 0.18778.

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
| 20160 | 336 | 0.687 | 0.720 | 0.714 | 0.070 | 0.731 |
| 30240 | 504 | n.d. | 1.452 | 1.457 | 0.070 | 1.254 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine —, M6 —, Persistence —, Grid winner —.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 3 | 0.910 | -0.496 | +168.00 | 0/2 |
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
| 0.05 | 0.223 | 0.913 | 2.261 |
| 0.1 | 0.290 | 1.452 | 2.311 |
| 0.2 | 0.365 | 2.070 | 2.359 |

Maxima include all follow-up times, even when observations were censored (mg N/L).

## Aquarium 3 · held out

Engine score 1.32270, M6 1.32199, persistence 1.38071, grid winner 1.43418.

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
| 21600 | 360 | 0.830 | 0.186 | 0.191 | 0.170 | 0.123 |
| 31680 | 528 | 0.980 | 0.109 | 0.109 | 0.170 | 0.088 |
| 41760 | 696 | 0.870 | 0.095 | 0.095 | 0.170 | 0.078 |
| 51840 | 864 | 0.900 | 0.084 | 0.083 | 0.170 | 0.069 |
| 61920 | 1032 | 0.870 | 0.058 | 0.058 | 0.170 | 0.048 |
| 72000 | 1200 | 0.890 | 0.033 | 0.033 | 0.170 | 0.027 |
| 82080 | 1368 | n.d. | 0.029 | 0.029 | 0.170 | 0.024 |
| 92160 | 1536 | n.d. | 0.028 | 0.028 | 0.170 | 0.023 |
| 102240 | 1704 | n.d. | 0.027 | 0.027 | 0.170 | 0.022 |
| 112320 | 1872 | n.d. | 0.027 | 0.026 | 0.170 | 0.022 |
| 122400 | 2040 | n.d. | 0.026 | 0.026 | 0.170 | 0.022 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine 360, M6 360, Persistence —, Grid winner 360.

### Nitrite (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 1 | 0.303 | -0.303 | — | 0/0 |
| M6 | 1 | 0.302 | -0.302 | — | 0/0 |
| Persistence | 1 | 0.390 | -0.390 | — | 0/0 |
| Grid winner | 1 | 0.357 | -0.357 | — | 0/0 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | n.d. | 0.000 | 0.000 | 0.000 | 0.000 |
| 11520 | 192 | n.d. | 0.179 | 0.175 | 0.000 | 0.215 |
| 21600 | 360 | n.d. | 0.808 | 0.804 | 0.000 | 0.807 |
| 31680 | 528 | n.d. | 1.621 | 1.626 | 0.000 | 1.421 |
| 41760 | 696 | n.d. | 2.562 | 2.575 | 0.000 | 1.820 |
| 51840 | 864 | n.d. | 3.330 | 3.359 | 0.000 | 0.986 |
| 61920 | 1032 | n.d. | 2.561 | 2.614 | 0.000 | 0.066 |
| 72000 | 1200 | 0.390 | 0.087 | 0.088 | 0.000 | 0.033 |
| 82080 | 1368 | n.d. | 0.070 | 0.070 | 0.000 | 0.029 |
| 92160 | 1536 | n.d. | 0.068 | 0.067 | 0.000 | 0.027 |
| 102240 | 1704 | n.d. | 0.066 | 0.065 | 0.000 | 0.026 |
| 112320 | 1872 | n.d. | 0.065 | 0.064 | 0.000 | 0.026 |
| 122400 | 2040 | n.d. | 0.065 | 0.064 | 0.000 | 0.026 |

First sampled fall below 0.2 mg N/L (elapsed h), observed —, Engine 1200, M6 1200, Persistence —, Grid winner 1032.

### Nitrate (mg N/L)

| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |
|---|---:|---:|---:|---:|---:|
| Engine | 12 | 3.110 | +2.956 | +168.00 | 6/11 |
| M6 | 12 | 3.104 | +2.948 | +168.00 | 6/11 |
| Persistence | 12 | 3.650 | -3.567 | — | 0/11 |
| Grid winner | 12 | 3.564 | +3.472 | +168.00 | 7/11 |

| Elapsed minutes | Engine hour | Observed | Engine | M6 | Persistence | Grid winner |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 1.500 | 1.500 | 1.500 | 1.500 | 1.500 |
| 11520 | 192 | 1.000 | 1.522 | 1.521 | 1.500 | 1.535 |
| 21600 | 360 | 2.200 | 1.583 | 1.581 | 1.500 | 1.645 |
| 31680 | 528 | 1.700 | 1.724 | 1.719 | 1.500 | 1.944 |
| 41760 | 696 | 2.400 | 2.096 | 2.084 | 1.500 | 2.852 |
| 51840 | 864 | 1.500 | 3.155 | 3.126 | 1.500 | 5.502 |
| 61920 | 1032 | 2.100 | 6.048 | 5.996 | 1.500 | 8.542 |
| 72000 | 1200 | 3.500 | 10.136 | 10.136 | 1.500 | 10.199 |
| 82080 | 1368 | 8.300 | 11.452 | 11.453 | 1.500 | 11.501 |
| 92160 | 1536 | 9.600 | 12.729 | 12.729 | 1.500 | 12.776 |
| 102240 | 1704 | 8.800 | 14.003 | 14.004 | 1.500 | 14.049 |
| 112320 | 1872 | 11.500 | 15.277 | 15.278 | 1.500 | 15.322 |
| 122400 | 2040 | 8.200 | 16.551 | 16.552 | 1.500 | 16.596 |

### Feed uncertainty at M6 rates

| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |
|---:|---:|---:|---:|
| 0.05 | 0.222 | 1.633 | 8.993 |
| 0.1 | 0.299 | 3.330 | 16.551 |
| 0.2 | 4.739 | 7.667 | 26.966 |

Maxima include all follow-up times, even when observations were censored (mg N/L).
