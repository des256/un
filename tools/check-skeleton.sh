#!/usr/bin/env bash
# Skeleton check: verifies the human-reviewed `.rs` files in `genus/` before
# normalization. Read-only; it never modifies anything under `genus/`.
# Exit status is the number of failed checks.
set -u
cd "$(dirname "$0")/../genus"

failed=0
run() {
    local name=$1
    shift
    echo "== $name"
    if "$@"; then echo "-- ok"; else echo "-- FAILED: $name"; failed=$((failed + 1)); fi
    echo
}

# Unfinished bodies leave parameters and private items unused; that is expected here.
allow=(-A unused_variables -A dead_code -A unused_macros)

run "format"          cargo fmt --all --check
run "compile debug"   cargo check --workspace --all-targets --quiet
run "compile release" cargo check --workspace --all-targets --quiet --release
run "lint"            cargo clippy --workspace --all-targets --quiet -- -D warnings "${allow[@]}"

# Not a failure, but nothing above can see these: a `// TODO` is work the compiler
# does not know about, so a worker has to guess what it stands for.
echo "== todo comments (informational)"
grep -rn --include='*.rs' -E '//.*\bTODO\b' crates || echo "none"
echo
echo "== todo!() bodies remaining: $(grep -rn --include='*.rs' -c 'todo!()' crates | awk -F: '{s+=$2} END {print s+0}')"

exit "$failed"
