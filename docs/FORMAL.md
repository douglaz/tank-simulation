# Conservation and carbonate proofs

The [Lean project](../formal/TankSim.lean) checks an exact-real transcription of
the transfers in one nitrogen substep, food routing and the carbonate quadratic.
The Rust tests exercise the floating-point functions directly. Neither tier
establishes that the biological rates are accurate.

## Run

On x86-64 Linux, from a fresh checkout, run the same command as the
**Lean proofs** job. No global Lean installation is needed.

```sh
nix develop .#formal -c sh formal/check.sh --clean
nix develop -c cargo test --locked -p tank_core --lib properties
PROPTEST_CASES=16384 nix develop -c cargo test --locked -p tank_core --lib properties
```

The formal shell uses the SHA-256 pinned Lean and Lake 4.37.1 release.
The Lake manifest pins Mathlib and its dependencies. The first run needs
network access. The script hashes the sorted archive checksums for the
requested Mathlib imports before extraction. A changed import closure needs a
reviewed digest update. CI uses `--clean`, which refuses an existing
`formal/.lake`. Only a clean run verifies the archives used for extraction.
For a warm run omit `--clean`. This rechecks the archives but trusts previously
extracted files. For proof development run `lake build` inside `formal/`.

The script rejects proof holes and explicit axioms. Every Lean source file
must be imported through `TankSim`. The audit compares the theorems in each
compiled module with its names in the environment, including private lemmas
and generated proofs. It checks transitive dependencies with
`Lean.collectAxioms`, the operation behind `#print axioms`. Only
`propext`, `Classical.choice` and `Quot.sound` are allowed.

## What is proved

All declarations below are in `TankSim`. The audit requires the 15
theorems marked in bold in the first column. Rust line ranges refer to
`crates/tank_core/src/systems/` unless a path starts with `types/`.
The proof covers the branch conditions in the table. The correspondence to
the Rust source is maintained by review.

