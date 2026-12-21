# Phase B calibration archive

This bundle records seven passing scenarios, one marginal fishless cycling
scenario, and zero failures. The preceding [W6b comparison](../W6b/changes.md)
lists the observed changes and the revised validation envelopes with reasons.
The [Phase A fixture](../../../../crates/tank_harness/tests/fixtures/phase_a/calibration_report.json) preserves the a235332 observations.

To regenerate a bundle with the maintained simulator, use the command below
from the checkout. To reproduce this archive, use the revision recorded by
the Phase B work and its locked dependencies.

```bash
nix develop -c cargo run --locked -p tank_harness --bin calibration_report -- --output-dir artifacts/calibration/phase-b
```

The report links to traces relative to the output directory. The trace files
are retained by that command. The repository records the calibration reports
and comparison tables.

## Files in this archive

- [Calibration report](calibration_report.json) contains the recorded
  scenario observations, bounds and classifications.
- [Text summary](calibration_summary.txt) presents the same historical run
  in reading order.
- [Validation guide](../../../validation_scenarios.md) describes the
  maintained scenarios and how to run their checks.

The workspace uses this report to check compatibility with historical
calibration bundles. The archived observations describe that revision.
