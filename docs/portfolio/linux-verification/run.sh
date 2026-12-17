#!/bin/bash
set -euxo pipefail
rustc --version
cargo --version
node --version
java -version
mvn --version
uname -a
npm ci --prefix examples/typescript
mvn -B -f examples/java/pom.xml test
time -p cargo test --locked -- --test-threads=2
