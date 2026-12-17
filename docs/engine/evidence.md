# Engine execution evidence

Document mode: Reference.

## Scope

The execution implementation calls Maven/JUnit and Vitest. It runs two baselines, two original witnesses, two mutant witnesses, and two mutant suites. Disposable copies isolate source changes. Input snapshots detect external edits. Logs retain at most 16 KiB per stream. Process groups receive SIGKILL after timeout or command completion.

The improvement implementation generates a separate test file from confirmed surviving examples. It evaluates the revised suite and checks previous kills before publishing a unified patch. The input project remains unchanged by engine writes.

## Observed checks

- `cargo test --locked --test engine_execution`: four checks passed. They cover source isolation, concurrent-edit detection, timeout log bounds, symlink rejection, and output exclusion.
- The acceptance worker observed `NOT_IMPLEMENTED` before execution existed. This is the valid behavior-level red result.
- The initial workspace test could not compile before the workspace module existed. This is setup evidence, not a valid behavior-level red result.
- The acceptance worker observed the source-race case pass in both languages on the initial implementation.
- An older reference run returned exit 3 instead of exit 1. Inspection found semantic Java exceptions classified as infrastructure failures. The adapter now distinguishes the supported exception from other errors. The latest real run must verify this correction.
- `cargo test --locked --lib` and `cargo check --locked` stalled in the macOS executable loader. The coordinator confirmed loader samples before test entry. These runs were stopped to release the acceptance build lock. They are not passing checks.
- The latest full acceptance run is pending. See `acceptance-evidence.md` for worker observations.

## Remaining verification and limitations

No complete T01–T15 pass is claimed. The latest source compiles. The final real acceptance run remains required.

The latest focused run passed three unit checks and four workspace checks. Unit checks cover critical-survivor policy, incomplete policy evidence, and evidence sanitization. The coordinator observed a real Java CLI run return exit 1 with one kill and two survivors on the preceding revision.

Failure classification recognizes assertion failures, the supported limit exception, and framework hook stack markers. Controlled setup, collection, and timeout acceptance cases must verify this behavior. Candidates are retained sequentially only after new stable kills preserve previous test identities and kills. Final evaluation repeats the full suite.

Evidence has sanitized logs, differences, snapshots, and tool versions. Maven configuration versions are labeled declared. JUnit jar filenames come from fresh Surefire classpath properties when available. Missing runtime metadata remains explicitly unknown. A strict report-schema review remains required.

Only macOS has been exercised. Linux remains unverified. The fixtures demonstrate mechanics; they do not establish comparative product benefit.
