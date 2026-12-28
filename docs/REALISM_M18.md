# Caridina biology and active soil

Select one species when setting up a tank. The save carries its profile,
including the body mass used for stocking, maturation, hatching and detritus.
The Bee Tank starts at 22 °C with rosettes and low-KH remineralized RO water
that is already in balance with its active soil. The Sulawesi Tank starts at 28 °C with stone
habitat and sparse stem plants, on planted soil without acidity since [M32](REALISM_M32.md)
and on inert gravel before. Each starts with ten adults and an
established nitrifier inoculum. See the [API](API.md#shrimp-setup) and
[shrimp state contract](shrimp_state_contract.md).

## Profiles and evidence

The care bands are representative working ranges. Habitat measurements,
keeper reports and preset values describe different conditions. For instance,
the type stream of *C. logemanni* was measured at pH 6.0 and 19.8 °C, while
the aquarium band includes a warmer period for breeding. Lake Matano has
a reported pH of 7.4, while the aquarium profile uses a more alkaline band
consistent with Sulawesi remineralization practice. [Bee shrimp description][bee-paper],
[bee and tiger care][bee-care], [Lake Matano field summary][matano],
[Sulawesi remineralizer][sulawesi-salt].

| Engine profile | Temperature °C | GH / KH, °dH | pH | Hatch, g wet | Days / clutch | Evidence |
|---|---:|---:|---:|---:|---:|---|
| Bee | 20–24 | 4–6 / 0–2 | 5.5–6.8 | .00018 | 28 / 24 | Care band and incubation informed by husbandry. Fixed clutch and wet masses are heuristic. [Bee care][bee-care], [breeder clutches][boa] |
| Tiger | 19–24 | 4–9 / 0–4 | 5.8–7.3 | .00018 | 28 / 24 | KH tolerance follows tiger husbandry. The other ranges and incubation use bee and tiger care. Mass and clutch are heuristic. [Bee and tiger care][bee-care] |
| Stream | 18–25 | 3–8 / 0–3 | 5.5–7.5 | .00016 | 32 / 24 | Working band and reproduction within *C. trifasciata* keeper ranges. Mass is heuristic. [Three-striped shrimp care][three] |
| Lake | 27–30 | 5–8 / 3–6 | 7.6–8.5 | .00022 | 26 / 12 | Field temperature anchors the band. GH and KH follow keeper water. The clutch lies within the [8 to 14 eggs](REALISM_M26.md#cardinals-and-bee-shrimp) counted on seven females. Wet masses and timing are heuristic. [Sulawesi revision][lake-paper], [Sulawesi remineralizer][sulawesi-salt] |
| Amano | 20–29 | 3–15 / 0–11 | 6–9 | .000008 | 34 / 2,400 | Lab results establish salt-dependent larvae and large clutches. Fixed clutch and timing are representative heuristics. The wide adult water band expresses tolerance. Baseline mortality uses a heuristic 0.4 multiplier for longer lifespan. [Breeding experiment][ohara], [Amano care][amano], [Lifespan guidance][lifespan] |
| Red Nose | 23–28 | 4–14 / 0–8 | 6.5–8.5 | .000012 | 28 / 350 | Laboratory larviculture anchors salt dependence. Adult band, wet masses, clutch and timing are heuristic. The upper pH is from a guide. [Red Nose larviculture][red-nose], [guide][red-nose-guide] |
| Green | 21–27 | 4–10 / 0–5 | 6–8.3 | .00012 | 24 / 24 | Aquarium reports support freshwater recruitment for the traded green form. Guides give pH up to 7.8 for Babaulti and 8.5 for Malawa. Aerated water at KH 4 settles near 8.3, so the limit is set there. Numeric ranges and timings are provisional. [Green Babaulti care][green], [Babaulti][babaulti-care] and [Malawa][malawa-care] guides, [dwarf blue larviculture][blue] |
| Ninja | 22–28 | 4–14 / 0–9 | 6.5–8.3 | .000010 | 27 / 250 | Lab results for identified *C. serratirostris* inform the trade identification. Numeric settings are heuristic. [Ninja larval study][ninja] |
| Leopard | 17–25 | 5.5–15 / 3–8 | 6.5–8.4 | .00016 | 32 / 24 | Seller range for *C. rubropunctata*. Sellers give pH up to 7.5, but aerated water at their KH settles near 8 to 8.5, so the limit is raised to agree with it. Reproduction borrows Stream. [Seller guide][leopard] |
| Mandarin | 22–28 | 3–20 / 3–20 | 6.5–8.5 | .000010 | 27 / 350 | Seller range. Larvae need salt. Clutch and timing are heuristic. [Seller guide][mandarin] |
| Typus | 22–28 | 4–14 / 0–8 | 6–8.5 | .000008 | 25 / 1,300 | Lab results anchor amphidromy and the scale of reproduction. Masses, care band and fixed reproductive inputs are heuristic. [Breeding experiment][ohara] |

Molt and maturation times are heuristic across the catalog. The preset file
records the three molt intervals and the two maturation durations.

### One species list and one mass rule

The engine and the [drawings](SPECIES.md) name the same animals, and a test
fails when either list gains or loses one. An adult's wet mass follows from the
length that is drawn, the mean of the female and male ranges:

```text
adult wet mass = 0.12 g × (length / 2.725 cm)³
```

Neocaridina anchors the rule with its 0.12 g at 2.725 cm. Sub-adults weigh two
thirds of an adult. Hatchlings keep the mass of their profile, which follows egg
size. No mass here is a measurement. Crowding uses total wet mass in adult Neocaridina equivalents, for Neocaridina
itself since [M27](REALISM_M27.md).

*C. breviata* and *C.* cf. *simoni* are left out: the bumblebee of the trade is
drawn as *C. venusta*, and no source gave the Sri Lanka form distinct marks.

| Species | Profile | Length, cm | Adult, g wet | Evidence and any override |
|---|---|---:|---:|---|
| Bee shrimp, *C. logemanni* | Bee | 2.33 | 0.075 | Measured type locality and egg size anchor the profile. [Description][bee-paper] |
| Tiger shrimp, *C. mariae* | Tiger | 2.52 | 0.095 | Identified tiger shrimp and higher tolerable KH. [Description][bee-paper], [care][bee-care] |
| Conghuensis, *C. conghuensis* | Bee | 1.59 | 0.024 | Borrows Bee. The description records few, large eggs. [Description][bee-paper] |
| Trifasciata, *C. trifasciata* | Stream | 1.73 | 0.030 | Banded and Blue Moon names share the same profile. [Trade care][three] |
| Bumblebee, *C. venusta* | Bee | 1.93 | 0.042 | Borrows Bee. Bumblebee trade labels overlap with other species. [Trade listing][bumble] |
| Dalmatian, *C. serrata* | Stream | 2.17 | 0.061 | Borrows Stream. [Description and trade context][serrata] |
| Cantonensis, *C. cantonensis* | Stream | 2.33 | 0.075 | Borrows Stream. Historical bee, tiger and tangerine labels overlap with related species. [Description][bee-paper], [trade care][three] |
| Raccoon Tiger, *C. sp. Raccoon Tiger* | Stream | 2.23 | 0.065 | Undescribed trade form with recognisable dark bands. Borrows Stream. [Trade care][raccoon] |
| Vietnam Leopard, *C. rubropunctata* | Leopard | 2.27 | 0.070 | Trade form from Vietnam with seller ranges of its own. [Seller guide][leopard] |
| Princess Bee, *C. haivanensis* | Stream | 2.88 | 0.141 | Borrows Stream. Its own guides are wider. [Seller guide][princess] |
| Cardinal, *C. dennerli* | Lake | 1.31 | 0.013 | Cardinal profile based on Lake Matano and keeper practice. [Revision][lake-paper], [field summary][matano] |
| Red Line, *C. striata* | Lake | 1.44 | 0.018 | Borrows Cardinal. [Revision][lake-paper], [trade guidance][sulawesi-salt] |
| Towuti Harlequin, *C. woltereckae* | Lake | 1.50 | 0.020 | Borrows Cardinal. [Revision][lake-paper], [trade guidance][sulawesi-salt] |
| Harlequin, *C. spongicola* | Lake | 1.10 | 0.008 | Borrows Cardinal. The profile does not simulate a sponge host. [Revision][lake-paper] |
| Red Orchid, *C. glaubrechti* | Lake | 1.35 | 0.015 | Borrows Cardinal. [Revision][lake-paper] |
| Ensifera, *C. ensifera* | Lake | 2.65 | 0.110 | Borrows Cardinal. [Revision][lake-paper] |
| Goldflake, *C. spinata* | Lake | 1.96 | 0.045 | Borrows Cardinal. [Revision][lake-paper], [trade listing][spinata] |
| Loehae, *C. loehae* | Lake | 1.14 | 0.009 | Borrows Cardinal. [Revision][lake-paper], [trade listing][loehae] |
| Matano Tiger, *C. holthuisi* | Lake | 1.34 | 0.014 | Borrows Cardinal. [Revision][lake-paper] |
| Profundicola, *C. profundicola* | Lake | 2.24 | 0.066 | Borrows Cardinal. This is a rare specialist import. [Revision][lake-paper], [trade account][sun-stripe] |
| Blue Morph, *C. caerulea* | Lake | 2.23 | 0.065 | Borrows Cardinal. [Revision][lake-paper], [trade listing][caerulea] |
| Amano, *C. multidentata* | Amano | 4.88 | 0.687 | Direct laboratory data for reproduction. [Breeding experiment][ohara], [Amano care][amano] |
| Red Nose, *C. gracilirostris* | Red Nose | 3.38 | 0.228 | Measured larval salinity response. [Larviculture][red-nose] |
| Babaulti, *C. cf. babaulti* | Green | 2.62 | 0.107 | The green and striped trade identifications remain provisional. Green form reports support freshwater recruitment. The dwarf-blue experiment used specimens sold under a similar name and found a salinity requirement. [Green trade account][green], [Striped trade account][stripes], [dwarf-blue experiment][blue] |
| Ninja, *C. cf. serratirostris* | Ninja | 2.52 | 0.095 | Aquarium identification remains provisional. Borrows the measured larval behavior of *C. serratirostris*. [Laboratory study][ninja] |
| Typus, *C. typus* | Typus | 2.48 | 0.090 | Laboratory reproduction and larval culture anchor the profile. [Breeding experiment][ohara], [larval culture][typus] |
| Malawa, *C. parvidentata* | Green | 1.38 | 0.015 | Malawa of the trade, described from Sulawesi streams. Borrows Green. [Trade account][malawa] |
| Mandarin, *C. thambipillai* | Mandarin | 3.35 | 0.223 | Large clutch and larvae that need salt. [Seller guide][mandarin] |

Crystal and Taiwan bee lines use the Bee profile. Tiger variants use Tiger.
Bee × tiger lines such as Tibee, Pinto and Fancy Tiger use the Bee biology
as an approximation. Established color lines and hybrids do not introduce
additional engine species IDs. [Taiwan bee genetics][taiwan].

## Water stress and larval development

For each hour the engine adds one twenty-fourth of the pH and KH mismatch,
scaled by 2 pH units and 6 dKH respectively. The bounded daily sum reduces
condition and molt success, and has twice that weight in hatch support.
These slopes are heuristic. Neocaridina retains its prior chemistry
response, including acute stress after a water change. Suitability checks
use the profile's temperature, GH, KH and pH bands and explain which
values are outside them.

The amphidromous profiles hatch planktonic larvae in freshwater. The
adult organic reserve funds each successful clutch. The model keeps
larvae for two daily updates, then transfers their matter to fine detritus
and logs the saltwater requirement. The two-day lifetime is shared and
heuristic. Freshwater-developing profiles recruit directly into the
juvenile cohort. [Amano and Typus][ohara], [Red Nose][red-nose],
[Ninja][ninja].

## Active-soil acidity

Fresh soil starts with 48 meq per bulk litre. The reported Akadama range
of 21–26 meq per 100 g could not be confirmed from a readable primary
measurement, so the entire conversion is heuristic. Assuming 0.7 kg of
dry soil per bulk litre gives 147–182 meq/L total capacity. A range of
24–72 meq/L acid-form sites represents roughly 13–49% of that total.
Cation exchange capacity includes base-saturated sites as well as
exchangeable acidity. Aquasoil instructions document the direction of
the KH and pH changes. [Pond soil chemistry][soil], [ADA aquasoil][ada].

Each hour, up to 20% of the alkalinity above carbonate equilibrium at
pH 6.25 can react. Since [M19](REALISM_M19.md#the-bee-tanks-soil) the soil also
gives cations and alkalinity back when the water falls below that. Waterborne Ca²⁺, Mg²⁺, Na⁺ and K⁺ exchange in proportion
to their available equivalents. Every equivalent captured is recorded
as retained ion mass and consumes one equivalent of the remaining soil
acidity and one equivalent of water alkalinity. DIC is conserved by the
exchange itself. Changes to dissolved CO₂ subsequently enter the existing
gas exchange and biological budgets. The target and rate are heuristic
properties of this bed model.

In the Bee Tank, capacity starts at 291.6 meq. After one year on the
remineralized RO water, the three runs held 310.6–310.8 meq, with daily mean pH
between 6.04 and 6.45. Weekly KH 4 tap-water changes used the capacity in 280
days for each seed.

In Medium Planted, fresh soil lowered day-zero noon pH from 8.757 to
6.975 across three seeds and GH from 5.81 to 3.71. At half capacity,
all three beds spent the charge by day 91. The full and 1.5× beds still
had acidity at day 180.

### Fresh or aged soil

Every planted soil at setup is named **Fresh active soil** or **Aged planted
soil**. The templates stand for established tanks. The others start on aged
soil, whose exchange acidity is spent. The Bee Tank's soil still holds nearly
all of its charge, and its water starts as that soil leaves it after two days.
Choose other water or another bed and the water meets the soil after the start.

Neocaridina first died out on fresh soil in Medium Planted: 0 at day 180
for seeds 42, 7 and 1001. The cause has two parts.

- **The first day.** Fresh soil takes KH from 4 to 0.5 and GH from 5.8 to 3.1
  within a day. Shrimp already in the tank meet that as an osmotic shock, and
  6 or 7 of 10 die in two weeks. Keepers wait for the soil to settle before they
  stock, so the model keeps this and setup warns about it.
- **Every week after.** A 25% change with KH 4 water lifted pH by about 0.9, and
  the soil pulled it back over three days. The engine counted a swing of 0.5 pH a
  day as full instability, which held condition near 0.36 for months. Planted
  tanks with CO₂ swing by up to one unit a day with healthy shrimp, so
  `instability_ph_swing` is now 1.0, within a range of 0.5–2.0.
  [CO₂ and shrimp][co2-swing].

With that change, shrimp added on day 28 number 59, 25 and 67 at day 180
(48, 28 and 20 before the soil fix of M19, which
[says why](REALISM_M19.md#the-bee-tanks-soil)).
The colony stays smaller than on aged soil because GH near 3 is below the 4 it
wants. Nitrite was not the cause: in this established tank it peaks below
0.3 mg N/L.

A new filter that cycles without shrimp on fresh soil still peaks near 7 mg N/L
of nitrite in week 6 and clears by week 11, against 4.4 in week 4 on aged soil.
Nitrification at pH 5.5 is slow in the model. Both peaks were measured before
[M19](REALISM_M19.md#the-bee-tanks-soil) kept the soil from falling that low.

The six [experiment reports](experiments) that hold shrimp were regenerated with
the new swing. Their means moved within the spread between seeds: survival by
about 0.01, final nitrate by less than 1%. Every calibration rating is unchanged.

### Day-180 shrimp

Three seeds (42, 7, 1001) with daily feeding and a weekly 25% change of the
tank's own water. Neocaridina and Amano join the nano tank on day 60. The counts
include [food by size](REALISM_M19.md#food-by-size) and
[the bee tank's soil](REALISM_M19.md#the-bee-tanks-soil) of M19.

| Species | Tank | Shrimp |
|---|---|---:|
| *C. logemanni* | Bee | 138 / 154 / 131 |
| *C. mariae* | Bee | 120 / 132 / 121 |
| *C. dennerli* | Sulawesi | 135 / 122 / 164 |
| *C. rubropunctata* | Medium planted | 222 / 210 / 218 |
| *C. logemanni* | Bee, changed with hard water | 0 / 0 / 0 |
| *C. logemanni* | Sulawesi | 0 / 0 / 0 |
| *C. dennerli* | Bee | 0 / 0 / 0 |
| *N. davidi* | Nano | 93 / 67 / 67 |
| *N. davidi* | Medium planted | 270 / 253 / 291 |
| *N. davidi* | Warm room | 65 / 62 / 68 |
| *C. multidentata*, no young | Nano | 6 / 2 / 6 |
| *C. multidentata*, no young | Medium planted | 8 / 7 / 8 |
| *C. multidentata*, no young | Warm room | 5 / 3 / 4 |

### Plants and ammonium in the Bee Tank

At KH near zero almost all dissolved carbon is CO₂ near balance with the air,
about 0.2 mg C/L. That allows about 18% of the growth that ample carbon would,
a tighter limit than light, nitrogen or phosphorus. Stem plants lost mass under
every light and temperature tried. The tank therefore holds rosettes only, at
twice the usual starting mass, and ten hours of light. They keep growing slowly,
as the [plant table](REALISM_M16.md#starting-tanks-under-routine-care) shows.
Plants of soft water are known to be limited by CO₂, and rooted rosettes there
take much of it from the bed. The model has no such supply, so its rosettes
are, if anything, too slow. Low-light guides for tanks without added CO₂ name
*Cryptocoryne* and similar slow plants. [Sediment CO₂][sediment-co2],
[low-light guide][low-light]. Stems chosen at setup still shrink in this water,
and setup says so.

Total ammonia stands near 0.04 mg N/L on day 90. Nitrification uses up
alkalinity, which the soil gives back since M19. Before that the water had almost
none and held 0.6–0.8 mg N/L. Real nitrification
also slows sharply in such water, though biofilms keep some of it going.
[Nitrification in acid biofilms][acid-biofilm].

### Midday pH

Photosynthetic CO₂ uptake can raise pH substantially while alkalinity
remains nearly constant. The spent-soil Medium Planted run reached about
0.06 mg C/L of dissolved CO₂ at midday, below its atmospheric equilibrium.
That mechanism can account for simulated pH near 8.8. The literature
supports the direction and magnitude in pH-drift assays. There is no
metered aquarium trace that confirms this exact peak for this setup.
[Underwater photosynthesis and pH drift][ph-drift]. M19 measured each flow
behind the peak and kept it: see [Midday pH](REALISM_M19.md#midday-ph).

[bee-paper]: https://www.mapress.com/zootaxa/2014/f/z03889p184f.pdf
[bee-care]: https://www.garnelio.com/blogs/blog/garnelenhaltung-bienengarnelen-und-tigergarnelen
[boa]: https://www.garnelio.de/en/detail/index/sArticle/30035
[three]: https://www.garnelio.de/en/detail/index/sArticle/7240
[matano]: https://www.fws.gov/sites/default/files/documents/Ecological-Risk-Screening-Summary-Cardinal-shrimp.pdf
[sulawesi-salt]: https://www.saltyshrimp.de/english/sulawesisalt_sulawesi_mineral_8_5.html
[lake-paper]: https://aquapiter.com/sites/default/files/57rbz343-452.pdf
[ohara]: https://www.jstage.jst.go.jp/article/aquaticanimals/2024/0/2024_AA2024-5/_article/-char/en
[amano]: https://www.garnelio.de/en/blogs/blog/amanogarnelen-im-aquarium
[lifespan]: https://www.voaontario.ca/domestic-pets/aquarium/aquatic-shrimp
[red-nose]: https://onlinelibrary.wiley.com/doi/abs/10.1111/j.1749-7345.2006.00025.x
[red-nose-guide]: https://fishi-pedia.com/crustacea/caridina-gracilirostris
[green]: https://www.garnelio.de/en/giftgruene-zwerggarnele-caridinia-babaulti-var.-green
[babaulti-care]: https://aqualibs.com/aquarium-shrimps/caridina-babaulti-green-babaulti-shrimp/
[malawa-care]: https://aqualibs.com/aquarium-shrimps/caridina-pareparensis-parvidentata-malawa-shrimp-1776729701/
[blue]: https://li01.tci-thaijo.org/index.php/JFE/article/download/258310/180164
[stripes]: https://www.acquariofiliaitalia.it/gamberetti-acqua-dolce/caridine/caridina-babaulti-stripes.html
[ninja]: https://www.jstage.jst.go.jp/article/aquaticanimals/AA2021/0/AA2021_AA2021-11/_pdf/-char/ja
[typus]: https://www.jstage.jst.go.jp/article/crustacea/49/0/49_225/_pdf
[bumble]: https://www.interaquaristik.de/tiere/garnelen/hummelgarnele-caridina-sp-hummel/a-1614/
[serrata]: https://www.seriouslyfish.com/articles/new-shrimp-from-hong-kong-and-southern-china
[raccoon]: https://www.garnelio.de/en/detail/index/sArticle/3100
[spinata]: https://www.zuendorfer-aquaristik.de/gb/sulawesishrimps/24-Caridina-spinata.html
[loehae]: https://www.zuendorfer-aquaristik.de/de/sulawesigarnelen/199-Caridina-Loheae-Sulawesi.html
[sun-stripe]: https://www.reddit.com/r/shrimptank/comments/uz70qw
[caerulea]: https://www.garnelio.de/blaufussgarnele-caridina-caerulea-ensifera-dnz-f1-fuer-leitungswasser
[sediment-co2]: https://pubmed.ncbi.nlm.nih.gov/19218581/
[low-light]: https://www.2hraquarist.com/blogs/hot-topics/low-tech-setup-checklist
[acid-biofilm]: https://pmc.ncbi.nlm.nih.gov/articles/PMC525248
[malawa]: https://www.aquariumglaser.de/en/31-crayfishes-shrimps-crabs-snails-mussels/caridina-pareparensis-parvidentata-2/
[taiwan]: https://www.taiwanbeeshrimp.co.uk/taiwan-bee-shrimp-genetics-explained-from-crystal-reds-to-galaxy-fishbones/
[leopard]: https://www.garnelio.de/en/products/vietnam-leopardgarnele-caridina-rubropunctata
[princess]: https://www.garnelio.de/en/products/princess-bee-garnele-prinzessinengarnele-caridina-haivanensis
[mandarin]: https://www.garnelio.de/en/products/mandarinengarnele-caridina-thambipillai
[co2-swing]: https://www.2hraquarist.com/blogs/freshwater-fish-and-livestock/keeping-dwarf-shrimp-in-planted-tanks
[soil]: https://freshwater-aquaculture.extension.org/wp-content/uploads/2019/08/Water_Quality_for_Pond_Aquaculture.pdf#page=22
[ada]: https://www.adana.co.jp/wp/jp/wp-content/themes/ada-main-site/assets/legacy/support/files/end/manuals/AQUA-SOIL_WEB.pdf
[ph-drift]: https://www.frontiersin.org/journals/plant-science/articles/10.3389/fpls.2013.00140/full
