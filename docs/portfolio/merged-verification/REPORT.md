# Merged Linux verification

Outcome: Full serial Linux suite passed at 74735dda176ac1a14cfd0d18c8b5198784cfc2cc. Formatting revision 237064016768f419c702ac5d0a30030bb898a8af passed focused tests, build, and actual CLI validation.

Files: Only scratch snapshots, scripts, and evidence were created under /private/tmp/mutate-merged-verification. No repository changes. Earlier evidence under /private/tmp/mutate-linux-verification remains intact.

Checks: At 74735dda176ac1a14cfd0d18c8b5198784cfc2cc, cargo test --locked -- --test-threads=1 exited 0 in 306.53 seconds. All 39 top-level tests passed. Nine real-framework engine acceptance tests passed in 263.75 seconds. Eight agent tests passed. No failed or ignored tests. One nested regression child passed with five sibling tests filtered; the parent suite ran those tests. npm ci and Maven fixture tests succeeded.

At 237064016768f419c702ac5d0a30030bb898a8af, cargo test --locked --lib --test agent_workflow --test engine_validation -- --test-threads=1 passed 14 tests. cargo build --locked succeeded. cargo run --locked -- validate examples/java/rules.json and cargo run --locked -- validate examples/typescript/rules.json each succeeded and reported three rules and three mutants. Both CLI commands also passed on the full-suite revision.

Environment: Existing official-image Linux arm64 setup; Rust 1.100.0, Node 24.24.0, JDK 17.0.15, Maven 3.9.9. Each container was limited to four CPUs and eight GiB. Only task scratch was mounted.

Trace: test.log records the full run; validate.log records supplemental validation; final-test.log records final focused checks. run.sh and final-run.sh contain exact commands. source and final-source are separate git archive snapshots.

TDD: Verification only; no implementation changed.

Choices: Preserved original snapshot and used a separate final archive to keep revision provenance clear. Reused the official toolchain image and task build artifacts.

Findings: No failures. Full framework suite was not repeated after formatting, as directed. Standalone JSON Schema validation was not run because no validator was installed; typed plan validation and malformed-input tests passed. macOS verification is outside this worker's scope.
