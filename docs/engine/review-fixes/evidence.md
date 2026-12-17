# Review fixes

Document mode: Reference.

These changes address R01/S01/P01, R02/S02/P02, R04/S04/P04, and R05/S05/P05. The foundation contract and proposal remain unchanged.

The original implementation failed all five focused public-interface regression tests. `red.log` records the failures. The mixed witness fixture returned 4 instead of 3. The improve report referenced a missing `logs/0-stdout.txt`. Process output retained its start and exceeded 16 KiB after UTF-8 conversion. A child process could not validate a bare `rules.json` path.

The implementation retains the final raw bytes, converts them to UTF-8, and bounds the resulting string at a character boundary. Persistence applies another bound after sanitization. Incomplete original witness evidence takes precedence over a rule mismatch. Copied improve reports prefix their log and diff references with `before/` or `after/`. Nested reports remain unchanged. An empty relative parent resolves to the working directory.

The tests use real TypeScript compilation, Vitest, and witness processes for report checks. Small process tests isolate output behavior. A child test process avoids changing the parent test process working directory. Dependencies use `RULEMUT_TEST_NODE_MODULES`, with `examples/typescript/node_modules` as the default.

Red command: `cargo test --locked --test engine_review_regressions`.
Green command: `cargo test --locked --test engine_review_regressions --lib`.
The green command also covers incomplete improve and existing generated-file returns. Full Java and TypeScript acceptance remains separate and pending. No release claim is made.

Term: artifact reference means a report-relative path to a persisted log or diff.
Language review covered this report and test descriptions. No formal ASD-STE100 dictionary audit was performed.

Observed green result: all six regression tests and all three library tests passed. `green.log` records the complete output.
