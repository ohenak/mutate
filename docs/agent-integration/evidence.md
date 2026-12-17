# Agent integration evidence

Document mode: Reference.

The Maven JUnit baseline passes one test. Vitest 2.1.9 passes one test. TypeScript 5.7.3 type checking passes.

The temporary Cargo harness uses the real engine as a path dependency. Three workflow tests pass: approval reset and citation binding, native score separation, and duplicate-key rejection. CLI compilation passes.

No original requirement-derived red run was recorded. This does not satisfy the TDD evidence gate. Independent review and the complete A01-A05 matrix remain required. CLI run/improve acceptance depends on engine completion. Linux checks and comparative pilot projects were not run.

## Review fixes

Document mode: Reference.

The importer rejects unknown or missing request, response, proposal, candidate, and citation fields.
The request contains a typed version 1 plan template. Module-only templates are no longer valid.
Candidates require string rationale and uncertainty values, independent document citations, and release-format rule fields.
The importer checks operator shapes without executing the target project. Import always resets approval to false.
Approval revalidates every saved candidate and the request/document bindings. Explicit review can approve a changed valid candidate.
The candidate digest changes when the reviewed candidate changes.
Source files and documents with identical source bytes do not qualify as independent evidence.

PIT XML must have one balanced `mutations` root. Stryker reports require schema version 1 or 2 and required report records.
Business comparisons require the complete report envelope and known verdict/exit-code pairs.
Comparisons preserve the business report. Conventional scores do not change its verdict.

PIT scoring follows `DetectionStatus.isDetected()` and `ScorePrecursor.getTotalMutations()`:
`KILLED`, `TIMED_OUT`, `NON_VIABLE`, `MEMORY_ERROR`, `RUN_ERROR`, and `EQUIVALENT` count as detected.
Every PIT status counts in the denominator. Started and unstarted mutants remain visible.
The three-status fixture KILLED/NON_VIABLE/SURVIVED scores 66.6667 percent.
The ten-status fixture has six detected mutants and scores 60 percent.

Sources: [PIT DetectionStatus](https://raw.githubusercontent.com/hcoles/pitest/master/pitest/src/main/java/org/pitest/mutationtest/DetectionStatus.java)
and [PIT ScorePrecursor](https://raw.githubusercontent.com/hcoles/pitest/master/pitest-entry/src/main/java/org/pitest/mutationtest/statistics/ScorePrecursor.java).
These definitions were inspected during this review. The importer supports their listed statuses, including `EQUIVALENT`.
The XML report does not establish the producer version. Older versions can emit a subset of these statuses.
Imported reports still have no verified source-snapshot binding.
Stryker validation follows the installed `mutation-testing-report-schema` required fields and version pattern.
Optional replacement text is accepted when absent. Unknown schema major versions are rejected.

Regression evidence is in `docs/agent-integration/review-fixes/`.
The tests use the real engine library through the isolated harness. No engine stub is used.
A temporary host loader stall occurred before test entry. It did not indicate a parser loop.
The process resumed and produced the expected red result before the green run.

The final focused suite passed all seven tests.
The same tests against `a521949` produced five failing tests and two passing tests.
The failures cover every reported defect, both PIT scoring cases, and all malformed candidate cases.
The baseline test harness reads the original agent module from `git show a521949:src/agent/mod.rs`.
It uses the same real engine dependency as the corrected test harness.

Actual PIT 1.17.4 output imported successfully: three killed mutants and one survivor, score 75 percent.
Actual StrykerJS 10.1.1 output imported successfully: four killed, two survived, and one uncovered mutant, score 57.142857 percent.
Both comparisons retained the real Java business verdict `FAIL`, with one kill and two survivors.
`review-fixes/native-imports.json` records native report hashes, counts, and unchanged business verdicts.
These successful imports verify conventional-format compatibility. They do not establish matching source snapshots or comparative product benefit.

Commands used:

```sh
export PATH=/private/tmp/mutate-tools/cargo/bin:$PATH
export RUSTUP_HOME=/private/tmp/mutate-tools/rustup
export CARGO_HOME=/private/tmp/mutate-tools/cargo
cargo test --offline --manifest-path /private/tmp/agent-baseline-harness/Cargo.toml --test agent_workflow
cargo test --manifest-path /private/tmp/mutate-agent-integration/harness/Cargo.toml --test agent_workflow
cargo build --offline --manifest-path /private/tmp/mutate-agent-integration/harness/Cargo.toml
/private/tmp/mutate-agent-integration/harness/target/debug/rulemut compare --rules /private/tmp/mutate-native-business-java/report.json --pit /private/tmp/mutate-native-pit/target/pit-reports/mutations.xml --out /private/tmp/agent-pit-native-comparison.json
/private/tmp/mutate-agent-integration/harness/target/debug/rulemut compare --rules /private/tmp/mutate-native-business-java/report.json --stryker /private/tmp/mutate-native-stryker/reports/mutation.json --out /private/tmp/agent-stryker-native-comparison.json
```

The native source reports and full comparison artifacts remain at the command paths above.
The committed logs record the observed red and green results.
The writing review checked sentence clarity and consistent terms. No formal ASD-STE100 dictionary audit was performed.

## INVALID report compatibility

The comparison validator accepts the engine's early `INVALID` report with exit code 2 and null counts.
The comparison preserves the full business report for both `run` and `improve` modes.
The regression rejects mismatched exit codes, populated counts, and malformed counts.

Base revision: `0ddcc95`. The new regression first failed with `invalid business verdict`.
The fixture contains all required engine report fields and a structured error record.
The minimum change adds `INVALID` to the verdict mapping and permits null counts for that verdict.
It rejects non-null counts for `INVALID`.
The final focused suite passes all eight tests, including the previous seven workflow tests.

```sh
export PATH=/private/tmp/mutate-tools/cargo/bin:$PATH
export RUSTUP_HOME=/private/tmp/mutate-tools/rustup
export CARGO_HOME=/private/tmp/mutate-tools/cargo
export CARGO_TARGET_DIR=/private/tmp/mutate-agent-invalid-target
cargo test --offline --manifest-path /private/tmp/mutate-agent-integration/harness/Cargo.toml --test agent_workflow compare_preserves_invalid -- --nocapture
cargo test --offline --manifest-path /private/tmp/mutate-agent-integration/harness/Cargo.toml --test agent_workflow
```

Red log: `/private/tmp/agent-invalid-red.log`. Green log: `/private/tmp/agent-invalid-green.log`.
The writing review checked clarity and consistent terms. No formal dictionary audit was performed.

The actual engine report also contains `score: null`.
A second red run rejected this field with `missing or unknown business report fields`.
The validator now permits the optional numeric or null score field.
The second red log is `/private/tmp/agent-invalid-score-red.log`.
All eight tests passed after this contract adjustment.

The actual CLI check used engine revision `5bcc39c` through the real engine dependency.
Running `/private/tmp/mutate-engine-review/invalid-rules.json` produced exit 2 and `/private/tmp/mutate-agent-invalid-live/report.json`.
The comparison command succeeded with exit 0:

```sh
/private/tmp/mutate-agent-invalid-target/debug/rulemut compare --rules /private/tmp/mutate-agent-invalid-live/report.json --pit /private/tmp/mutate-native-pit/target/pit-reports/mutations.xml --out /private/tmp/mutate-agent-invalid-comparison.json
```

The result retained `business_rules.verdict: INVALID`, `business_rules.exit_code: 2`, and null business counts.
The independent PIT score remained 75 percent.
