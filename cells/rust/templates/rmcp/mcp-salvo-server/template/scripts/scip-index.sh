#!/bin/sh
# Generate the SCIP index bloch reads: .scip/index.scip
# (bloch also accepts ./index.scip; the .scip/ home keeps the root
# clean and is gitignored as a generated file).
#
# rust-analyzer is the indexer of record for Rust (bloch README,
# SCIP section). It comes from rust-toolchain.toml — run this
# inside `nix develop`, or under any rustup-managed checkout,
# where the pinned toolchain provides it.
set -eu
cd "$(dirname "$0")/.."
mkdir -p .scip
exec rust-analyzer scip . --output .scip/index.scip
