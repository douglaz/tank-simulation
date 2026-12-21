# W1b phosphorus inventory

The report uses the default eight scenarios, seeds and envelopes. The immediately preceding
report is [the Phase A reference](../../../../crates/tank_harness/tests/fixtures/phase_a/calibration_report.json). Each modeled feed gram introduces
13.8 mg elemental P, equivalent to about 42.3 mg PO₄. Phase A's default conversion released
13.79 mg **as P** per gram of feed and applied that same N-based proxy to all other detritus.
Now P moves with actual particles, is released as phosphate on dissolution, and can be retained by
producers, microbes and consumers. Microbial debris and consumer excretion return P directly to
phosphate. Staged shrimp reserves must pay body P as well as N and C on hatch and promotion.

VS05's pre-funded reserve was initialized with body-consistent P. VS07's synthetic feed detritus
now uses the same composition as new feed. Both fixtures retain the old N and C quantities.
Biofilter capacity and isolated nitrifier-growth tests supply phosphate explicitly so that they
still isolate media area and nitrogen kinetics. No validation envelope changed.

## Calibration changes

| Scenario / checkpoint / field | 392f446 | Previous | Candidate | Reason |
|---|---:|---:|---:|---|
| vs01_cycling_timeline / week_2 / tan_mg_n_per_l | 0.3062669141918901 | 0.3062669141918901 | 0.29549841167018 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_2 / nitrite_mg_n_per_l | 0.0012433247500394917 | 0.0012433247500394917 | 0.0012164401591824195 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_2 / nitrate_mg_n_per_l | 7.93991489635671 | 7.93991489635671 | 7.938844174578391 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_2 / do_mg_l | 8.380048814904368 | 8.380048814904368 | 8.379977614177676 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_4 / tan_mg_n_per_l | 0.6499487770487816 | 0.6499487770487816 | 0.6250648402741141 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_4 / nitrite_mg_n_per_l | 0.0021936645993971 | 0.0021936645993971 | 0.0021350425429551042 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_4 / nitrate_mg_n_per_l | 7.927891572806911 | 7.927891572806911 | 7.925318076228006 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_4 / do_mg_l | 8.376817662910367 | 8.376817662910367 | 8.376631240000407 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_6 / tan_mg_n_per_l | 0.9058406699860345 | 0.9058406699860345 | 0.8859077584125852 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_6 / nitrite_mg_n_per_l | 0.002499518040053904 | 0.002499518040053904 | 0.002430143167933637 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_6 / nitrate_mg_n_per_l | 7.908848113849715 | 7.908848113849715 | 7.90291237417674 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_6 / do_mg_l | 8.376219415513681 | 8.376219415513681 | 8.376005279432345 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_8 / tan_mg_n_per_l | 1.0671380673547814 | 1.0671380673547814 | 1.055712856094441 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_8 / nitrite_mg_n_per_l | 0.0023925721574440816 | 0.0023925721574440816 | 0.0023270146039589454 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_8 / nitrate_mg_n_per_l | 7.878549114370681 | 7.878549114370681 | 7.866996775006564 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs01_cycling_timeline / week_8 / do_mg_l | 8.403155896887455 | 8.403155896887455 | 8.403211052984219 | Microbial growth competes for phosphate and real feed/decay P shifts algal uptake, altering nitrogen partition and its oxygen demand. |
| vs02_aeration_effects / comparison_24h / aerated_do_mg_l | 8.445400191208046 | 8.445400191208046 | 8.44526190068297 | Providing and recycling phosphate changes microbial growth and nitrogen oxidation, shifting oxygen demand in both aeration arms. |
| vs02_aeration_effects / comparison_24h / passive_do_mg_l | 4.170172315055598 | 4.170172315055598 | 4.170033993385453 | Providing and recycling phosphate changes microbial growth and nitrogen oxidation, shifting oxygen demand in both aeration arms. |
| vs02_aeration_effects / comparison_24h / do_gap_mg_l | 4.2752278761524485 | 4.2752278761524485 | 4.275227907297517 | Providing and recycling phosphate changes microbial growth and nitrogen oxidation, shifting oxygen demand in both aeration arms. |
| vs02_aeration_effects / comparison_24h / aerated_ph | 8.33011641240269 | 8.33011641240269 | 8.5 | Phosphate-limited growth changes microbial DIC drawdown and TAN oxidation; the aerated arm reaches the pH ceiling under faster CO₂ exchange. |
| vs02_aeration_effects / comparison_24h / passive_ph | 6.730211509494891 | 6.730211509494891 | 6.751106298037054 | Phosphate-limited growth changes microbial DIC drawdown and TAN oxidation; the aerated arm reaches the pH ceiling under faster CO₂ exchange. |
| vs02_aeration_effects / comparison_24h / ph_gap | 1.5999049029077987 | 1.5999049029077987 | 1.7488937019629462 | Phosphate-limited growth changes microbial DIC drawdown and TAN oxidation; the aerated arm reaches the pH ceiling under faster CO₂ exchange. |
| vs03_day_night_ph_swing / day_night_cycles / ph_swing | 0.9199599414225137 | 0.9199599414225137 | 0.9184348332499459 | Turnover P and microbial P uptake shift producer biomass and net carbonate drawdown. |
| vs03_day_night_ph_swing / day_night_cycles / cycle_1_light_minus_dark | 0.9199599414225137 | 0.9199599414225137 | 0.9184348332499459 | Turnover P and microbial P uptake shift producer biomass and net carbonate drawdown. |
| vs03_day_night_ph_swing / day_night_cycles / cycle_2_light_minus_dark | 0.7717055407519089 | 0.7717055407519089 | 0.7696763420330646 | Turnover P and microbial P uptake shift producer biomass and net carbonate drawdown. |
| vs04_source_water_differentiation / equilibrium_100h / hard_shrimp_ph | 8.256977003154834 | 8.256977003154834 | 8.2569773860163 | The fixture zeros visible algae but leaves the light and algal growth enabled. Regrowth, grazing and recycling under the new P routing slightly shift hard-water DIC and the pH gap. |
| vs04_source_water_differentiation / equilibrium_100h / ph_gap | 1.5253632652188296 | 1.5253632652188296 | 1.5253636480802966 | The fixture zeros visible algae but leaves the light and algal growth enabled. Regrowth, grazing and recycling under the new P routing slightly shift hard-water DIC and the pH gap. |
| vs05_shrimp_breeding_thermal_window / day_60 / cool_minus_warm_readiness | 0.8980576173804334 | 0.8980576173804334 | 0.906303846107072 | Body and dietary P alter nutrient recycling and hence the chemistry and condition of the breeding colony. |
| vs06_algae_plant_competition / day_90 / algae_fraction_of_initial | 0.6997895501098965 | 0.6997895501098965 | 0.7064264385272456 | Living biomass retains P, while tissue turnover redistributes it between algae and plants. |
| vs06_algae_plant_competition / day_90 / plant_biomass_multiplier | 0.2163651856536033 | 0.2163651856536033 | 0.21643911027304566 | Living biomass retains P, while tissue turnover redistributes it between algae and plants. |
| vs07_nitrate_removal_denitrification / day_120 / bare_minus_planted_no3_mg_n_per_l | 0.10720394813131237 | 0.10720394813131237 | 0.1311736755202213 | Microbial phosphate demand and tissue recycling change the balance of DOC and nitrate available for denitrification. |
| vs07_nitrate_removal_denitrification / day_120 / planted_n2_export_mg_n | 87.10702449122911 | 87.10702449122911 | 87.20085386830402 | Microbial phosphate demand and tissue recycling change the balance of DOC and nitrate available for denitrification. |
| vs08_stocking_density_crash / week_8 / tan_mg_n_per_l | 275.49893678260304 | 275.49893678260304 | 275.49899456637417 | Tissue P released on death and retained in microbes alters nitrification, nitrate supply and alkalinity use. |

