# Linux verification report

Outcome and revision: VERIFIED on Linux arm64. Engine basis 1d19967e1de5e412ff6f895835d225c41ebe066d; agent overlay 34e0e7ee804f9e6cf211cda95df15cd389b645dd.

Files: Only /private/tmp/mutate-linux-verification was written. No repository edits or commits. overlay-paths.txt records agent paths. Dockerfile and run.sh record the environment and commands.

Checks: docker build --platform linux/arm64 -t mutate-linux-verification /private/tmp/mutate-linux-verification succeeded. docker run --name mutate-linux-verification --platform linux/arm64 --cpus 4 --memory 8g -v /private/tmp/mutate-linux-verification:/work -w /work/source mutate-linux-verification bash /work/run.sh exited 0.

npm ci --prefix examples/typescript succeeded. mvn -B -f examples/java/pom.xml test passed 1 test, with 0 failures, errors, or skipped tests (9.347 seconds).

cargo test --locked -- --test-threads=2 passed 39 top-level tests: 3 library, 8 agent, 9 engine acceptance, and 19 other integration tests. No top-level failures, ignored tests, or filtered tests. A nested regression child also passed; its five filtered sibling tests are covered by the parent suite. Cargo wall time was 259.35 seconds. Engine acceptance took 215.32 seconds. All nine acceptance tests passed, including reference_run_and_improvement_both_languages.

Environment: Linux 6.12.76-linuxkit aarch64; Rust and Cargo 1.100.0; Node v24.24.0; Temurin JDK 17.0.15; Maven 3.9.9. Docker server 29.6.2. Rust differs from host 1.100.1.

Trace: build.log and test.log contain complete output. Tests used real TypeScript and Java frameworks. No test replacement or source edits were made.

TDD: Not applicable to verification-only assignment. No implementation was changed.

Choices: Official multistage images supplied independent Linux toolchains. Container resources were limited to four CPUs and eight GiB. Only the scratch directory was mounted.

Findings: No Linux test failures. macOS execution is outside this worker's scope. The stopped named container and image remain available for inspection. This report verifies the specified snapshot, not later source changes.

Language review: Applied clear-communication and sd-ste controls. No formal dictionary audit was performed.
