#!/bin/sh
# Everything that must be right before a change is done: form, warnings and tests.
set -e
cd "$(dirname "$0")/.."
ours="-p shiocore -p shiocore-filters -p shiocore-engine -p shiocore-screen -p shiocore-windows -p shiomi-setup"
cargo fmt $ours --check
cargo clippy $ours --all-targets -- -D warnings
cargo test $ours -q