## Phosphate trajectory

The existing seed 7315 medium planted fixture receives 0.25 g feed at hour 0 with a saved
feed N:C of 0.37. The tracked inventory increases by exactly 3.45 mg P to budget tolerance,
regardless of the feed N:C. Water P is lower throughout because the old shortcut released
more P at that non-default N:C and the new microbes and consumers retain some of the P.
The bed is drawn down slightly less at later points as total producer demand changes.

| Hour | Phase A water mg P | W1b water mg P | Phase A bed mg P | W1b bed mg P |
|---:|---:|---:|---:|---:|
| 1 | 4.183931873479319 | 4.170751055647653 | 21 | 21 |
| 12 | 6.048614333482712 | 5.195901666296069 | 21 | 21 |
| 24 | 7.660878469771317 | 5.801729837099928 | 20.604565076363798 | 20.609423898356244 |
| 48 | 9.527081125640798 | 6.925529458222449 | 20.20877635633406 | 20.218720374156618 |
| 72 | 9.869573025284645 | 7.303137472923919 | 19.812372508470034 | 19.827031493218797 |

## Save compatibility at Phase B

The loader used during Phase B followed these conversion rules. The current loader
accepts only [schema 19](../../../API.md#save-compatibility).

Schema 16 adds the feed P and shrimp body P parameters. Schema 14 first expands each
organic scalar with the feed N:C from the saved process parameters. Schema 15 already
has element vectors. Positive P explicitly present in either migration input is retained.
Where Phase A stored P as a zero placeholder, coarse particulate feed is initialized
from its modeled grams and the new feed composition, and staged shrimp reserves get
the P needed to fund the wet body mass already affordable from their existing N and C.
Mixed fine detritus and microfauna reserves retain zero where their legacy composition is
unknown. Living biomass P is derived from the unchanged biomass fields. Neither water
nor the bed is debited for these reconstructed starting inventories.

W6b also re-solves derived pH and bicarbonate when loading a Phase A save.
It preserves the recorded stability tracker and canonical DIC and
alkalinity values. See the [carbonate contract](../../../carbonate_state_contract.md).
