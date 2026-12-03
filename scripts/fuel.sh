#!/usr/bin/env bash
# The widgets' fuel tests, in the release profile the Deck runs; extra arguments go to `cargo test`.
set -euo pipefail

: "${CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER:?set it to a built wasm-test binary}"

test=the_costliest_feed_fits_each_callback
widgets=2

if ! output=$(cargo test --locked "$@" --release --workspace --lib --target wasm32-unknown-unknown -- "$test" --nocapture 2>&1); then
    printf '%s\n' "$output"
    exit 1
fi
printf '%s\n' "$output"
# A filter typo or an `ignore` that reaches the release build would otherwise pass without measuring anything.
passed=$(grep -cE "^test tests::$test +\.\.\. ok$" <<<"$output" || true)
if [ "$passed" -ne "$widgets" ]; then
    echo "the fuel test $test passed in $passed of the $widgets widget crates in the release profile" >&2
    exit 1
fi
