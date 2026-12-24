# Realism fixes after Caridina

M19 settles questions that [M18](REALISM_M18.md) left open.

## Midday pH

Medium Planted reaches pH 8.76 at midday on KH 4 water. **This is right for the
tank, so the model and the preset stay.** The page now says that plants raise
the pH and that no action is needed. It says so only when pH is the one reading
out of range, it is high, the tank has lit plants, and the model counts no water
stress. The reading keeps its range and its mark.

The tank holds 41 L under 1,800 cm² of open surface, with 10.8 g of plants, 10 h
of light, a filter, no air stone and no added CO₂. One day of its inorganic
carbon, on day 89:

| Flow | mg C per day |
|---|---:|
| Plant growth | −50.9 |
| Other photosynthesis | −7.3 |
| Plants and algae breathing | +6.2 |
| Bacteria and shrimp breathing | +0.7 |
| Gas exchange, net | −3.0 |
| Decay in water and soil, and the rest | +52.8 |

Growth takes 8–9 mg C an hour in the morning. By midday dissolved CO₂ is
0.06 mg C/L, about 5 µmol/L, a third of what water in balance with air holds.
Air then returns only 1.3 mg C an hour, at a gas transfer speed of 6.7 cm/h.

No plausible error in one flow removes the peak. Highest pH over 90 days with
one thing changed:

| Changed | Highest pH |
|---|---:|
| Nothing | 8.76 |
| Room air at 600 / 1,000 ppm CO₂ | 8.75 / 8.71 |
| Gas exchange × 2 / × 3 | 8.74 / 8.72 |
| Air pump on | 8.74 |
| Respiration × 5 | 8.74 |
| Light 0.70 → 0.40 | 8.74 |
| Half the plants | 8.75 |
| No bicarbonate use | 8.71 |
| 800 ppm and gas exchange × 2 | 8.64 |

Measurements agree with the size of the peak. Plants shut in a vessel stop at
2–10 µmol/L of CO₂ if they cannot use bicarbonate, with water at pH 8.6–9.8, and
go higher if they can. [Pedersen, Colmer and Sand-Jensen 2013][ph-drift]. No
source found gives a logged pH curve for an aquarium like this one.

## Unknown shrimp in a save

No part of the project accepts a species of one's own: the API, the terminal and
the page pick from one list, and a forked comparison copies a tank that is
already running. A save with a blank or unknown `shrimp_params.species_id` is
therefore refused with a message that names the field. Schema 19–21 saves
predate the choice of species and still load as Neocaridina. The save schema
stays at 22.

## Stems in very soft water

Setup shows one line when stems are chosen for a tank whose water starts below
KH 0.5: they shrink there and rosettes grow
([why](REALISM_M18.md#plants-and-ammonium-in-the-bee-tank)). No tank starts that way.

[ph-drift]: https://doi.org/10.3389/fpls.2013.00140
