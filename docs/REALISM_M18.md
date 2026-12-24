# Caridina biology and active soil

Select one species when setting up a tank. The save carries its profile,
including the body mass used for stocking, maturation, hatching and detritus.
The Bee Tank starts at 22 °C with fresh exchange acidity and low-KH
remineralized RO water. The Sulawesi Tank starts at 28 °C with an inert bed,
stone habitat and sparse stem plants. Each starts with ten adults and an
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

| Engine profile | Temperature °C | GH / KH, °dH | pH | Hatch / sub-adult / adult, g wet | Days / clutch | Evidence |
|---|---:|---:|---:|---:|---:|---|
| Bee | 20–24 | 4–6 / 0–2 | 5.5–6.8 | .00018 / .065 / .10 | 28 / 24 | Care band and incubation informed by husbandry. Fixed clutch and wet masses are heuristic. [Bee care][bee-care], [breeder clutches][boa] |
| Tiger | 19–24 | 4–9 / 0–4 | 5.8–7.3 | .00018 / .073 / .11 | 28 / 24 | KH tolerance follows tiger husbandry. The other ranges and incubation use bee and tiger care. Mass and clutch are heuristic. [Bee and tiger care][bee-care] |
| Stream | 18–25 | 3–8 / 0–3 | 5.5–7.5 | .00016 / .057 / .085 | 32 / 24 | Working band and reproduction within *C. trifasciata* keeper ranges. Mass is heuristic. [Three-striped shrimp care][three] |
| Lake | 27–30 | 5–8 / 3–6 | 7.6–8.5 | .00022 / .060 / .09 | 26 / 12 | Field temperature anchors the band. GH and KH follow keeper water. Wet masses, clutch and timing are heuristic. [Sulawesi revision][lake-paper], [Sulawesi remineralizer][sulawesi-salt] |
| Amano | 20–29 | 3–15 / 0–11 | 6–9 | .000008 / .20 / .50 | 34 / 2,400 | Lab results establish salt-dependent larvae and large clutches. Fixed clutch and timing are representative heuristics. The wide adult water band expresses tolerance. Baseline mortality uses a heuristic 0.4 multiplier for longer lifespan. [Breeding experiment][ohara], [Amano care][amano], [Lifespan guidance][lifespan] |
| Red Nose | 23–28 | 4–14 / 0–8 | 6.5–8.2 | .000012 / .10 / .17 | 28 / 350 | Laboratory larviculture anchors salt dependence. Adult band, wet masses, clutch and timing are heuristic. [Red Nose larviculture][red-nose] |
| Green | 21–27 | 4–10 / 0–5 | 6–7.8 | .00012 / .05 / .08 | 24 / 24 | Aquarium reports support freshwater recruitment for the traded green form. Numeric ranges and timings are provisional. [Green Babaulti care][green], [dwarf blue larviculture][blue] |
| Ninja | 22–28 | 4–14 / 0–9 | 6.5–8.3 | .000010 / .065 / .10 | 27 / 250 | Lab results for identified *C. serratirostris* inform the trade identification. Numeric settings are heuristic. [Ninja larval study][ninja] |
| Typus | 22–28 | 4–14 / 0–8 | 6–8.5 | .000008 / .13 / .25 | 25 / 1,300 | Lab results anchor amphidromy and the scale of reproduction. Masses, care band and fixed reproductive inputs are heuristic. [Breeding experiment][ohara] |

Molt and maturation times are heuristic across the catalog. The preset file
records the three molt intervals and the two maturation durations. No wet
mass here is a species-specific measurement. Larger and smaller species have
scaled masses anchored to observed relative lengths. Caridina crowding uses
actual total wet mass expressed in adult Neocaridina equivalents.
Neocaridina retains the legacy count-based response.

