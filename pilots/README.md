# Pilot scratch work

Document mode: How-to.

These notes tell a maintainer how to repeat the six pilot measurements.
The records are in `docs/pilots/report.md`.

## Prepare the host

1. Install OpenJDK 8, OpenJDK 21, Maven 3.9, Node 24, and Rust stable.
2. Build the CLI with `cargo build --locked`.
3. Clone each upstream repository at the revision in the report.

## Check signature support

1. Read the target signature in the fixed source.
2. Write a plan for that target.
3. Run `rulemut validate rules.json`.
4. Record exit 2 and the message when the CLI rejects the target.

## Keep reserved tests out of development

1. Check out the fixed revision.
2. Copy the target sources into a scratch harness.
3. Remove the reserved tests from the development test file.
4. Keep the reserved tests in a separate folder.

## Measure conventional scores

1. Run the development tests twice.
2. Run PIT on each Java harness.
3. Run StrykerJS on each TypeScript harness that can start.
4. Record the command and the observed counts.

## Run Rulemut on a supported target

1. Use OpenJDK 21 for Java Rulemut runs.
2. Copy the snapshot and the original tests to a separate folder.
3. Keep coding-agent tests and reserved tests outside that folder.
4. Use the recovered plan in `docs/pilots/rules/` when that file is present.
5. Run `rulemut validate`, `rulemut run`, and `rulemut improve`.
6. Record the exit code and the report verdict.

## Check reserved defects

1. Replace the target source with the buggy revision.
2. Run the development tests.
3. Run the reserved tests on a separate copy.
4. Record misses and detections.

## Repeat the Compress replacement

1. Check out Commons Compress at `11840dfde044fec90b0cb4a715ce9d213acea3ca`.
2. Copy `ArchiveUtils`, `CharsetNames`, and `ArchiveEntry` into a scratch harness.
3. Keep `sanitizeShortensString` outside the development tests.
4. Keep the buggy `ArchiveUtils` source from revision `593339ab62ce5db71fd42501a9ddea9fe698b9ca`.

Do not treat the refund examples as pilot evidence.
