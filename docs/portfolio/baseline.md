# Baseline evidence

Document mode: Reference.

The supplied prototype is preserved at `prototype/rulemut/`.

Command: `cargo test --locked --manifest-path prototype/rulemut/Cargo.toml`.
Observed: four integration tests passed on macOS, including Java and TypeScript executions.
The prototype supports standalone fixtures, literal replacements, and stderr-based failure classification.
It does not implement the release framework adapters or AI workflow.

Local verification uses Rust 1.100.1, Maven 3.9.9, JDK 17, and Node 24.20.0.
Rust and Maven were installed under `/private/tmp/mutate-tools/`; shell configuration was not changed.

The official PIT homepage and Stryker mutant status documentation were read on 2026-12-16.
PIT runs tests against modified application code.
Stryker counts timeouts as detected and excludes runtime and compile errors from its native score denominator.
Business-rule verification uses stricter evidence and keeps these scores separate.

Sources:

- https://pitest.org/
- https://stryker-mutator.io/docs/mutation-testing-elements/mutant-states-and-metrics/

No production pilot repositories or reserved historical defects were supplied.
No Linux execution evidence exists yet.