| Species or trade identification | Profile | Evidence and any override |
|---|---|---|
| *C. logemanni* | Bee | Measured type locality and egg size anchor the profile. [Description][bee-paper] |
| *C. mariae* | Tiger | Identified tiger shrimp and higher tolerable KH. [Description][bee-paper], [care][bee-care] |
| *C. conghuensis* | Bee | Borrows Bee. The description records few, large eggs. [Description][bee-paper] |
| *C. trifasciata* | Stream | Banded and Blue Moon names share the same profile. [Trade care][three] |
| *C. venusta* | Bee | Borrows Bee. Bumblebee trade labels overlap with other species. [Trade listing][bumble] |
| *C. serrata* | Stream | Borrows Stream. [Description and trade context][serrata] |
| *C. cantonensis* | Stream | Borrows Stream. Historical bee, tiger and tangerine labels overlap with related species. [Description][bee-paper], [trade care][three] |
| *C. breviata* | Stream | Added from aquarium trade evidence. Borrows Stream. [Bumblebee care][breviata] |
| *Caridina* sp. Raccoon Tiger | Stream | Undescribed trade form with recognisable dark bands. Borrows Stream. [Trade care][raccoon] |
| *C. dennerli* | Lake | Cardinal profile based on Lake Matano and keeper practice. [Revision][lake-paper], [field summary][matano] |
| *C. striata* | Lake | Borrows Cardinal. [Revision][lake-paper], [trade guidance][sulawesi-salt] |
| *C. woltereckae* | Lake | Borrows Cardinal. Adult mass .065 g. [Revision][lake-paper], [trade guidance][sulawesi-salt] |
| *C. spongicola* | Lake | Borrows Cardinal. Adult mass .020 g. The profile does not simulate a sponge host. [Revision][lake-paper] |
| *C. glaubrechti* | Lake | Borrows Cardinal. [Revision][lake-paper] |
| *C. ensifera* | Lake | Borrows Cardinal. Adult mass .15 g. [Revision][lake-paper] |
| *C. spinata* | Lake | Borrows Cardinal. Adult mass .17 g. [Revision][lake-paper], [trade listing][spinata] |
| *C. loehae* | Lake | Borrows Cardinal. Adult mass .065 g. [Revision][lake-paper], [trade listing][loehae] |
| *C. holthuisi* | Lake | Borrows Cardinal. [Revision][lake-paper] |
| *C. profundicola* | Lake | Borrows Cardinal. This is a rare specialist import. [Revision][lake-paper], [trade account][sun-stripe] |
| *C. caerulea* | Lake | Borrows Cardinal. Adult mass .14 g. [Revision][lake-paper], [trade listing][caerulea] |
| *C. multidentata* | Amano | Direct laboratory data for reproduction. Wild and Snow Amano share the profile. [Breeding experiment][ohara], [Amano care][amano] |
| *C. gracilirostris* | Red Nose | Measured larval salinity response. [Larviculture][red-nose] |
| *C.* cf. *babaulti* | Green | The green and striped trade identifications remain provisional. Green form reports support freshwater recruitment. The dwarf-blue experiment used specimens sold under a similar name and found a salinity requirement. [Green trade account][green], [Striped trade account][stripes], [dwarf-blue experiment][blue] |
| *C.* cf. *serratirostris* | Ninja | Aquarium identification remains provisional. Borrows the measured larval behavior of *C. serratirostris*. [Laboratory study][ninja] |
| *C. typus* | Typus | Laboratory reproduction and larval culture anchor the profile. [Breeding experiment][ohara], [larval culture][typus] |
| *C. pareparensis parvidentata* | Green | Added Malawa from aquarium trade evidence. Borrows Green. [Trade account][malawa] |
| *C.* cf. *simoni* | Green | Added the Sri Lanka trade form. Borrows Green. Freshwater larvae are represented by immediate recruitment. [Keeper account][simoni] |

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

Fresh soil starts with 48 meq per bulk litre. The brief's Akadama range
of 21–26 meq per 100 g could not be confirmed from a readable primary
measurement, so the entire conversion is heuristic. Assuming 0.7 kg of
dry soil per bulk litre gives 147–182 meq/L total capacity. A range of
24–72 meq/L acid-form sites represents roughly 13–49% of that total.
Cation exchange capacity includes base-saturated sites as well as
exchangeable acidity. Aquasoil instructions document the direction of
the KH and pH changes. [Pond soil chemistry][soil], [ADA aquasoil][ada].

