#!/bin/bash
set -euxo pipefail
cd /work/final-source
cargo test --locked --lib --test agent_workflow --test engine_validation -- --test-threads=1
cargo build --locked
cargo run --locked -- validate examples/java/rules.json
cargo run --locked -- validate examples/typescript/rules.json
