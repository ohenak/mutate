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

## Supported signatures and operators

Version 1 plans support arbitrary parameter counts when `rule.args` matches the function parameter count. Java targets accept `public static` methods with `int`, `long`, `double`, `boolean`, or `String` types and optional `final` parameters. TypeScript targets accept top-level exported functions with `number`, `boolean`, or `string` types. Expected results accept `"limit"`, a typed return value, or an exception object with `exception` and `message` fields.

The engine supports seven AST operators: `omit_term`, `boundary`, `replace_return`, `negate_condition`, `swap_arithmetic`, `swap_logical`, and `remove_conditional`.

## Propose rules with an AI agent

```sh
cargo run --locked -- agent prepare examples/java/rules.json --document examples/refund-business.md --out /tmp/request.json
# Option A: Exchange request.json manually and import the response.
cargo run --locked -- agent import /tmp/response.json --request /tmp/request.json --out /tmp/proposals.json
# Option B: Call a local command or model provider directly.
cargo run --locked -- agent generate /tmp/request.json --provider command --provider-cmd 'python3 provider.py' --timeout-seconds 30 --out /tmp/proposals.json
cargo run --locked -- agent generate /tmp/request.json --provider openai --model gpt-4o-mini --endpoint http://127.0.0.1:8080/v1/chat/completions --api-key-env OPENAI_API_KEY --out /tmp/proposals.json
# Non-loopback HTTP endpoints require --allow-external-send.
cargo run --locked -- agent generate /tmp/request.json --provider anthropic --allow-external-send --out /tmp/proposals.json
cargo run --locked -- agent approve /tmp/proposals.json --id RF-01 --reviewer 'Rule owner' --out /tmp/approval.json
```

The request includes source and business documents. You control which provider or local command receives the request. Manual `agent import` makes no network call. Supported providers for `agent generate` are `openai`, `anthropic`, `gemini`, and `command`. Available options are `--provider`, `--out`, `--model`, `--endpoint`, `--api-key-env`, `--provider-cmd`, `--timeout-seconds`, and `--allow-external-send`. Non-loopback HTTP endpoints require `--allow-external-send`. Loopback hosts (`127.0.0.1`, `localhost`, and `[::1]`) and `command` run locally without `--allow-external-send`. API keys come from environment variables and pass via `curl -K -` stdin instead of process arguments.

Each candidate contains `rule`, `rationale`, `uncertainty`, and `citations`. Each citation contains a request document `path` and `digest`. Both `import` and `generate` force `approved: false` on every candidate.

Review the rule, witness, citations, and uncertainty before approval. Copy an approved rule into the execution plan after review. Approval records contain digests and a declared reviewer; the records do not authenticate identity. Protect plans through your repository review policy. A digest detects mismatched content; a digest is not a signature.

## Compare conventional mutation results

```sh
cargo run --locked -- compare --rules /tmp/refund-before/report.json --stryker mutation.json --out /tmp/comparison.json
# Or replace --stryker with --pit and a PIT XML report.
```

The comparison preserves the business report. Conventional timeouts contribute to the conventional score, but never establish a business-rule kill. Imported reports have no verified source-revision binding. This command imports reports; it does not run PIT or Stryker.

## Limits

Run trusted projects only. Temporary copies are not security sandboxes. Linux and macOS acceptance must be recorded separately. The refund examples demonstrate mechanics, not comparative product value. Six independent pilot projects and historical defects remain required for that claim. Remote model endpoints require `--allow-external-send`. User authentication and automatic rule approval are outside this implementation.
