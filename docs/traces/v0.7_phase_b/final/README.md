# Phase B calibration

This bundle records seven passing scenarios, one marginal fishless cycling
scenario, and zero failures. The preceding [W6b comparison](../W6b/changes.md)
lists the observed changes and the revised validation envelopes with reasons.
The [Phase A fixture](../../../../crates/tank_harness/tests/fixtures/phase_a/calibration_report.json) preserves the a235332 observations.

To regenerate this report and accompanying trace files, run from the checkout:

```bash
nix develop -c cargo run --locked -p tank_harness --bin calibration_report -- --output-dir artifacts/calibration/phase-b
```

The report links to traces relative to the output directory. The trace files
are retained by that command. The repository records the calibration reports
and comparison tables.
