# Rulemut

Rulemut combines approved business-rule mutations with imported PIT or Stryker results. The Rust engine supports Java/JUnit and TypeScript/Vitest. The prototype remains in `prototype/rulemut/`.

## Run the examples

Install Rust stable, Java 17+, Maven 3.9+, and Node 24. Prepare trusted dependencies:

```sh
(cd examples/java && mvn test)
(cd examples/typescript && npm ci && npm test && npm run typecheck)
cargo test --locked -- --test-threads=1
cargo run --locked -- validate examples/java/rules.json
cargo run --locked -- run examples/java/rules.json --out /tmp/refund-before
cargo run --locked -- improve examples/java/rules.json --out /tmp/refund-improved
```

The framework acceptance tests run serially to limit machine load.

Use fresh output paths. The initial refund suite should kill one mutant and miss two. Repeat commands with `examples/typescript/rules.json`. A policy failure returns 1. Invalid input returns 2, unreliable evidence returns 3, and an original rule violation returns 4. Verify the final engine acceptance evidence before relying on these examples in CI.

## Propose rules with an AI agent

```sh
cargo run --locked -- agent prepare examples/java/rules.json --document examples/refund-business.md --out /tmp/request.json
# Give request.json to your chosen agent and save its JSON response.
cargo run --locked -- agent import /tmp/response.json --request /tmp/request.json --out /tmp/proposals.json
cargo run --locked -- agent approve /tmp/proposals.json --id RF-01 --reviewer 'Rule owner' --out /tmp/approval.json
```

The request includes source and business documents. You control which agent receives it. Rulemut makes no model or network call. Each response candidate contains `rule`, `rationale`, `uncertainty`, and `citations`. Each citation contains a request document's `path` and `digest`. The response has `schema_version: 1` and a `candidates` array. Import forces `approved: false`.

Review the rule, witness, citations, and uncertainty before approval. Copy an approved rule into the execution plan after review. Approval records contain digests and a declared reviewer; they do not authenticate identity. Protect plans through your repository review policy. A digest detects mismatched content; it is not a signature.

## Compare conventional mutation results

```sh
cargo run --locked -- compare --rules /tmp/refund-before/report.json --stryker mutation.json --out /tmp/comparison.json
# Or replace --stryker with --pit and a PIT XML report.
```

The comparison preserves the business report. Conventional timeouts contribute to the conventional score, but never establish a business-rule kill. Imported reports have no verified source-revision binding. This command imports reports; it does not run PIT or Stryker.

## Limits

Run trusted projects only. Temporary copies are not security sandboxes. Linux and macOS acceptance must be recorded separately. The refund examples demonstrate mechanics, not comparative product value. Six independent pilot projects and historical defects remain required for that claim. Hosted model providers, authentication, and automatic rule approval are outside this implementation.