| Lean declarations | Rust function and lines | Meaning and hypotheses |
|---|---|---|
| [Carbonate](../formal/TankSim/Carbonate.lean) · `largerRoot`, **`quadratic`** | `chemistry.rs:257–266` · `larger_quadratic_root` | For a positive leading coefficient and negative constant, the discriminant is positive, the second root is negative and the selected root is the unique positive zero. The rationalized expression equals the textbook expression even outside the switch region. |
| **`carbonate`** | `chemistry.rs:431–497` · `solve_carbonate_equilibrium_outcome` | Substitute molar DIC and alkalinity with 0 < Alk < 2 DIC and both dissociation constants positive. After the volume, DIC and alkalinity guards, the selected root before pH conversion is the textbook positive root. |
| [Food](../formal/TankSim/Food.lean) · `support`, `Routing`, `routeFood`, **`food_error`**, **`food_error_bound`**, **`food_conserves`** | `consumer.rs:50–94` · `route_food` | P balances exactly. For N and C the signed excess of fine detritus, retention and water credits over ingestion is the oxygen-supported assimilated amount times (growth + excretion + respiration − 1). Exact balance follows for unit sums. Both N releases go to TAN, C goes to DOC and DIC, and all unretained assimilated P goes to phosphate. |
| [Nitrifier](../formal/TankSim/Nitrifier.lean) · `nG`, `cG`, `pG` | `types/budget.rs:34,41,264,962–974` · `live_biomass_nitrogen_mg`, `live_biomass_carbon_mg` | Fixed mg/g from a 20% organic fraction by mass, an N:C mass ratio of 0.16 and 7.4 mg P/g. |
| `eps`, `Step`, `nutrientGrowth`, `resolve`, `Fits`, **`resolve_fits`** | `nitrogen_cycle.rs:753–771,793–856` · `carbon_limited_live_growth_g`, `resolve_nitrifier_step` | Given nonnegative C and P, a ceiling between zero and source N and an effective yield with logistic scaling already applied, both outputs are nonnegative. Oxidation stays below the ceiling and leaves enough N for growth. Growth fits C and P. Includes the direct maximum of yield, nutrient and negligible-growth limits and the final N clamp. |
| `limit`, **`limit_bounds`** | `nitrogen_cycle.rs:401–413,458–470,522–528` · `nitrogen_substep` | A nonnegative rate ceiling and budget give a nonnegative capped rate whose debit fits. Zero cost leaves the ceiling unchanged. |
| `charge`, `limitCharge`, **`scaled_fits`** | `nitrogen_cycle.rs:774–791` · `limit_tan_charge` | With nonnegative alkalinity, scaling oxidation and growth by the same fraction preserves feasibility and fits the combined charge. |
| `nitrify`, **`five_budgets`** | `nitrogen_cycle.rs:387–549` · `nitrogen_substep` | Nonnegative potential, stocks and oxygen cost imply feasibility for N, DIC, phosphate, oxygen and alkalinity together. The NOB instance has zero oxidation and uptake charges. |
| [Substep](../formal/TankSim/Substep.lean) · `Mass`, `Mass.ok`, `transfer`, **`transfer_ok`**, `particles` | `types/budget.rs:203–221` · `OrganicMass::take_fraction` and `nitrogen_cycle.rs:181–196` | Leach before dissolution. Fractions in [0,1] preserve nonnegative source and destination N/C/P. |
| `Pools`, `Pools.Ok`, `total` | `types/budget.rs:544–920` · phosphorus, nitrogen and carbon budget components | Count each changed pool once, including cumulative N₂ export. Oxygen and alkalinity have separate nonnegativity checks. |
| `Decomposition`, `Decomposition.Valid`, `mineralize`, **`mineralize_ok`** | `nitrogen_cycle.rs:258–337,679–751,877–965` · `nitrogen_substep`, `take_up_organics`, `constrained_live_growth_g`, `remove_weighted_biomass` | Consumption fits dissolved stocks, nonnegative growth fits consumed DON/DOC and available P, and actual decay lies between zero and post-growth stock. Residuals, biomass and credits stay nonnegative. |
| `Rates`, `Rates.ok`, `guild`, `spend`, **`spend_ok`** | `nitrogen_cycle.rs:343–549,858–875` · `nitrogen_substep`, `consume_live_growth_inputs_from_pool`, `consume_microbe_phosphate` | Apply the five budgets to the current nonnegative pools and source, with nonnegative potential and oxygen cost. |
| `aobStep`, `comStep`, `nobStep`, **`guilds_ok`** | `nitrogen_cycle.rs:387–549,557–573,651–657` · `nitrogen_substep` | AOB, comammox then NOB preserve nonnegativity in sequence. |
| `Decay`, `Decay.valid`, `recycle`, `ratio`, `exportN`, `denitrify`, **`finish_ok`** | `nitrogen_cycle.rs:557–657,877–888` · `nitrogen_substep`, `route_live_biomass_to_dissolved_organics` | Each decay is nonnegative and bounded by the corresponding post-growth guild stock. Nitrate and DOC cap export. N₂ leaves the water, DOC becomes DIC, and remaining stocks stay nonnegative. |
| `cascade`, `nitrogenSubstep`, **`nitrogen_substep`** | `nitrogen_cycle.rs:168–677` · `nitrogen_substep` | With synchronized decomposer stocks, the above substep premises and nonnegative starting pools, all three totals are unchanged and every represented pool remains nonnegative. |

## Boundaries of the transcription

- Operations use exact reals. The epsilon threshold is 2⁻⁵². No proof covers
  rounding, input decoding, nonfinite inputs, underflow, overflow or drift
  accumulated across hours. Floors on proved nonnegative residuals are omitted.
- The particle fractions are supplied after hourly compounding and trapping.
  Dissolved feed residue is a redundant gram counter. Unchanged tank pools,
  cached chemistry, output diagnostics and hourly scheduling are omitted.