Each hour, up to 20% of the alkalinity above carbonate equilibrium at
pH 6.15 can react. Waterborne Ca²⁺, Mg²⁺, Na⁺ and K⁺ exchange in proportion
to their available equivalents. Every equivalent captured is recorded
as retained ion mass and consumes one equivalent of the remaining soil
acidity and one equivalent of water alkalinity. DIC is conserved by the
exchange itself. Changes to dissolved CO₂ subsequently enter the existing
gas exchange and biological budgets. The target and rate are heuristic
properties of this bed model.

In the Bee Tank, capacity starts at 291.6 meq. After one year on the
remineralized RO water, the three runs retained 286.67–286.78 meq, with
daily mean pH between 5.52 and 6.70. Weekly KH 4 tap-water changes used the
same capacity in 245 days for each seed.

In Medium Planted, fresh soil lowered day-zero noon pH from 8.757 to
6.904 across three seeds and GH from 5.81 to 3.57. At half capacity,
all three beds spent the charge by day 84. The full and 1.5× beds still
had acidity at day 180. Day-180 shrimp fell from 275/269/288 without
exchange to 0/0/0 at full capacity. Applying fresh acidity to the older
templates also made the fishless cycling calibration fail on week-6 and
week-8 nitrite. The established templates therefore start with spent
acidity. Bee Tank uses fresh acidity. New custom setups can request fresh
charge explicitly.

Photosynthetic CO₂ uptake can raise pH substantially while alkalinity
remains nearly constant. The spent-soil Medium Planted run reached about
0.06 mg C/L of dissolved CO₂ at midday, below its atmospheric equilibrium.
That mechanism can account for simulated pH near 8.8. The literature
supports the direction and magnitude in pH-drift assays. There is no
metered aquarium trace that confirms this exact peak for this setup.
[Underwater photosynthesis and pH drift][ph-drift].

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
[green]: https://www.garnelio.de/en/giftgruene-zwerggarnele-caridinia-babaulti-var.-green
[blue]: https://li01.tci-thaijo.org/index.php/JFE/article/download/258310/180164
[stripes]: https://www.acquariofiliaitalia.it/gamberetti-acqua-dolce/caridine/caridina-babaulti-stripes.html
[ninja]: https://www.jstage.jst.go.jp/article/aquaticanimals/AA2021/0/AA2021_AA2021-11/_pdf/-char/ja
[typus]: https://www.jstage.jst.go.jp/article/crustacea/49/0/49_225/_pdf
[bumble]: https://www.interaquaristik.de/tiere/garnelen/hummelgarnele-caridina-sp-hummel/a-1614/
[serrata]: https://www.seriouslyfish.com/articles/new-shrimp-from-hong-kong-and-southern-china
[breviata]: https://www.theshrimpfarm.com/posts/bumblebee-shrimp-care/
[raccoon]: https://www.garnelio.de/en/detail/index/sArticle/3100
[spinata]: https://www.zuendorfer-aquaristik.de/gb/sulawesishrimps/24-Caridina-spinata.html
[loehae]: https://www.zuendorfer-aquaristik.de/de/sulawesigarnelen/199-Caridina-Loheae-Sulawesi.html
[sun-stripe]: https://www.reddit.com/r/shrimptank/comments/uz70qw
[caerulea]: https://www.garnelio.de/blaufussgarnele-caridina-caerulea-ensifera-dnz-f1-fuer-leitungswasser
[malawa]: https://www.aquariumglaser.de/en/31-crayfishes-shrimps-crabs-snails-mussels/caridina-pareparensis-parvidentata-2/
[simoni]: https://www.wirbellose.de/artendatenbank/caridina-simoni-simoni-sri-lanka-zwerggarnele/
[taiwan]: https://www.taiwanbeeshrimp.co.uk/taiwan-bee-shrimp-genetics-explained-from-crystal-reds-to-galaxy-fishbones/
[soil]: https://freshwater-aquaculture.extension.org/wp-content/uploads/2019/08/Water_Quality_for_Pond_Aquaculture.pdf#page=22
[ada]: https://www.adana.co.jp/wp/jp/wp-content/themes/ada-main-site/assets/legacy/support/files/end/manuals/AQUA-SOIL_WEB.pdf
[ph-drift]: https://www.frontiersin.org/journals/plant-science/articles/10.3389/fpls.2013.00140/full
