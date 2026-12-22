#!/bin/sh
set -eu
cd "$(dirname "$0")"

case "$#:${1-}" in
    0:) ;;
    1:--clean)
        if [ -e .lake ] || [ -L .lake ]; then
            echo "Verified extraction requires a fresh checkout without formal/.lake" >&2
            exit 1
        fi
        ;;
    *)
        echo "Usage: $0 [--clean]" >&2
        exit 2
        ;;
esac
mkdir -p .lake
find . -path ./.lake -prune -o -name '*.lean' -printf '%P\n' > .lake/sources
while IFS= read -r file; do
    if grep -nE '\b(sorry|admit|axiom)\b' "$file"; then
        exit 1
    else
        [ "$?" -eq 1 ] || exit 1
    fi
done < .lake/sources
# The proof guide marks the required theorems in bold code in the first column.
awk -F '|' '/^\|/ {
    declarations = $2
    while (match(declarations, /\*\*`[A-Za-z_][A-Za-z_0-9]*`\*\*/)) {
        print substr(declarations, RSTART + 3, RLENGTH - 6)
        declarations = substr(declarations, RSTART + RLENGTH)
    }
}' ../docs/FORMAL.md > .lake/required-theorems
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

# A non-module import exposes private declarations too. Require every source
# module to be present, even if someone forgot to import it in TankSim.lean.
cat > .lake/Audit.lean <<'LEAN'
import Lean
import TankSim

open Lean in
run_cmd do
  let env ← getEnv
  let mut expected : NameSet := {}
  let mut checked : NameSet := {}
  for file in (← IO.FS.lines ".lake/sources") do
    let mod := ((file.dropEnd 5).toString.replace "/" ".").toName
    let some idx := env.getModuleIdx? mod | throwError "missing module {mod}"
    let data := env.header.moduleData[idx.toNat]!
    for name in data.constNames do
      let some info := env.find? name | throwError "missing declaration {name}"
      if info.isTheorem then expected := expected.insert name
    for info in data.constants do
      if info.isAxiom then throwError "unexpected axiom {info.name}"
      let .thmInfo thm := info | continue
      let deps ← collectAxioms thm.name
      for dep in deps do
        unless #[``propext, ``Classical.choice, ``Quot.sound].contains dep do
          throwError "{thm.name} depends on {dep}"
      IO.println s!"{thm.name}: {deps}"
      checked := checked.insert thm.name
  if checked.isEmpty || checked.toArray != expected.toArray then
    throwError "incomplete theorem audit"
  let mut required : NameSet := {}
  for name in (← IO.FS.lines ".lake/required-theorems") do
    let fullName := ("TankSim." ++ name).toName
    unless checked.contains fullName do
      throwError "missing required theorem {fullName}"
    required := required.insert fullName
  unless required.size == 15 do
    throwError "expected 15 distinct required theorems in docs/FORMAL.md"
  IO.println s!"Audited {checked.size} theorems ({required.size} required)"
LEAN
lake env lean .lake/Audit.lean