- Decomposer activity, proportional DON uptake, growth constraints and
  habitat allocation supply **realized** transfers. Their bounds are premises,
  not results about Monod kinetics, habitat weights or the removal loop.
  The patches of a pane that was cleaned in part are such weights: the grams
  stay in the habitat's stock.
  The film on the water takes up organics through the same `take_up_organics` after the substeps. Its settling, tearing
  and grazing move mass between pools by one amount each and are covered by [tests](../crates/tank_core/tests/surface_film.rs), not by a proof.
  **Synchronization precondition.** At entry, `decomposer_biomass_g` must
  equal the sum of `decomposer_by_habitat`. The proof uses that one stock
  and assumes the distributed growth sums to the credited growth. Rust
  reads the aggregate at `nitrogen_cycle.rs:210` and recomputes it from
  the habitats at line 337. Engine construction and loads refresh the
  registry. Filter cleaning and each substep resynchronize the sum.
  For ordinary stocks `set_decomposer_total` retains the requested target,
  so summing rounded shares can differ by floating-point roundoff until
  refresh. Callers that edit public fields directly must restore the
  invariant before calling `step_nitrogen_cycle`. `validate_invariants` and
  `enforce_invariants` refuse a total that is not the sum of its habitats.
- Each guild receives its effective potential and yield after environmental
  factors, safe-rate filtering and logistic scaling. Positive biomass
  coefficients make the proportional carbon clamp equivalent to a minimum
  above epsilon. The proof checks feasibility, without claiming maximal growth.
  Use oxygen costs 3.43, the comammox parameter and 1.14 respectively.
  The TAN guilds use the configured oxidation charge and uptake cost 1/14.007.
  NOB uses zero for both charges and receives the nitrite assimilation credit.
  The exact scaled cost equals the budget in the charge-limited branch.
- Growth is booked at each guild step using the same precomputed yields.
  Decay amounts come from pre-growth biomass and are applied together after
  growth. Denitrification potential includes pore volume and activity, with
  zero for inactive substrate. The final two alkalinity credits commute.
- Food uses the same oxygen support for each element. Consumers split off feces
  when they eat (`swallow`), so their hourly digestion calls `route_food` once with an
  assimilation of one, for shrimp on the shares of both meals together. Supply the ingested
  carbon as the demand basis and valid fractions in [0,1] so the Rust
  fraction clamps are identities. Only destination increments are summed.
  Rust accepts a computed share sum within 10⁻⁹ of one without normalization
  (`invariants.rs:580–585,602–607,1160–1166`). For nonnegative assimilated
  mass A and exact share sum S, the absolute discrepancy is at most
  A × |S − 1|, hence at most A × 10⁻⁹ if the same tolerance holds over
  the reals. The theorem excludes subsequent growth and oxygen/charge balance.
- Carbonate inputs are already converted concentrations. Rust enters this
  quadratic after the volume, negligible-DIC and negligible-alkalinity guards.
  Passing those guards alone does not imply the strict regime. At Alk = 2 DIC,
  c = 0 and the roots are zero and negative. Rust takes the no-positive-root
  fallback (`chemistry.rs:494–495`). The identity explains why the near-cancellation branch can divide by
  √Δ + b. It gives no floating-point error bound. Temperature conversion,
  fallbacks, pH limits, species projections and gas exchange are outside it.
  Producers and the air plan their hour with `Buffer::carbon` (`chemistry.rs`), which
  solves the same quadratic in one line and is outside the proof too. The property test
  of the solver compares the free CO₂ of the two.

## Floating-point checks

Fixed-seed proptests sample empty, trace, ordinary and extreme inputs, including
10¹⁵ mg water pools and 10⁶ g biomass. They check finite nonnegative results,
element balances, oxygen and charge, and the carbonate polynomial and clamped
pH. Panics fail the tests. The comparison allowance is 10⁻⁶ in the reported
unit plus 32 machine epsilons times the initial amount. For food N and C,
the property samples share sums on both sides of one within the validation
tolerance. It checks the signed discrepancy against the computed share error
with 32 epsilons times ingestion plus the smallest positive normal number
for rounding, including rounding of the share sum. Individual budget
limits allow 16 epsilons relative plus the smallest positive normal number.
The root residual allowance is 3 × 10⁻⁸ times the sum of absolute polynomial
terms. At the upper pH clamp the species projection follows alkalinity, so
the DIC reconstruction check excludes that boundary.

These are sampled checks. The pinned nixpkgs provides neither Kani nor
cargo-kani, so no bounded checker is run.
