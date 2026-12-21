# Routing conventions

The [mass-flow map](MASS_FLOW.md) gives the full inventory and route
stoichiometry. Every removal from tracked material debits the source and
credits an explicit destination or export. This applies independently to
N, C and P. Dissolved O₂ is accounted as actual sources and sinks.

## Organic transfers

Coarse food, fine detritus, shrimp reserves and microfauna reserves carry
explicit mg N/C/P. Mixed pools add element vectors. A fractional removal
takes the same fraction of each element. The gram accessors expose the
established N+C routing scale. They do not drive chemical composition after
material has entered the organic inventory.

- Feed leaches to detritus. Detritus releases DOC, DON and phosphate.
- Unassimilated ingestion returns as fine detritus, including the share
  that cannot be assimilated with the available respiration oxygen.
- Consumer assimilation funds reserve and supplies TAN, DOC, DIC and
  phosphate through excretion, respiration and mineralization.
- Producer turnover and shrimp bodies and reserves enter fine detritus.
- Microbial decay goes directly to DOC, DON and phosphate.
- Egg counts describe cohorts. Juvenile biomass is funded from adult
  reserve at hatch, so failed eggs have no separate mass to return.

See the [shrimp state contract](shrimp_state_contract.md) for stage transfers
and adult reserve funding.

## Husbandry actions

| Action | Material routing |
|---|---|
| `Feed { grams }` | Import the feed N/C/P composition into coarse particulates. |
| `TrimPlantsAndLeaveCuttings { fraction }` | Move the removed plant tissue to fine detritus. |
| `TrimPlantsAndRemove { fraction }` | Export the removed plant tissue. |
| `SiphonDetritus { fraction }` | Export the selected fraction of coarse particulates and fine detritus. |
| `CleanFilter { intensity }` | Improve cleanliness, reduce microbial biomass and recycle the removed N/C/P in tank water. |
| `WaterChangePercent { percent, source_profile_id }` | Export the removed volume's proportion of dissolved pools and suspended algae; import dissolved material from the selected source profile. |
| `AddShrimp { count }` | Import adult body composition at the adult wet mass. Any reserve displaced from an empty stage becomes fine detritus. |
| `RemoveShrimp { count }` | Export adult bodies and their proportional reserve. |

The dissolved residue gram counter tracks detrital DOC/DON traffic.
A water change scales it with the dissolved pools and only DOC/DON enter
the carbon and nitrogen export.

## Verification

The route tests check source decrements and destination increments in
elemental units, including closed internal recycling, open imports and
exports, whole-clutch funding, and stage transitions. The eight default
validation scenarios also exercise the budget guard over longer tank runs.
