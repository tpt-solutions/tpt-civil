#!/usr/bin/env bash
# Regenerate every report in examples/output/ from the inputs in examples/.
# All reports use --as-of 2026-12-23, so a run with no code change gives identical files.
# Run from the repository root:  tools/regenerate-examples.sh
# CI runs this on each pull request and comments with the diff if anything changed.
set -euo pipefail

cd "$(dirname "$0")/.."
OUT=examples/output
AS_OF=2026-12-23

APPS="retaining-wall road bridge drainage water-supply dam-culvert tunnel airfield port"
cargo build -q $(for a in $APPS; do printf -- '-p tpt-civil-%s ' "$a"; done) -p tpt-civil

run() { # run APP OUTFILE FORMAT [INPUT]
  local app=$1 out=$2 fmt=$3 input=${4:-}
  local args=(--format "$fmt" --as-of "$AS_OF")
  [ -n "$input" ] && args+=(--input "$input")
  "./target/debug/$app" "${args[@]}" > "$OUT/$out"
}

# Retaining wall: examples with inputs, plus the JSON form of the tall cantilever.
run retaining-wall retaining-wall-tall-cantilever.txt text examples/retaining-wall/tall-cantilever.toml
run retaining-wall retaining-wall-tall-cantilever.json json examples/retaining-wall/tall-cantilever.toml
run retaining-wall retaining-wall-short-gravity.txt text examples/retaining-wall/short-gravity.toml
run retaining-wall retaining-wall-sloping-groundwater.txt text examples/retaining-wall/sloping-groundwater.toml

# One change from the reference model per app.
run road road-thicker-pavement.txt text examples/road/thicker-pavement.toml
run tunnel tunnel-circular-bore.txt text examples/tunnel/circular-bore.toml
run bridge bridge-box-girder.txt text examples/bridge/box-girder.toml
run drainage drainage-no-detention.txt text examples/drainage/no-detention.toml
run water-supply water-supply-higher-reservoir.txt text examples/water-supply/higher-reservoir.toml
run dam-culvert dam-culvert-larger-flood.txt text examples/dam-culvert/larger-flood.toml
run port port-deeper-berth.txt text examples/port/deeper-berth.toml
run airfield airfield-longer-runway.txt text examples/airfield/longer-runway.toml

# Reference models (no input file).
run road road-reference.txt text
run tunnel tunnel-reference.txt text
run bridge bridge-reference.txt text
"./target/debug/bridge" --type box --spans 40,60,40 --width 12 --as-of "$AS_OF" --format text > "$OUT/bridge-box-40-60-40.txt"
run drainage drainage-reference.txt text
run water-supply water-supply-reference.txt text
run dam-culvert dam-culvert-reference.txt text
run port port-reference.txt text
run airfield airfield-reference.txt text

# Scenario packs: starter inputs for common cases (examples/scenarios/).
run road scenario-small-rural-road.txt text examples/scenarios/small-rural-road.toml
run bridge scenario-single-span-bridge.txt text examples/scenarios/single-span-bridge.toml
run drainage scenario-residential-stormwater.txt text examples/scenarios/residential-stormwater.toml

# A corridor: two road sections and a bridge, with the total BOQ and the chainage check.
./target/debug/civil corridor examples/corridor/option-a.toml --as-of "$AS_OF" > "$OUT/corridor-option-a.txt"

echo "wrote reports to $OUT"
