#!/bin/bash
# Checks the proof of the guard, and checks that the false claim about the buggy version is refused.
# It needs AnTT from ../rattle. Set ANTT to use one from another place.

set -euo pipefail
cd "$(dirname "$0")"
ANTT=$(realpath "${ANTT:-../rattle/antt/target/release/antt}")
log=$(mktemp)
trap 'rm -f "$log"' EXIT

if ! (cd proof && "$ANTT" check --no-cache src) > "$log" 2>&1; then
  cat "$log"
  echo "FAILED: the guard's proof doesn't check."
  exit 1
fi
echo "OK: the guard's proof checks. It never goes over budget."

# Exit status 1 means that AnTT refused the proof. Any other failure is a problem with the setup.
status=0
(cd proof/refused && "$ANTT" check --no-cache src) > "$log" 2>&1 || status=$?
if [ "$status" != 1 ] || ! grep -q 'NoProofFound: in `wrapping_is_right`' "$log"; then
  cat "$log"
  echo "FAILED: the false claim wasn't refused as expected (exit status $status)."
  exit 1
fi
echo "OK: the buggy version is refused. AnTT's counterexample:"
grep -m 1 '= `true`' "$log"
