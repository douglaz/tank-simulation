#!/bin/sh
set -eu
cd "$(dirname "$0")"

if grep -nE '\b(sorry|admit|axiom)\b' TankSim.lean TankSim/*.lean; then
    exit 1
fi
# Isolate this import closure so unrelated local cache entries cannot affect the digest.
export MATHLIB_CACHE_DIR="$PWD/.lake/mathlib-cache"
lake exe cache get- Mathlib.Analysis.Real.Sqrt Mathlib.Tactic.FieldSimp \
    Mathlib.Tactic.Linarith Mathlib.Tactic.Ring Mathlib.Tactic.Positivity
(
    cd "$MATHLIB_CACHE_DIR"
    export LC_ALL=C
    sha256sum *.ltar > checksums
    echo 'd5b4b1aa30d0744c8351a91312510df2695331afc5c1fdcf64d9e9a0da2fbd84  checksums' | sha256sum -c -
)
lake exe cache unpack
lake build

# Check transitive dependencies even for helper theorems.
awk 'BEGIN { print "import TankSim" }
     /^theorem / { print "#print axioms TankSim." $2 }' TankSim/*.lean > .lake/Audit.lean
lake env lean .lake/Audit.lean > .lake/axioms
cat .lake/axioms
awk '
  /depends on axioms:/ {
    sub(/^.*depends on axioms: /, "")
    gsub(/[][]|,/, "")
    for (i=1; i<=NF; i++)
      if ($i != "propext" && $i != "Classical.choice" && $i != "Quot.sound") exit 1
    count++
    next
  }
  /does not depend on any axioms/ { count++; next }
  { exit 1 }
  END { if (count != expected || count == 0) exit 1 }
' expected="$(grep -c '^#print' .lake/Audit.lean)" .lake/axioms
