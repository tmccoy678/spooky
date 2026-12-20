#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release

printf '%s  %s\n' \
  'bfc9ed8350ffc46fdd7e0d186b8da0e2bc818c48d6f204ce1b4e15cb93f78aea' \
  'formal/CarrierFrame.lean' | shasum -a 256 --check

if [[ -f MANIFEST.sha256 ]]; then
  scripts/source-manifest.sh > /tmp/spooky-manifest.actual
  cmp MANIFEST.sha256 /tmp/spooky-manifest.actual
fi

./target/release/spooky --help > /tmp/spooky-help.actual
./target/release/spooky --version > /tmp/spooky-version.actual
grep -q '^Spooky: typed proposition-record reconciliation$' /tmp/spooky-help.actual
grep -q '^spooky 0.2.0$' /tmp/spooky-version.actual

cargo run --quiet --locked -- audit examples/reconciled.tsv > /tmp/spooky-clear.actual
cargo run --quiet --locked -- audit examples/orbit-after.tsv > /tmp/spooky-orbit-clear.actual
cargo run --quiet --locked -- assertions examples/profile-scoped-clear.tsv > /tmp/spooky-assert-clear.actual
cargo run --quiet --locked -- claims examples/claims-exact.tsv > /tmp/spooky-claims.actual
cargo run --quiet --locked -- oracle examples/oracle-answer.tsv > /tmp/spooky-answer.actual
cargo run --quiet --locked -- oracle examples/oracle-open.tsv > /tmp/spooky-open.actual
cargo run --quiet --locked -- pair -7 11 > /tmp/spooky-pair.actual

set +e
cargo run --quiet --locked -- audit examples/socket-frontier.tsv > /tmp/spooky-pin.actual
pin_rc=$?
cargo run --quiet --locked -- claims examples/claims-unresolved-as-unsat.tsv \
  > /tmp/spooky-malformed.stdout 2> /tmp/spooky-malformed.actual
malformed_rc=$?
cargo run --quiet --locked -- oracle examples/oracle-premature.tsv > /tmp/spooky-oracle-pin.actual
oracle_rc=$?
cargo run --quiet --locked -- audit examples/orbit-before.tsv > /tmp/spooky-orbit-pin.actual
orbit_rc=$?
cargo run --quiet --locked -- assertions examples/profile-scope.tsv > /tmp/spooky-scope-pin.actual
scope_rc=$?
cargo run --quiet --locked -- assertions examples/equal-lead-evidence.tsv > /tmp/spooky-evidence-pin.actual
evidence_rc=$?
cargo run --quiet --locked -- claims examples/claims-fixed-point-without-relation.tsv \
  > /tmp/spooky-fixed.stdout 2> /tmp/spooky-fixed.actual
fixed_rc=$?
cargo run --quiet --locked -- claims examples/claims-polynomial-without-bound.tsv \
  > /tmp/spooky-poly.stdout 2> /tmp/spooky-poly.actual
poly_rc=$?
cargo run --quiet --locked -- audit examples/malformed-socket-verdict.tsv \
  > /tmp/spooky-socket.stdout 2> /tmp/spooky-socket.actual
socket_rc=$?
set -e

test "$pin_rc" -eq 2
test "$malformed_rc" -eq 3
test "$oracle_rc" -eq 2
test "$orbit_rc" -eq 2
test "$scope_rc" -eq 2
test "$evidence_rc" -eq 2
test "$fixed_rc" -eq 3
test "$poly_rc" -eq 3
test "$socket_rc" -eq 3
cmp examples/reconciled.expected /tmp/spooky-clear.actual
cmp examples/orbit-after.expected /tmp/spooky-orbit-clear.actual
cmp examples/profile-scoped-clear.expected /tmp/spooky-assert-clear.actual
cmp examples/claims-exact.expected /tmp/spooky-claims.actual
cmp examples/oracle-answer.expected /tmp/spooky-answer.actual
cmp examples/oracle-open.expected /tmp/spooky-open.actual
cmp examples/pair.expected /tmp/spooky-pair.actual
cmp examples/socket-frontier.expected /tmp/spooky-pin.actual
cmp examples/claims-unresolved-as-unsat.expected /tmp/spooky-malformed.actual
cmp examples/oracle-premature.expected /tmp/spooky-oracle-pin.actual
cmp examples/orbit-before.expected /tmp/spooky-orbit-pin.actual
cmp examples/profile-scope.expected /tmp/spooky-scope-pin.actual
cmp examples/equal-lead-evidence.expected /tmp/spooky-evidence-pin.actual
cmp examples/claims-fixed-point-without-relation.expected /tmp/spooky-fixed.actual
cmp examples/claims-polynomial-without-bound.expected /tmp/spooky-poly.actual
cmp examples/malformed-socket-verdict.expected /tmp/spooky-socket.actual

echo "spooky release check: pass"

