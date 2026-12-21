# Original validation report template

> Historical format. See the [validation guide](../validation_scenarios.md)
> for the maintained report command and scenario definitions.

```
============================================================
  VALIDATION REPORT — Tank Simulator vX.Y
  Generated: YYYY-MM-DD HH:MM:SS UTC
  Seed: <seed>
============================================================

SCENARIO 1: Fishless cycling timeline
  Status: PASS / FAIL
  Note: biofilter maturity may be recorded as an observability field, but it is
        not scored for pass/fail.
  Checkpoints:
    Week 2: TAN=X.XX NO2=X.XX NO3=X.XX pH=X.XX  [PASS/FAIL]
    Week 4: TAN=X.XX NO2=X.XX NO3=X.XX pH=X.XX  [PASS/FAIL]
    Week 6: TAN=X.XX NO2=X.XX NO3=X.XX pH=X.XX  [PASS/FAIL]
    Week 8: TAN=X.XX NO2=X.XX NO3=X.XX pH=X.XX  [PASS/FAIL]
  Violations: <list or "none">

SCENARIO 2: Aeration effects
  Status: PASS / FAIL
  Observed:
    Aerated: DO=X.XX pH=X.XXX
    Passive: DO=X.XX pH=X.XXX
    DO gap=X.XX  pH gap=X.XXX
  Violations: <list or "none">

SCENARIO 3: Day/night pH swing
  Status: PASS / FAIL
  Observed:
    Light max pH=X.XXX  Dark min pH=X.XXX  Swing=X.XXX
  Violations: <list or "none">

SCENARIO 4: Source-water differentiation
  Status: PASS / FAIL
  Observed:
    Hard shrimp: pH=X.XXX  RO-like: pH=X.XXX  Gap=X.XXX
  Violations: <list or "none">

SCENARIO 5: Shrimp breeding thermal window
  Status: PASS / FAIL
  Observed:
    Cool (25C): final_pop=XX cycles=X juveniles=XX
    Warm (31C): final_pop=XX cycles=X juveniles=XX
  Violations: <list or "none">

SCENARIO 6: Algae–plant competition
  Status: PASS / FAIL
  Observed:
    Algae nuisance: initial=X.XXX final=X.XXX
    Plant biomass: initial=X.XXX final=X.XXX
    Plant health:  initial=X.XXX final=X.XXX
  Violations: <list or "none">

SCENARIO 7: Nitrate removal (denitrification)
  Status: PASS / FAIL
  Observed:
    Planted: NO3=X.XX  N2_export=X.XX mg N
    Bare:    NO3=X.XX  N2_export=X.XX mg N
  Violations: <list or "none">

SCENARIO 8: Stocking density crash
  Status: PASS / FAIL
  Checkpoints:
    Week 1: TAN=X.XX shrimp=XX pH=X.XX  [PASS/FAIL]
    Week 2: TAN=X.XX shrimp=XX pH=X.XX  [PASS/FAIL]
    Week 4: TAN=X.XX shrimp=XX pH=X.XX  [PASS/FAIL]
    Week 8: TAN=X.XX shrimp=XX pH=X.XX  [PASS/FAIL]
  Violations: <list or "none">

============================================================
  SUMMARY: X/8 scenarios passed
  High-confidence:  X/6 passed
  Medium-confidence: X/2 passed
============================================================
```
