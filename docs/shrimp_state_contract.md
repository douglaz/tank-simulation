# Shrimp state contract

The simulator models *Neocaridina davidi* in juvenile, sub-adult and adult
cohorts. Each stage stores its count, condition, molt timer, maturation
progress and reserve. An egg cohort stores the number of females carrying
clutches at a given incubation progress. There is no separate egg biomass.

## Feeding and development

Stage counts and feeding weights determine each cohort's food demand.
Shrimp draw from available periphyton and fine detritus. Respiratory oxygen
limits assimilation, and the retained material enters that stage's reserve as
an explicit nitrogen, carbon and phosphorus vector. When juveniles or
sub-adults advance, the source reserve funds their body mass increase.
An advancing group takes its proportional share of the remaining reserve.
The model uses wet body masses of 0.0002 g for a hatchling, 0.08 g for a
sub-adult and 0.12 g for an adult.

## Molting and reproduction

Each stage resolves its own molt at a temperature-dependent interval. The
shipped juvenile, sub-adult and adult base intervals are 14, 21 and 28 days.
Minerals, stage condition, reserve, chemistry stability and
thermal stress affect the molt score. A failed molt injures the stage that
resolved it and holds a population-wide stress floor while failures remain
outstanding. A critical hardness deficit can force failure even at high
condition. The model uses water hardness and mineral concentrations as
signals and does not debit shell mineral mass.

Adult condition, food and the other applicable limiting factors govern
spawning readiness. Incubating clutches use a separate set of water and
temperature factors. The shipped profile uses a 21-day incubation duration
and 25 juveniles per funded clutch. The adult reserve pays the body N/C/P
cost when the eggs hatch. Failed or unfunded clutches add no egg material
to the tank.

See [mass flow](MASS_FLOW.md#9-mortality-hatch-and-stage-transitions) for the
ledger, [provenance](PROVENANCE_STATUS.md#shrimp-biology-shrimpneocaridina_daviditoml)
for parameter evidence, and the [API reference](API.md) for save compatibility.
The [original cohort design](history/shrimp_cohort_design.md) preserves the
earlier implementation proposal.
