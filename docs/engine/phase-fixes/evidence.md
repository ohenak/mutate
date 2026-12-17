# Phase evidence fixes

Mode: Reference.

The proposal requires positive call-phase evidence, relative TypeScript test IDs, and reports for failed checks.

Surefire stack trimming and JUnit stack pruning are disabled. Both XML text and CDATA contribute failure evidence. A failure requires a test-method invocation frame and no lifecycle invocation frame. Exception classes do not determine Java call-phase status.

Vitest identities combine the relative file path and full test name. Canonical roots handle macOS temporary-directory aliases.

Early plan errors retain the library Err contract. Fresh writable outputs receive an INVALID report. Existing outputs remain untouched. Evidence-write failures preserve the original validation error.

The three regression tests fail against HEAD before these changes. See red.log. All three pass with these changes. See green.log. Java tests run actual Maven/JUnit processes. TypeScript tests run actual Vitest processes. The Java regression verifies both a rejected setup assertion and an accepted test-body assertion.

java-hook-raw.xml is the failure element from a direct mutated fixture run. It includes JUnit before-each invocation frames.

Each suite and witness observation now uses a fresh prepared execution copy. Java witness compilation and execution share that observation copy. Build checks remain on the prepared base. Execution-root paths are normalized before comparing failure reasons. A real Vitest marker-write regression fails before this wiring and passes afterward. See isolation-red.log and isolation-green.log. All four focused regressions pass. Maven rerun counts and Vitest retries are explicitly zero; Surefire flaky and rerun elements make a suite incomplete.

The public CLI reproductions use the real integration CLI linked to this library. The setup-only Java detector now returns exit 3, INCOMPLETE, and killed 0. The duplicate-name TypeScript fixture returns exit 1, FAIL, survived 1, and two distinct baseline IDs. A malformed plan returns exit 2 and writes an INVALID report with null counts. Scratch reports: /private/tmp/phase-cli-java/report.json, /private/tmp/phase-cli-ts/report.json, and /private/tmp/phase-cli-invalid/report.json.
