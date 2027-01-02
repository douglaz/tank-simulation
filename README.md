# Tank Simulation

Tank Simulation is a deterministic freshwater planted-aquarium simulator
written in Rust. Start a tank, change its equipment and care schedule, and
watch the water, plants, microbes and shrimp respond
over simulated hours and days.

- Choose a nano, planted, bee, Sulawesi or warm-room tank. Configure
  geometry, source water, substrate, plants, lighting, heater, filter and aeration.
- Choose Neocaridina or one of 28 Caridina species, and see whether the tank
  suits it before you start.
- Follow nitrogen cycling, carbonate chemistry, dissolved oxygen, plant and
  algae growth, and shrimp development from hatch through adulthood.
- Feed, exchange water, trim plants, siphon detritus, clean the filter and each
  pane of glass, and stock or remove shrimp. Save and resume a seeded simulation or drive it
  through the local HTTP API.
- Watch the tank in three dimensions in the browser, up to a single shrimp, and
  feed, stock, light and aerate it, change its water or clean its glass by a tap.
- Compare two care plans in the browser: fork one tank, give each copy its
  own repeating care, and read the difference on shared charts and a summary.

The water column is well mixed. Microbes and organisms are represented by
functional groups and life stages. The simulator tracks elemental budgets and
uses simplified chemistry and provisional biological rates. Total dissolved
solids and conductivity are estimated from seven tracked ions. The validation
scenarios check qualitative trends under synthetic conditions.

## Quick start

Run a tank directly in a browser with WebAssembly and WebGL 2. See the
[browser interface guide](docs/WEB.md) for local and GitHub Pages builds.

Use a recent Rust toolchain with Cargo, or enter the provided Nix development
shell with `nix develop`. From the checkout, build and test the workspace.

```sh
cargo build --locked
cargo test --locked --workspace
```

Start the API server in one terminal. It defaults to `nano_cycle` at
`127.0.0.1:3000`. Supply a scenario ID and bind address to override them,
for example `cargo run -p tank_api -- warm_room 127.0.0.1:3000`.

```sh
cargo run -p tank_api
```

Start the terminal interface in another terminal from the same checkout.
Use matching client and server builds. The client creates the configured
tank and sends it to the server as a save when you start the simulation.
Once the simulation is running, keep the terminal at least 32 columns wide
and 13 rows high so the screen and its shortcut footer stay visible. Short
terminals show fewer lines of long status messages. The startup menu needs
a taller window to show all its fields.

```sh
cargo run -p tank_tui -- http://127.0.0.1:3000
```

Run reproducible seed and parameter studies with the
[experiment runner](docs/EXPERIMENTS.md).

## Documentation

- [Browser interface](docs/WEB.md) and [what its drawing represents](docs/SPECIES.md)
- [HTTP API, controls and save compatibility](docs/API.md)
- [Architecture, workspace map and archived design records](docs/ARCHITECTURE.md)
- [Scientific scope and model contracts](docs/scientific_specs.md)
- [Conservation and carbonate proofs](docs/FORMAL.md)
- [Realism, timestep convergence and evidence](docs/REALISM_M5.md)
- [Deferred biological mechanisms, evidence and calibration (M9)](docs/REALISM_M9.md)
- [Buffered CO₂ exchange against a refined reference (M11)](docs/REALISM_M11.md)
- [Plant survival, growth and turnover (M16)](docs/REALISM_M16.md)
- [Caridina species, water suitability and active-soil acidity (M18)](docs/REALISM_M18.md)
- [The breath of a planted soil (M49)](docs/REALISM_M49.md)
- [Litter that rots slowly, and hatchlings lost in a crowd (M50)](docs/REALISM_M50.md)
- [Empirical data and measured comparison errors](docs/EMPIRICAL_DATA.md)
- [Validation scenarios, calibration reports and extended checks](docs/validation_scenarios.md)

## License

Available under either the [Apache License, Version 2.0](LICENSE-APACHE) or
the [MIT License](LICENSE-MIT), at your option.
