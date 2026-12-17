# Public engine acceptance evidence

Tests: `tests/engine_acceptance.rs`. Each scenario creates a disposable project. Java uses Maven/JUnit; TypeScript uses installed locked Vitest dependencies copied into the fixture. Missing dependencies fail the test; no test silently skips a language.

Initial red command:

```sh
PATH=/private/tmp/mutate-tools/cargo/bin:$PATH RUSTUP_HOME=/private/tmp/mutate-tools/rustup CARGO_HOME=/private/tmp/mutate-tools/cargo cargo test --locked --test engine_acceptance indistinguishable -- --nocapture
```

Observed: compilation succeeded; the public evaluation returned `EngineError { code: "NOT_IMPLEMENTED", exit_code: 3 }`. The test failed because evaluation did not produce the required report. This was an intended behavior failure, not an unresolved import or missing dependency.

Required reference result: schema version 1; exit 1; counts `killed=1`, `survived=2`, `incomplete_links=0`; RF-01 FAIL, RF-02 PASS, RF-03 FAIL. Improvement requires exit 0 and three kills. Tests require a patch that applies to the copied project, no changes to production source, no second patch after application, and mutant identities unchanged by test edits.

Coverage authored: T01–T04, T07 (empty, failing, unstable and malformed baseline), T08 (UTF-8 and duplicate changes), T09, T10 (mutant-only timeout, collection failure and setup failure), T11–T15. Validation rejection coverage exists in separate engine validation tests. T05 aggregate policy coverage is assigned to the execution worker. T15 uses a controlled test that writes to the original disposable source path while the isolated evaluation runs; the test requires exit 3 and retention of that edit.

Real acceptance processes are running. No green result is claimed while execution is under verification. Linux is unverified.

Observed intermediate result: `concurrent_source_edit_is_preserved_both_languages` passed for Java and TypeScript. The latest nine-test source also passed `cargo test --locked --test engine_acceptance --no-run`. The first running binary predates the mutant-infrastructure and malformed-suite cases and the detailed baseline/witness assertions; its results cannot certify the latest complete matrix.

For repeatable local Java discovery, set:

```sh
JAVA_HOME=/opt/homebrew/Cellar/openjdk@17/17.0.19/libexec/openjdk.jdk/Contents/Home
PATH=/opt/homebrew/opt/openjdk@17/bin:/private/tmp/mutate-tools/apache-maven-3.9.9/bin:/private/tmp/mutate-tools/cargo/bin:$PATH
```

The stale seven-test run was canceled after T15 passed. A separate older reference run failed because the initial report returned exit 3 instead of exit 1 (156.50 seconds). The execution worker subsequently changed framework error classification. A single latest nine-test run was started with explicit Java 17 settings; its log is `/private/tmp/engine-acceptance-latest.log`. These intermediate results are not release certification.

Dependency location: acceptance defaults to `examples/typescript/node_modules` under the repository root, installed with the locked package manifest. An engine-only worktree can set `RULEMUT_TEST_NODE_MODULES=/Users/kaneho/workspace/mutate/.worktrees/agent-integration/examples/typescript/node_modules`. The override supplies dependencies only; each test copies them into its disposable fixture.

The nine-test run also passed empty-suite and failing-baseline scenarios for both languages. Its binary predates the final sequential-improvement and evidence changes, so remaining verification must use the final engine revision.

## Final reference result

On engine revision `dae20cd` plus acceptance revision `0f16204`, the focused `reference_run_and_improvement_both_languages` test passed: 1 passed, 0 failed, 589.76 seconds. Log: `/private/tmp/engine-reference-final.log`.

This confirms Java and TypeScript reference validation, exact original counts and rule verdicts, two matching one-test passing baselines, RF-01 witness `limit` versus mutant `3001` with a surviving mutant, three kills after improvement, unchanged original source and test files, an applicable patch, no second patch on the patched copy, and stable mutant IDs after test changes. It does not certify the remaining eight scenarios on that revision.

## Frozen-source full run

Revision `1d19967` includes engine freeze `c49c5a8`. The command `cargo test --locked -- --test-threads=4` used the documented dependency override and pinned Java environment. Complete log: `/private/tmp/engine-full-final.log`.

Observed: three library tests passed. Acceptance finished in 226.46 seconds: two passed, seven failed, zero ignored. The malformed-suite and empty/failing-baseline cases passed. The other cases failed before their required behavior could be established. Captured reference and UTF-8 reports show `baseline-build` timed out at approximately 30 seconds, with empty baseline and mutant arrays. The mutant-infrastructure case timed out during baseline build at approximately 10 seconds; its stronger assertion correctly rejected this as mutant-stage evidence. Maven version output was empty in these reports.

Cargo stopped after the acceptance failure. Workspace, validation, phase, log, and isolation regression binaries later in the run were not executed. The cause of Maven startup/build timeouts remains unresolved. This run does not establish a passing full matrix; no assertion was weakened and no unavailable dependency was silently skipped.

## Subsequent platform verification

The coordinator independently verified the full Linux matrix at revision `1d19967`: 39 tests passed. This result is separate from the failed four-thread macOS run above. The coordinator holds the Linux verification log and integration record.

A macOS serial run is still pending. Both bounded startup checks (`mvn -version` and the original Vitest `--version`) exited 0 within 15-second limits. The single command `cargo test --locked -- --test-threads=1` uses the documented Java and dependency settings. Its log is `/private/tmp/engine-full-serial.log`.

At this checkpoint, all three library tests and six acceptance scenarios passed. The acceptance passes cover source edits, empty/failing baselines, indistinguishable witnesses, malformed suites, confirmed-mutant timeout/collection/setup failures, and original rule violations. The reference workflow is running; remaining acceptance and regression results are pending. No macOS full-matrix pass is claimed.
