# Pilot scratch work

Document mode: How-to.

These notes tell a maintainer how to repeat the six pilot measurements.
The records are in `docs/pilots/report.md`.

## Prepare the host

1. Install OpenJDK 8, OpenJDK 21, Maven 3.9, Node 24, and Rust stable.
2. Build the CLI with `cargo build --locked`.
3. Clone each upstream repository at the revision in the report.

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

## Check reserved defects

1. Replace the target source with the buggy revision.
2. Run the development tests.
3. Run the reserved tests on a separate copy.
4. Record misses and detections.

Do not treat the refund examples as pilot evidence.
