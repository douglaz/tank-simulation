# Mass flow

The simulator balances elemental nitrogen, carbon and phosphorus across the
water, substrate, organisms and organic matter. Oxygen uses a separate gross
flux balance. The [unit contract](UNITS.md) defines the names and conversions.

## Inventory

| Store | Quantity |
|---|---|
| Water | TAN, nitrite, nitrate and DON as mg N; DOC and DIC as mg C; phosphate as mg P; dissolved oxygen as mg O₂ |
| Substrate | Layer nutrient stores in mg N and mg P, plus finite exchangeable NH₄⁺ (`exchangeable_ammonia_mg_n_total`) in mg N, and the [organic matter of a soil](#4d-the-breath-of-the-bed) |
| Organic particles and reserves | `OrganicMass { n_mg, c_mg, p_mg }` in coarse feed, fine detritus, each shrimp-stage reserve and microfauna reserve, the empty shells that shrimp shed, and the meal that shrimp and microfauna are digesting |
| Producers | Plant guilds, suspended algae and attached periphyton use tissue composition per biomass gram |
| Microbes | Decomposer, AOB, NOB and comammox biomass and the [film on the water](#4c-the-film-on-the-water) use guild composition per modeled biomass gram. Habitat subdivisions contribute through their aggregate biomass. |
| Shrimp | Stage count × wet mass at the start of the stage × body composition. What each has grown since is part of the reserve |
| Exported N₂ | Cumulative denitrification export in mg N, included once in the nitrogen ledger |

The public particulate, detrital and reserve gram values report
`(n_mg + c_mg) / 1000`. They represent the established organic routing
basis. The dissolved-feed residue gram counter mirrors part of DOC and DON
traffic and is excluded from all inventory totals. The carbonate species
and bicarbonate cache describe DIC and alkalinity and carry no independent
carbon inventory.

| Tissue or input | mg N/g | mg C/g | mg P/g | Basis |
|---|---:|---:|---:|---|
| Default feed | 137.93 | 862.07 | 13.8 | Modeled feed gram on the N+C routing scale |
| Macrophytes | 10–28 | 432.18 | 0.8–4 | Dry plant gram, 18 mol C/mol N when full. [Each guild holds its own](#7-plant-uptake-gas-exchange-and-oxygen) |
| Algae and periphyton | 35 | 218.75 | 5 | Modeled algae biomass gram |
| Microbes | 27.59 | 172.41 | 7.4 | Modeled biomass gram, legacy N/C composition |
| Default shrimp body | 27.59 | 172.41 | 2 | Wet shrimp gram |

See [parameter provenance](PROVENANCE_STATUS.md) for composition anchors
and uncertainty.

## 1. Feed enters the particulate pool

`Feed { grams }` puts the specified N, C and P into coarse organics.
The feed N:C mass ratio splits the modeled routing mass into N and C, and
`feed_phosphorus_mg_per_g` sets the independent P input. Admission projects
the particulate vector in queue order, applying each siphon fraction before
it checks the next feed against the pool limit.

## 2. Leaching transfers particles

Leaching transfers one fraction of coarse feed into fine detritus, using
the same fraction for each element. Substrate trapping reduces that fraction
by `1 − 0.5 × trapping_index`.

## 3. Dissolution releases dissolved nutrients

Crumbs of given food dissolve faster than dead shrimp, and those faster than litter and feces ([M50](REALISM_M50.md)).
Each dissolved fraction carries its actual N, C and P. Nitrogen enters DON,
carbon enters DOC, and phosphorus mineralizes directly to phosphate.
Dissolved organic phosphorus has no separate intermediate pool.

## 4. Decomposers process DOC and DON

DOC and proportional DON support growth to the extent N, C and phosphate
are available and habitat pools can receive the growth. The remaining N
becomes TAN and the remaining C becomes DIC. Decay returns DOC, DON and
phosphate directly to the water. Microfauna raise the decomposer rate via
their population index.

## 4b. Reversible substrate CEC ammonium exchange and aquasoil leaching

Before each hourly nitrogen substep, reactive substrates (`ActivePlanted` and
`CoarsePorous`) exchange NH₄⁺ reversibly between `exchangeable_ammonia_mg_n_total`
and `water.ammonia_total_mg_n_total` toward a linear sorption equilibrium
capped by finite site capacity (inert sand and gravel do not adsorb NH₄⁺).
Desorption of `ΔN` mg N adds `+ΔN / 14.007` meq alkalinity and adsorption
removes `ΔN / 14.007` meq alkalinity (proton exchange, capped by available
alkalinity), conserving both total tank nitrogen and the closed-system
alkalinity-inorganic-nitrogen charge balance. Fresh `active_planted` presets
start with a finite `30 mg N` exchangeable charge that leaches and tapers to
zero as it depletes.

### Active-soil exchange acidity

Available acid-form sites take up dissolved Ca²⁺, Mg²⁺, Na⁺ and K⁺.
Each equivalent retained reduces water alkalinity and the remaining soil
acidity by one equivalent, leaving DIC unchanged at exchange. Substrate
ion inventories persist and partial water changes exchange only dissolved
ions. Carbonate re-equilibrates before nitrification. See [M18](REALISM_M18.md)
for the capacity and sensitivity.

## 4c. The film on the water

After the nitrogen steps of the hour, a [film under a calm surface](REALISM_M30.md) is a stock of decomposers of its own,
`surface_film_biomass_g`, outside the habitats. Some of the decomposers settle in it with their mass. It takes up the DOC
that reaches the surface and proportional DON through the function of section 4, so growth, TAN with its alkalinity, DIC and oxygen are
booked alike. Decay returns DOC, DON and phosphate. What moving water tears off goes to fine detritus with its N, C and P, and so does what shrimp
eat of it through their feces.

## 4d. The breath of the bed

A planted soil holds `organic_matter`, and each hour a [share of it rots](REALISM_M49.md). Its carbon becomes DIC in the water and takes O₂ from it, 2.96 mg for
1 mg of carbon. Its nitrogen joins the exchangeable ammonium of its layer, from where section 4b brings it to the water with its alkalinity. Its
phosphorus joins the store of the layer that roots draw on. Denitrification takes its carbon from the DOC of the water, so no carbon is counted twice.

## 5. Nitrifiers oxidize nitrogen and build biomass

AOB oxidize TAN to nitrite, NOB oxidize nitrite to nitrate, and comammox
oxidize TAN directly to nitrate. These legs cost approximately 3.43,
1.14 and 4.57 mg O₂ per mg N, respectively. TAN oxidation consumes
alkalinity. Nitrifier growth assimilates N from the guild's own substrate
(TAN or nitrite), alongside DIC and phosphate. Decay returns DOC, DON and
phosphate. Ammonification of DON adds one alkalinity equivalent per mole of
net TAN released. Oxidation to nitrate consumes two equivalents per mole of
TAN-N. Assimilation consumes one equivalent per mole of ammonium-N or
returns one per mole of nitrite- or nitrate-N. Plants and algae account for
net water-column uptake after refunds, returning unused substrate nitrogen
to its layer. TAN oxidation and associated nitrifier growth share the buffer
available for both charges. Producer ammonium uptake also stops when the
available charge is spent. The maturity display follows the proportion of
occupied nitrifier capacity. Oxidation uses guild biomass directly.
New decomposers settle on every surface by its area, flow and oxygen, wherever
they grew, so clean glass films over ([biofilm](REALISM_M24.md#biofilm)).
Denitrification consumes nitrate and DOC, produces DIC and
alkalinity, and records exported N₂.

## 6. Consumers partition ingested food

Shrimp and microfauna ingest periphyton and fine detritus, and shrimp empty shells, once a day, at
midnight, and shrimp also the film on the water. Shrimp also eat the food you give [within the hour](REALISM_M27.md#who-eats), up to a day's appetite [in any 24 hours](REALISM_M37.md).
Feces carry the unassimilated fraction of N/C/P back to
fine detritus at once. The rest of the meal of midnight waits in a pool of its own, `digesting`, that is
empty by the next midnight: each hour digests what is left over the hours left, 1/24 and then
1/23 of the meal, so the clock alone says what is due. The rest of the food you give waits in
`animal.digesting_given`, of which each hour digests [a fifth](REALISM_M36.md#the-time) at any time of day,
and all once no more than 0.001 mg of carbon is left. That
shrimp breathe as much by day as by night is a choice. Shrimp graze each
surface by how thick its algae lie and leave what lies too close to it
([grazing](REALISM_M24.md#grazing)). The default
potential assimilation is 50% of intake. Shrimp assimilate less of crumbs that are worth less than given food. In microfauna and in fully fed adult shrimp the assimilated fraction has
70% respiration, 10% excretion, and 20% retention. Shrimp retain nothing of a food that only keeps their weight, and the young
retain up to 75% of [what they eat to grow](REALISM_M27.md#food-by-the-body-they-have). What they do not retain or excrete is respired. Of a food with less N or P for its carbon than their body, they excrete less of it and [retain up to 76% of it](REALISM_M50.md#the-rules). In each hour the oxygen
budget sets the attainable fraction by comparing available O₂ with that
hour's respiration demand. What an hour cannot support for want of oxygen
goes to fine detritus.

Shrimp that die or are taken out carry their share of the meal, and of what they ate in the last 24 hours, with them, by
the appetite of their stage: to fine detritus with the dead,
out of the tank with the removed. Shrimp that are added bring no meal;
until they eat they share in the pool, which is one for the colony. A meal without shrimp goes to fine detritus.

Respired carbon becomes DIC and debits O₂. Excreted carbon becomes DOC.
Nitrogen in both streams becomes TAN with the corresponding alkalinity
return. Retained N/C/P funds consumer reserves. The remainder of assimilated
P becomes phosphate. Microfauna population increases also scale with
respiratory support. The feeding budget exposes demand, actual oxygen
debit and attainable fraction.

## 7. Plant uptake, gas exchange and oxygen

Plant growth draws N and P from water or substrate and takes C from DIC.
Guilds differentiate inorganic carbon access (`[CO₂(aq)] + eff_guild × taper(pH) × [HCO₃⁻]`):
`FastStem` utilizes bicarbonate much more efficiently than `RootFeedingRosette`,
with both tapering smoothly to zero between pH 8.30 and 8.75. Uptake debits tracked
DIC while conserving alkalinity (`ΔAlk = 0`). Plants and algae [share the carbon of the
hour](REALISM_M28.md#the-hour) while it runs down, together with respiration and the air,
and stop where their uptake brings the water to
[pH 8.75](carbonate_state_contract.md#where-uptake-ends).
Each guild keeps the N and P of a gram of its tissue, `tissue_mg_per_g`, between a [least and the full
28 and 4 mg](REALISM_M33.md#the-term). It takes what leaves and roots find until the tissue is full, and grows
at `(1 − least/held) / (1 − least/full)` of the scarcer element. What the end of carbon uptake leaves no room for returns
to the water or the substrate layer it came from. Rosette root and leaf withdrawals use their
availability-weighted shares separately for N and P. Daily tissue turnover
carries the plant's own composition to detritus, as cuttings do. Realized growth and turnover
also drive the [plant health index](REALISM_M16.md).

Hourly light and basal respiration use the live DIC rates of 0.075 and
0.01875 mg C per relevant biomass gram per hour, respectively, before light
scaling and pool bounds. These terms are explicit open carbon fluxes.
Henry-law CO₂ exchange with [the air of a room](REALISM_M28.md#the-air-of-a-room), at 675 ppm, also adjusts tracked DIC. The separate O₂ system
records photosynthesis, gas exchange and background demand. Decomposer
activity is oxygen-modulated, with background demand as its lumped O₂ cost.

## 8. Algal production and turnover

Algae draw water-column N and P and DIC. Carbon is shared with the plants as it runs down; nitrogen
and phosphorus are drawn after them. Suspended algae get molecular CO₂(aq) only, attached algae also
HCO₃⁻, with the taper by pH that plants have. Both slow down as carbon runs short, to half their rate at
[0.06](REALISM_M28.md#drifting-algae) and [0.2 mg C/L](REALISM_M24.md#carbon). The two share one composition.
Grazing routes consumed periphyton through
consumer partitions. Other biomass loss enters fine detritus.

## 9. Mortality, hatch and stage transitions

A molt moves what builds 3% of the body from the reserve to `shells`, a pool of its own that every budget counts. At midnight a tenth of what is
left of each goes to fine detritus, and the rest of it at 5%. Shrimp eat of shells as of fine detritus, up to a fifth a day. The shells of those that die of a molt go there with the body.

Shrimp mortality returns body N/C/P plus what the dead had in
store and their share of the meal to fine detritus. Stage promotions debit the N/C/P mass increment
from the source reserve and carry what the brood stored beyond it
to the destination stage. Hatch recruits one clutch, [by the size of the female](REALISM_M29.md#eggs), per successful,
funded outcome and debits the corresponding juvenile tissue mass. Eggs stay in the
adult reserve until then. Those that are dropped or fail, and those of females that die, go from it to fine detritus. Microfauna reserve has no independent decay or maintenance debit.

Hatches in salt-dependent species first route adult reserves to larval
tissue. Freshwater larval deaths route that tissue into fine detritus two
days later. The hatchling inventory counts the occupied larval cohorts.

## Husbandry actions

| Action | Material routing |
|---|---|
| `Feed { grams }` | Import the feed N/C/P composition into coarse particulates. |
| `TrimPlantsAndLeaveCuttings { fraction }` | Move the removed plant tissue to fine detritus. |
| `TrimPlantsAndRemove { fraction }` | Export the removed plant tissue. |
| `SiphonDetritus { fraction }` | Export the selected fraction of coarse particulates, fine detritus and empty shells. |
| `CleanFilter { intensity }` | With an enabled filter and nonzero intensity, improve cleanliness, reduce microbial biomass and return the removed N/C/P to DOC, DON and phosphate. |
| `ChangeFilterFlow { turnovers_per_hour }` | Move no mass. The flow of a running filter sets how fast the surface moves, how much oxygen crosses it and how well surfaces are reached. |
| `CleanGlass { pane, fraction, part }` | Move the fraction of algae and decomposers on the front, back, left or right pane, or on all four, or on a part of them, to fine detritus with their N/C/P. Hardscape keeps its growth, and 0.01 g/m² of decomposers stay on the glass. |
| `WaterChangePercent { percent, source_profile_id }` | Export the removed volume's proportion of dissolved pools and suspended algae; import dissolved material from the selected source profile. The same proportion of the film on the water goes to fine detritus. |
| `AddShrimp { count }` | Import adult body composition at the adult wet mass, of which what lies beyond the mass at maturity goes to the reserve. Any reserve displaced from an empty stage becomes fine detritus. |
| `RemoveShrimp { count }` | Export adult bodies, the eggs that they carry, what they have grown since maturity and their share of the meal. |

The dissolved residue gram counter tracks detrital DOC/DON traffic.
A water change scales it with the dissolved pools and only DOC/DON enter
the carbon and nitrogen export.

## Verification

Each guarded tick checks N/C/P inventory differences against known boundary
flows. Oxygen reconciles its gross sources and sinks with the dissolved
change. Each element has a tolerance of `max(1e-6 mg, 16 × f64::EPSILON × M)`,
where M is the larger of its starting and ending inventories in mg. This
allows for rounding in large pool sums while keeping the 1e-6 mg floor
for ordinary tanks. The signed O₂ floor and carbonate boundary
residuals are diagnostics. The nitrogen inventory includes recorded N₂
export, and the carbon guard subtracts the explicit hourly carbon boundary.
Route tests verify the source debits and destination credits for internal
recycling, imports, exports, clutch funding and stage transitions. Debug builds
and `TANK_BUDGET_GUARD=1` enable the per-tick conservation check. Ledger
retention is opt-in through `Engine::enable_budget_tracking`, which the
calibration harness calls for its scenarios.

## Within-hour integration

The cascade in sections 2–5 runs in four quarter-hour steps. A particle
fraction f transfers `1 − (1 − f)^(1/4)` per step. Apply trapping before
this conversion. Each step spends the remaining oxygen and alkalinity
budget and credits its own production. Hourly traces sum these transfers.
The O₂ exchange in section 7 closes `1 − exp(−k × 1 h)` of the saturation
gap after nitrification. See [timestep comparisons](REALISM_M5.md).
